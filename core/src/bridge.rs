//! Portable observation bridge between NativeRes and PSP2XVita.
//!
//! This module deliberately has no Vita/GXM dependency. It is the first
//! control-plane component: it consumes stable event snapshots, detects
//! session changes and ring gaps, and exposes bounded diagnostics.

#![allow(dead_code)]

/// NativeRes event type for sceDisplaySetFrameBuf.
pub const EVENT_FRAMEBUFFER_FLIP: u32 = 4;

/// Bounded diagnostic codes shared by replay and the future Vita adapter.
#[repr(u16)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiagnosticCode {
    #[default]
    None = 0,
    Observed = 1,
    SessionChanged = 2,
    RingGap = 3,
    FrameBoundary = 4,
    VramPending = 5,
    VramTimeout = 6,
    GpuLate = 7,
    SonyFallback = 8,
    ExtensionDisabled = 9,
    DuplicateEvent = 10,
    StaleEvent = 11,
    StaleCapture = 12,
}

/// Action returned to the adapter caller. These actions are descriptive in
/// the observation MVP; they do not change PSP or Vita execution.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BridgeAction {
    #[default]
    Observed = 0,
    ProfileApplied = 1,
    ExtensionDisabled = 2,
    FallbackRequested = 3,
    DiagnosticOnly = 4,
}

/// A stable, pointer-free event view. The NativeRes-specific reader will
/// create this value later from RawEvent/RingHeader.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventSnapshot {
    pub session: u32,
    pub sequence: u32,
    pub event_type: u32,
    pub args: [u32; 4],
    pub psp_time_us: u32,
}

/// A stable, pointer-free frame/capture view.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CaptureSnapshot {
    pub session: u32,
    pub frame: u32,
    pub events_seen: u32,
    pub lost_events: u32,
    pub vram_generation: u32,
    pub vram_copied_generation: u32,
    pub capture_us: u32,
    pub gpu_us: u32,
    pub fallback_code: u16,
}

/// Result of observing one event.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Observation {
    pub code: DiagnosticCode,
    pub action: BridgeAction,
    pub session: u32,
    pub frame: u32,
    pub sequence: u32,
    pub lost_events: u32,
}

// Stable sizes for the snapshots that will cross the future adapter ABI.
const _: () = assert!(core::mem::size_of::<EventSnapshot>() == 32);
const _: () = assert!(core::mem::size_of::<CaptureSnapshot>() == 36);
const _: () = assert!(core::mem::size_of::<Observation>() == 20);

impl Observation {
    /// Converts the diagnostic into a fixed record. LogRing assigns its own
    /// storage sequence; the event sequence is kept in value0.
    pub const fn to_log_record(&self, timestamp_us: u64, module: u8) -> crate::logging::LogRecord {
        let level = match self.code {
            DiagnosticCode::FrameBoundary => crate::logging::Level::Frame,
            DiagnosticCode::RingGap
            | DiagnosticCode::VramPending
            | DiagnosticCode::VramTimeout
            | DiagnosticCode::GpuLate
            | DiagnosticCode::SonyFallback => crate::logging::Level::Warn,
            DiagnosticCode::Observed => crate::logging::Level::Trace,
            _ => crate::logging::Level::Info,
        };

        crate::logging::LogRecord {
            sequence: 0,
            timestamp_us,
            frame_id: self.frame,
            level: level as u8,
            module,
            code: self.code as u16,
            value0: self.sequence,
            value1: self.lost_events,
        }
    }
}

/// Bounded state for one running session. No allocation and no locks.
/// This is internal Rust state, not an FFI payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BridgeObserver {
    session: u32,
    frame: u32,
    events_seen: u32,
    lost_events: u32,
    last_sequence: Option<u32>,
    active: bool,
}

impl Default for BridgeObserver {
    fn default() -> Self { Self::new() }
}

impl BridgeObserver {
    pub const fn new() -> Self {
        Self {
            session: 0,
            frame: 0,
            events_seen: 0,
            lost_events: 0,
            last_sequence: None,
            active: true,
        }
    }

    pub const fn disabled() -> Self {
        Self {
            session: 0,
            frame: 0,
            events_seen: 0,
            lost_events: 0,
            last_sequence: None,
            active: false,
        }
    }

    pub const fn is_active(&self) -> bool {
        self.active
    }

    pub const fn session(&self) -> u32 {
        self.session
    }

    pub const fn frame(&self) -> u32 {
        self.frame
    }

    pub const fn events_seen(&self) -> u32 {
        self.events_seen
    }

    pub const fn lost_events(&self) -> u32 {
        self.lost_events
    }

    pub fn observe(&mut self, event: EventSnapshot) -> Observation {
        if !self.active {
            return Observation {
                code: DiagnosticCode::ExtensionDisabled,
                action: BridgeAction::ExtensionDisabled,
                session: self.session,
                frame: self.frame,
                sequence: event.sequence,
                lost_events: self.lost_events,
            };
        }

        // The adapter must supply snapshots from the current validated header.
        let changed = self.last_sequence.is_some() && event.session != self.session;
        if changed || self.last_sequence.is_none() {
            self.session = event.session;
            self.frame = 0;
            self.events_seen = 0;
            self.lost_events = 0;
            self.last_sequence = None;
        }

        let mut code = if changed { DiagnosticCode::SessionChanged } else { DiagnosticCode::Observed };
        if let Some(previous) = self.last_sequence {
            match event.sequence.wrapping_sub(previous) {
                0 => return self.result(DiagnosticCode::DuplicateEvent, event.sequence),
                1 => {},
                delta @ 2..=0x7FFF_FFFF => {
                    self.lost_events = self.lost_events.saturating_add(delta - 1);
                    code = DiagnosticCode::RingGap;
                }
                _ => return self.result(DiagnosticCode::StaleEvent, event.sequence),
            }
        }
        self.last_sequence = Some(event.sequence);
        self.events_seen = self.events_seen.saturating_add(1);
        if event.event_type == EVENT_FRAMEBUFFER_FLIP {
            self.frame = self.frame.saturating_add(1);
            if code == DiagnosticCode::Observed {
                code = DiagnosticCode::FrameBoundary;
            }
        }
        self.result(code, event.sequence)
    }

    pub fn observe_capture(&self, capture: CaptureSnapshot) -> Observation {
        if !self.active {
            return Observation {
                code: DiagnosticCode::ExtensionDisabled,
                action: BridgeAction::ExtensionDisabled,
                session: capture.session,
                frame: capture.frame,
                sequence: 0,
                lost_events: capture.lost_events,
            };
        }

        let code = if self.last_sequence.is_some() && capture.session != self.session {
            DiagnosticCode::StaleCapture
        } else if capture.fallback_code != 0 {
            DiagnosticCode::SonyFallback
        } else if capture.vram_generation != capture.vram_copied_generation {
            DiagnosticCode::VramPending
        } else {
            DiagnosticCode::Observed
        };

        let action = BridgeAction::DiagnosticOnly;

        Observation {
            code,
            action,
            session: capture.session,
            frame: capture.frame,
            sequence: 0,
            lost_events: capture.lost_events,
        }
    }

    fn result(&self, code: DiagnosticCode, sequence: u32) -> Observation {
        Observation {
            code,
            action: match code {
                DiagnosticCode::SessionChanged
                | DiagnosticCode::RingGap
                | DiagnosticCode::FrameBoundary
                | DiagnosticCode::DuplicateEvent
                | DiagnosticCode::StaleEvent => BridgeAction::DiagnosticOnly,
                _ => BridgeAction::Observed,
            },
            session: self.session,
            frame: self.frame,
            sequence,
            lost_events: self.lost_events,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logging::Level;

    fn event(session: u32, sequence: u32, event_type: u32) -> EventSnapshot {
        EventSnapshot {
            session,
            sequence,
            event_type,
            ..EventSnapshot::default()
        }
    }

    #[test]
    fn converts_observation_to_fixed_log_record() {
        let observation = Observation {
            code: DiagnosticCode::RingGap,
            action: BridgeAction::DiagnosticOnly,
            session: 7,
            frame: 3,
            sequence: 12,
            lost_events: 2,
        };

        let record = observation.to_log_record(1234, 9);
        assert_eq!(record.timestamp_us, 1234);
        assert_eq!(record.frame_id, 3);
        assert_eq!(record.level, Level::Warn as u8);
        assert_eq!(record.module, 9);
        assert_eq!(record.code, DiagnosticCode::RingGap as u16);
        assert_eq!(record.value0, 12);
        assert_eq!(record.value1, 2);
    }

    #[test]
    fn observes_events_and_counts_frame_boundaries() {
        let mut observer = BridgeObserver::new();

        assert_eq!(
            observer.observe(event(7, 1, 1)).code,
            DiagnosticCode::Observed
        );
        assert_eq!(
            observer.observe(event(7, 2, EVENT_FRAMEBUFFER_FLIP)).code,
            DiagnosticCode::FrameBoundary
        );
        assert_eq!(observer.frame(), 1);
        assert_eq!(observer.events_seen(), 2);
        assert_eq!(observer.lost_events(), 0);
    }

    #[test]
    fn reports_ring_gap_without_panicking() {
        let mut observer = BridgeObserver::new();

        observer.observe(event(7, 10, 1));
        let result = observer.observe(event(7, 12, 1));

        assert_eq!(result.code, DiagnosticCode::RingGap);
        assert_eq!(result.lost_events, 1);
        assert_eq!(observer.lost_events(), 1);
    }

    #[test]
    fn accepts_sequence_wrap_without_reporting_a_gap() {
        let mut observer = BridgeObserver::new();

        observer.observe(event(7, u32::MAX, 1));
        let result = observer.observe(event(7, 0, 1));

        assert_eq!(result.code, DiagnosticCode::Observed);
        assert_eq!(observer.lost_events(), 0);
    }

    #[test]
    fn stale_sequence_does_not_rewind_or_count_as_loss() {
        let mut observer = BridgeObserver::new();

        observer.observe(event(7, 20, 1));
        let result = observer.observe(event(7, 19, 1));

        assert_eq!(result.code, DiagnosticCode::StaleEvent);
        assert_eq!(result.lost_events, 0);
        assert_eq!(observer.observe(event(7, 21, 1)).code, DiagnosticCode::Observed);
        assert_eq!(observer.lost_events(), 0);
    }

    #[test]
    fn starts_new_session_at_zero_frame() {
        let mut observer = BridgeObserver::new();

        observer.observe(event(7, 1, EVENT_FRAMEBUFFER_FLIP));
        let result = observer.observe(event(8, 1, 1));

        assert_eq!(result.code, DiagnosticCode::SessionChanged);
        assert_eq!(observer.session(), 8);
        assert_eq!(observer.frame(), 0);
    }

    #[test]
    fn capture_reports_vram_pending_and_fallback() {
        let observer = BridgeObserver::new();

        let pending = observer.observe_capture(CaptureSnapshot {
            vram_generation: 4,
            vram_copied_generation: 3,
            ..CaptureSnapshot::default()
        });
        assert_eq!(pending.code, DiagnosticCode::VramPending);

        let fallback = observer.observe_capture(CaptureSnapshot {
            fallback_code: 1,
            ..CaptureSnapshot::default()
        });
        assert_eq!(fallback.code, DiagnosticCode::SonyFallback);
        assert_eq!(fallback.action, BridgeAction::DiagnosticOnly);
    }

    #[test]
    fn gap_and_session_change_preserve_flip() {
        let mut observer = BridgeObserver::default();
        observer.observe(event(0, 1, 1));
        assert_eq!(observer.observe(event(0, 3, EVENT_FRAMEBUFFER_FLIP)).code, DiagnosticCode::RingGap);
        assert_eq!(observer.frame(), 1);
        assert_eq!(observer.observe(event(0, 3, EVENT_FRAMEBUFFER_FLIP)).code, DiagnosticCode::DuplicateEvent);
        assert_eq!(observer.frame(), 1);
        assert_eq!(observer.observe(event(8, 0, EVENT_FRAMEBUFFER_FLIP)).code, DiagnosticCode::SessionChanged);
        assert_eq!(observer.frame(), 1);
        assert_eq!(observer.events_seen(), 1);
        assert_eq!(observer.lost_events(), 0);
        assert_eq!(observer.observe_capture(CaptureSnapshot::default()).code, DiagnosticCode::StaleCapture);
    }

    #[test]
    fn disabled_observer_is_non_intrusive() {
        let mut observer = BridgeObserver::disabled();
        let result = observer.observe(event(7, 1, 1));

        assert_eq!(result.code, DiagnosticCode::ExtensionDisabled);
        assert_eq!(result.action, BridgeAction::ExtensionDisabled);
        assert_eq!(observer.events_seen(), 0);
    }
}
