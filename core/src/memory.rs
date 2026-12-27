//! Portable PSP memory access abstraction.
//!
//! The real PSP hook will implement this trait with the correct address
//! translation. Host tests use SliceMemory and never touch physical memory.

pub trait PspMemory {
    fn read_u32(&self, address: u32) -> Option<u32>;

    fn read_bytes(&self, address: u32, output: &mut [u8]) -> bool {
        for (index, byte) in output.iter_mut().enumerate() {
            let Some(address) = address.checked_add(index as u32) else {
                return false;
            };
            let Some(value) = self.read_byte(address) else {
                return false;
            };
            *byte = value;
        }
        true
    }

    fn read_byte(&self, address: u32) -> Option<u8> {
        let aligned = address & !3;
        let shift = (address & 3) * 8;
        self.read_u32(aligned).map(|value| ((value >> shift) & 0xFF) as u8)
    }
}

pub struct SliceMemory<'a> {
    pub base: u32,
    pub bytes: &'a [u8],
}

impl<'a> SliceMemory<'a> {
    pub const fn new(base: u32, bytes: &'a [u8]) -> Self {
        Self { base, bytes }
    }

    fn offset(&self, address: u32, size: usize) -> Option<usize> {
        let offset = address.checked_sub(self.base)? as usize;
        offset.checked_add(size).filter(|&end| end <= self.bytes.len()).map(|_| offset)
    }
}

impl PspMemory for SliceMemory<'_> {
    fn read_u32(&self, address: u32) -> Option<u32> {
        let offset = self.offset(address, 4)?;
        Some(u32::from_le_bytes(self.bytes[offset..offset + 4].try_into().ok()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct AnyAddressMemory;

    impl PspMemory for AnyAddressMemory {
        fn read_u32(&self, _address: u32) -> Option<u32> {
            Some(u32::MAX)
        }
    }

    #[test]
    fn slice_memory_reads_aligned_words() {
        let memory = SliceMemory::new(0x1000, &[1, 2, 3, 4]);
        assert_eq!(memory.read_u32(0x1000), Some(0x04030201));
    }

    #[test]
    fn slice_memory_rejects_out_of_range_reads() {
        let memory = SliceMemory::new(0x1000, &[1, 2, 3]);
        assert_eq!(memory.read_u32(0x1000), None);
    }

    #[test]
    fn byte_reads_use_little_endian_addressing() {
        let memory = SliceMemory::new(0x1000, &[1, 2, 3, 4]);
        let mut out = [0; 2];
        assert!(memory.read_bytes(0x1001, &mut out));
        assert_eq!(out, [2, 3]);
    }

    #[test]
    fn byte_reads_reject_address_overflow() {
        let memory = AnyAddressMemory;
        let mut out = [0; 2];
        assert!(!memory.read_bytes(u32::MAX, &mut out));
    }
}
