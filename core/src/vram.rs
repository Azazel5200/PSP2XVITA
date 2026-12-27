//! VRAM range generations shared by capture, copy and replay.

pub const BLOCK_SIZE: u32 = 1024;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Range {
    pub offset: u32,
    pub size: u32,
}

impl Range {
    pub const fn end(&self) -> Option<u32> {
        self.offset.checked_add(self.size)
    }

    pub const fn valid(&self) -> bool {
        self.size > 0 && self.end().is_some()
    }

    pub const fn contains(&self, offset: u32, size: u32) -> bool {
        match (self.end(), offset.checked_add(size)) {
            (Some(end), Some(request_end)) => offset >= self.offset && request_end <= end,
            _ => false,
        }
    }

    pub const fn block_aligned(&self) -> bool {
        self.offset % BLOCK_SIZE == 0 && self.size % BLOCK_SIZE == 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenerationState {
    Empty,
    Requested,
    Copying,
    Ready,
    Failed,
    TimedOut,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Generation<const MAX_RANGES: usize> {
    pub number: u32,
    pub state: GenerationState,
    pub ranges: [Range; MAX_RANGES],
    pub range_count: usize,
}

impl<const MAX_RANGES: usize> Generation<MAX_RANGES> {
    pub const fn empty() -> Self {
        Self {
            number: 0,
            state: GenerationState::Empty,
            ranges: [Range { offset: 0, size: 0 }; MAX_RANGES],
            range_count: 0,
        }
    }

    pub fn request(&mut self, number: u32, ranges: &[Range]) -> bool {
        if ranges.len() > MAX_RANGES || ranges.iter().any(|range| !range.valid()) {
            return false;
        }
        self.number = number;
        self.state = GenerationState::Requested;
        self.range_count = ranges.len();
        self.ranges[..ranges.len()].copy_from_slice(ranges);
        true
    }

    pub fn set_state(&mut self, state: GenerationState) {
        self.state = state;
    }

    pub fn is_ready(&self, wanted: Range) -> bool {
        wanted.valid()
            && self.state == GenerationState::Ready
            && self.ranges[..self.range_count]
                .iter()
                .any(|range| range.contains(wanted.offset, wanted.size))
    }
}

impl<const MAX_RANGES: usize> Default for Generation<MAX_RANGES> {
    fn default() -> Self {
        Self::empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_checks_overflow_and_containment() {
        let range = Range { offset: 1024, size: 1024 };
        assert!(range.valid());
        assert!(range.contains(1024, 512));
        assert!(!range.contains(0, 1024));
        assert!(!Range { offset: u32::MAX, size: 2 }.valid());
    }

    #[test]
    fn generation_is_not_ready_until_marked() {
        let mut generation = Generation::<2>::default();
        let ranges = [Range { offset: 0, size: BLOCK_SIZE }];
        assert!(generation.request(4, &ranges));
        assert!(!generation.is_ready(ranges[0]));
        generation.set_state(GenerationState::Ready);
        assert!(generation.is_ready(ranges[0]));
    }

    #[test]
    fn generation_rejects_too_many_or_invalid_ranges() {
        let mut generation = Generation::<1>::default();
        let too_many = [Range::default(), Range::default()];
        assert!(!generation.request(1, &too_many));
        assert!(!generation.request(2, &[Range::default()]));
        assert!(!generation.request(3, &[Range { offset: u32::MAX, size: 2 }]));
    }

    #[test]
    fn generation_does_not_accept_empty_wanted_range() {
        let mut generation = Generation::<1>::default();
        let range = Range { offset: 0, size: BLOCK_SIZE };
        assert!(generation.request(1, &[range]));
        generation.set_state(GenerationState::Ready);
        assert!(!generation.is_ready(Range { offset: 0, size: 0 }));
    }
}
