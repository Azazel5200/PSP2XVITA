//! Synthetic frame capture for host tests and future Vita dumps.
//!
//! Replay owns a fixed event array and does not know about PSP, Vita or GXM.
//! It can represent complete, incomplete and loss-marked frames so fallback
//! paths are testable before hardware integration.

use crate::protocol::{
    FrameState, RawEvent, FLAG_NO_LOST_EVENTS, FRAME_CAPTURING, FRAME_COMPLETE, FRAME_LOST_EVENTS,
    FRAME_NEW, FRAME_PARTIAL,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplayError {
    EventCapacity,
    InvalidSequence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplayFrame<const MAX_EVENTS: usize> {
    pub state: FrameState,
    pub events: [RawEvent; MAX_EVENTS],
    pub event_count: usize,
    pub sequence_gaps: u32,
}

impl<const MAX_EVENTS: usize> ReplayFrame<MAX_EVENTS> {
    pub const fn new(frame_id: u32) -> Self {
        Self {
            state: FrameState {
                frame_id,
                capture_state: FRAME_NEW,
                ..FrameState::default()
            },
            events: [RawEvent {
                sequence: 0,
                frame_id: 0,
                event_type: 0,
                flags: 0,
                args: [0; 4],
                timestamp_us: 0,
            }; MAX_EVENTS],
            event_count: 0,
            sequence_gaps: 0,
        }
    }

    pub fn push_event(&mut self, event: RawEvent) -> Result<(), ReplayError> {
        if event.frame_id != self.state.frame_id {
            return Err(ReplayError::InvalidSequence);
        }
        if self.event_count >= MAX_EVENTS {
            return Err(ReplayError::EventCapacity);
        }
        if let Some(previous) = self.event_count.checked_sub(1).and_then(|i| self.events.get(i)) {
            if event.sequence <= previous.sequence {
                return Err(ReplayError::InvalidSequence);
            }
            if event.sequence != previous.sequence.wrapping_add(1) {
                self.sequence_gaps = self.sequence_gaps.saturating_add(1);
                self.state.capture_state = FRAME_LOST_EVENTS;
                self.state.integrity_flags &= !FLAG_NO_LOST_EVENTS;
            }
        }
        self.events[self.event_count] = event;
        self.event_count += 1;
        self.state.last_sequence = event.sequence;
        if self.event_count == 1 {
            self.state.first_sequence = event.sequence;
            self.state.capture_state = FRAME_CAPTURING;
        }
        Ok(())
    }

    pub fn mark_partial(&mut self, fallback_code: u32) {
        self.state.capture_state = FRAME_PARTIAL;
        self.state.fallback_code = fallback_code;
    }

    pub fn mark_complete(&mut self, integrity_flags: u32) {
        self.state.integrity_flags = if self.sequence_gaps == 0 {
            integrity_flags
        } else {
            integrity_flags & !FLAG_NO_LOST_EVENTS
        };
        self.state.capture_state = if self.sequence_gaps == 0 {
            FRAME_COMPLETE
        } else {
            FRAME_LOST_EVENTS
        };
    }

    pub fn encode<const BYTES: usize>(
        &self,
        output: &mut crate::serialization::Writer<BYTES>,
    ) -> Result<(), crate::serialization::EncodeError> {
        output.write_u32(crate::protocol::MAGIC)?;
        output.write_u16(crate::protocol::PROTOCOL_MAJOR)?;
        output.write_u16(crate::protocol::PROTOCOL_MINOR)?;
        output.write_u32(self.state.frame_id)?;
        output.write_u32(self.state.first_sequence)?;
        output.write_u32(self.state.last_sequence)?;
        output.write_u32(self.state.capture_state)?;
        output.write_u32(self.state.integrity_flags)?;
        output.write_u32(self.state.fallback_code)?;
        output.write_u32(self.sequence_gaps)?;
        output.write_u32(self.event_count as u32)?;
        for event in &self.events[..self.event_count] {
            output.write_u32(event.sequence)?;
            output.write_u32(event.frame_id)?;
            output.write_u32(event.event_type)?;
            output.write_u32(event.flags)?;
            for argument in event.args {
                output.write_u32(argument)?;
            }
            output.write_u64(event.timestamp_us)?;
        }
        Ok(())
    }

    pub const fn len(&self) -> usize {
        self.event_count
    }

    pub const fn is_empty(&self) -> bool {
        self.event_count == 0
    }

    pub fn event(&self, index: usize) -> Option<RawEvent> {
        (index < self.event_count).then(|| self.events[index])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::RawEvent;

    fn event(frame_id: u32, sequence: u32) -> RawEvent {
        RawEvent { frame_id, sequence, ..RawEvent::default() }
    }

    #[test]
    fn replay_keeps_events_in_sequence() {
        let mut frame = ReplayFrame::<2>::new(7);
        assert!(frame.push_event(event(7, 10)).is_ok());
        assert!(frame.push_event(event(7, 11)).is_ok());
        assert_eq!(frame.len(), 2);
        assert_eq!(frame.event(1).unwrap().sequence, 11);
        assert!(frame.event(2).is_none());
    }

    #[test]
    fn replay_marks_sequence_gaps_as_lost_events() {
        let mut frame = ReplayFrame::<3>::new(7);
        assert!(frame.push_event(event(7, 10)).is_ok());
        assert!(frame.push_event(event(7, 12)).is_ok());
        assert_eq!(frame.sequence_gaps, 1);
        assert_eq!(frame.state.capture_state, FRAME_LOST_EVENTS);
        frame.mark_complete(FLAG_NO_LOST_EVENTS);
        assert_eq!(frame.state.capture_state, FRAME_LOST_EVENTS);
        assert_eq!(frame.state.integrity_flags & FLAG_NO_LOST_EVENTS, 0);
    }

    #[test]
    fn replay_rejects_wrong_frame_and_backwards_sequence() {
        let mut frame = ReplayFrame::<2>::new(7);
        assert_eq!(frame.push_event(event(8, 10)), Err(ReplayError::InvalidSequence));
        assert!(frame.push_event(event(7, 10)).is_ok());
        assert_eq!(frame.push_event(event(7, 10)), Err(ReplayError::InvalidSequence));
    }

    #[test]
    fn replay_can_represent_partial_and_complete_frames() {
        let mut frame = ReplayFrame::<2>::new(7);
        frame.mark_partial(0x100);
        assert_eq!(frame.state.capture_state, FRAME_PARTIAL);
        frame.mark_complete(FLAG_NO_LOST_EVENTS);
        assert_eq!(frame.state.capture_state, FRAME_COMPLETE);
    }

    #[test]
    fn replay_reports_capacity() {
        let mut frame = ReplayFrame::<1>::new(7);
        assert!(frame.push_event(event(7, 1)).is_ok());
        assert_eq!(frame.push_event(event(7, 2)), Err(ReplayError::EventCapacity));
    }

    #[test]
    fn replay_can_encode_deterministically() {
        let mut frame = ReplayFrame::<1>::new(7);
        frame.push_event(event(7, 10)).unwrap();
        let mut writer = crate::serialization::Writer::<128>::new();
        frame.encode(&mut writer).unwrap();
        assert_eq!(&writer.as_slice()[..4], &crate::protocol::MAGIC.to_le_bytes());
        assert_eq!(writer.as_slice()[4..6], crate::protocol::PROTOCOL_MAJOR.to_le_bytes());
    }
}
