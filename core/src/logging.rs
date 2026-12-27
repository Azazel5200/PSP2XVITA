//! Fixed-size diagnostic records for the PSP2XVita pipeline.
//!
//! The core never writes files. Platform code can export these records later.

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Info = 1,
    Frame = 2,
    Warn = 3,
    Error = 4,
    Trace = 5,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct LogRecord {
    pub sequence: u32,
    pub timestamp_us: u64,
    pub frame_id: u32,
    pub level: u8,
    pub module: u8,
    pub code: u16,
    pub value0: u32,
    pub value1: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogRing<const CAPACITY: usize> {
    records: [LogRecord; CAPACITY],
    next_sequence: u32,
    lost_records: u32,
}

impl<const CAPACITY: usize> LogRing<CAPACITY> {
    pub const fn new() -> Self {
        assert!(CAPACITY > 0);
        Self {
            records: [LogRecord {
                sequence: u32::MAX,
                timestamp_us: 0,
                frame_id: 0,
                level: 0,
                module: 0,
                code: 0,
                value0: 0,
                value1: 0,
            }; CAPACITY],
            next_sequence: 0,
            lost_records: 0,
        }
    }

    pub fn push(&mut self, mut record: LogRecord) -> u32 {
        let sequence = self.next_sequence;
        if sequence >= CAPACITY as u32 {
            self.lost_records = self.lost_records.saturating_add(1);
        }
        record.sequence = sequence;
        self.records[(sequence as usize) % CAPACITY] = record;
        self.next_sequence = sequence.wrapping_add(1);
        sequence
    }

    pub const fn next_sequence(&self) -> u32 {
        self.next_sequence
    }

    pub const fn lost_records(&self) -> u32 {
        self.lost_records
    }

    pub fn read(&self, sequence: u32) -> Option<LogRecord> {
        let record = self.records[(sequence as usize) % CAPACITY];
        (record.sequence == sequence).then_some(record)
    }
}

impl<const CAPACITY: usize> Default for LogRing<CAPACITY> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_keeps_recent_records_and_detects_old_ones() {
        let mut ring = LogRing::<2>::new();
        ring.push(LogRecord { frame_id: 1, ..LogRecord::default() });
        ring.push(LogRecord { frame_id: 2, ..LogRecord::default() });
        ring.push(LogRecord { frame_id: 3, ..LogRecord::default() });

        assert!(ring.read(1).is_none());
        assert_eq!(ring.read(2).unwrap().frame_id, 3);
        assert_eq!(ring.lost_records(), 1);
    }
}
