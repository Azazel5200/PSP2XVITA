//! Portable PSP2XVita protocol primitives.
//!
//! This module intentionally contains no PSP, Vita or GXM calls. It is the
//! common contract used by the future PSP hooks, capture side and replay tools.

pub const MAGIC: u32 = 0x5058_5654; // "PXVT"
pub const PROTOCOL_MAJOR: u16 = 1;
pub const PROTOCOL_MINOR: u16 = 0;

pub const EVENT_LIST_ENQUEUE: u32 = 1;
pub const EVENT_LIST_ENQUEUE_HEAD: u32 = 2;
pub const EVENT_STALL_UPDATE: u32 = 3;
pub const EVENT_FRAMEBUFFER_FLIP: u32 = 4;
pub const EVENT_GE_SYNC: u32 = 5;
pub const EVENT_GE_SAVE_CONTEXT: u32 = 6;
pub const EVENT_GE_RESTORE_CONTEXT: u32 = 7;
pub const EVENT_ERROR: u32 = 0xFFFF;

pub const STATUS_WRITING: u32 = 1;
pub const STATUS_READY: u32 = 2;
pub const STATUS_FAILED: u32 = 3;

pub const VRAM_REQUESTED: u32 = 1;
pub const VRAM_COPYING: u32 = 2;
pub const VRAM_READY: u32 = 3;
pub const VRAM_STALE: u32 = 4;
pub const VRAM_FAILED: u32 = 5;
pub const VRAM_TIMEOUT: u32 = 6;

pub const FRAME_NEW: u32 = 1;
pub const FRAME_CAPTURING: u32 = 2;
pub const FRAME_WAITING_VRAM: u32 = 3;
pub const FRAME_PARTIAL: u32 = 4;
pub const FRAME_COMPLETE: u32 = 5;
pub const FRAME_LOST_EVENTS: u32 = 6;
pub const FRAME_INVALID: u32 = 7;

pub const FLAG_NO_LOST_EVENTS: u32 = 1 << 0;
pub const FLAG_ALL_LISTS_FINISHED: u32 = 1 << 1;
pub const FLAG_ALL_VRAM_READY: u32 = 1 << 2;
pub const FLAG_POINTERS_VALID: u32 = 1 << 3;
pub const FLAG_LIMITS_NOT_REACHED: u32 = 1 << 4;
pub const FLAG_GE_STATE_VALID: u32 = 1 << 5;
pub const FLAG_GENERATIONS_MATCH: u32 = 1 << 6;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChannelHeader {
    pub magic: u32,
    pub protocol_major: u16,
    pub protocol_minor: u16,
    pub header_size: u32,
    pub producer_sequence: u32,
    pub consumer_sequence: u32,
    pub feature_flags: u32,
    pub error_flags: u32,
}

impl ChannelHeader {
    pub const fn new() -> Self {
        Self {
            magic: MAGIC,
            protocol_major: PROTOCOL_MAJOR,
            protocol_minor: PROTOCOL_MINOR,
            header_size: core::mem::size_of::<Self>() as u32,
            producer_sequence: 0,
            consumer_sequence: 0,
            feature_flags: 0,
            error_flags: 0,
        }
    }

    pub const fn compatible(&self) -> bool {
        self.magic == MAGIC
            && self.protocol_major == PROTOCOL_MAJOR
            && self.header_size >= core::mem::size_of::<Self>() as u32
    }
}

impl Default for ChannelHeader {
    fn default() -> Self {
        Self::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct RawEvent {
    pub sequence: u32,
    pub frame_id: u32,
    pub event_type: u32,
    pub flags: u32,
    pub args: [u32; 4],
    pub timestamp_us: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct VramRequest {
    pub sequence: u32,
    pub generation: u32,
    pub offset: u32,
    pub size: u32,
    pub flags: u32,
    pub status: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct VramResult {
    pub generation: u32,
    pub range_count: u32,
    pub bytes_copied: u32,
    pub first_failed_address: u32,
    pub copy_time_us: u32,
    pub status: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct FrameState {
    pub frame_id: u32,
    pub first_sequence: u32,
    pub last_sequence: u32,
    pub capture_state: u32,
    pub integrity_flags: u32,
    pub fallback_code: u32,
}

pub const fn frame_is_complete(frame: &FrameState) -> bool {
    frame.capture_state == FRAME_COMPLETE
        && frame.integrity_flags
            & (FLAG_NO_LOST_EVENTS
                | FLAG_ALL_LISTS_FINISHED
                | FLAG_ALL_VRAM_READY
                | FLAG_POINTERS_VALID
                | FLAG_LIMITS_NOT_REACHED
                | FLAG_GE_STATE_VALID
                | FLAG_GENERATIONS_MATCH)
            == (FLAG_NO_LOST_EVENTS
                | FLAG_ALL_LISTS_FINISHED
                | FLAG_ALL_VRAM_READY
                | FLAG_POINTERS_VALID
                | FLAG_LIMITS_NOT_REACHED
                | FLAG_GE_STATE_VALID
                | FLAG_GENERATIONS_MATCH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_accepts_its_own_version() {
        assert!(ChannelHeader::new().compatible());
    }

    #[test]
    fn header_rejects_wrong_magic() {
        let mut header = ChannelHeader::new();
        header.magic = 0;
        assert!(!header.compatible());
    }

    #[test]
    fn incomplete_frame_is_not_complete() {
        let frame = FrameState { capture_state: FRAME_COMPLETE, ..FrameState::default() };
        assert!(!frame_is_complete(&frame));
    }
}
