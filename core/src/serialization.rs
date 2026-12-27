//! Deterministic little-endian serialization without heap allocation.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncodeError {
    Capacity,
}

pub struct Writer<const CAPACITY: usize> {
    bytes: [u8; CAPACITY],
    position: usize,
}

impl<const CAPACITY: usize> Writer<CAPACITY> {
    pub const fn new() -> Self {
        Self { bytes: [0; CAPACITY], position: 0 }
    }

    pub const fn position(&self) -> usize {
        self.position
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.bytes[..self.position]
    }

    pub fn write_u16(&mut self, value: u16) -> Result<(), EncodeError> {
        self.write_bytes(&value.to_le_bytes())
    }

    pub fn write_u32(&mut self, value: u32) -> Result<(), EncodeError> {
        self.write_bytes(&value.to_le_bytes())
    }

    pub fn write_u64(&mut self, value: u64) -> Result<(), EncodeError> {
        self.write_bytes(&value.to_le_bytes())
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) -> Result<(), EncodeError> {
        let end = self.position.checked_add(bytes.len()).ok_or(EncodeError::Capacity)?;
        if end > CAPACITY {
            return Err(EncodeError::Capacity);
        }
        self.bytes[self.position..end].copy_from_slice(bytes);
        self.position = end;
        Ok(())
    }
}

impl<const CAPACITY: usize> Default for Writer<CAPACITY> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_little_endian() {
        let mut writer = Writer::<8>::new();
        writer.write_u16(0x1234).unwrap();
        writer.write_u32(0xAABBCCDD).unwrap();
        assert_eq!(writer.as_slice(), &[0x34, 0x12, 0xDD, 0xCC, 0xBB, 0xAA]);
    }

    #[test]
    fn reports_capacity() {
        let mut writer = Writer::<2>::new();
        assert!(writer.write_u32(1).is_err());
        assert_eq!(writer.position(), 0);
    }
}
