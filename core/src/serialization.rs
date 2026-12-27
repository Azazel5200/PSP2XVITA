//! Deterministic little-endian serialization without heap allocation.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncodeError {
    Capacity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    Truncated,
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

pub struct Reader<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Reader<'a> {
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    pub const fn position(&self) -> usize {
        self.position
    }

    pub const fn remaining(&self) -> usize {
        self.bytes.len() - self.position
    }

    pub fn read_bytes(&mut self, length: usize) -> Result<&'a [u8], DecodeError> {
        let end = self.position.checked_add(length).ok_or(DecodeError::Truncated)?;
        if end > self.bytes.len() {
            return Err(DecodeError::Truncated);
        }
        let bytes = &self.bytes[self.position..end];
        self.position = end;
        Ok(bytes)
    }

    pub fn read_u16(&mut self) -> Result<u16, DecodeError> {
        let bytes = self.read_bytes(2)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    pub fn read_u32(&mut self) -> Result<u32, DecodeError> {
        let bytes = self.read_bytes(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    pub fn read_u64(&mut self) -> Result<u64, DecodeError> {
        let bytes = self.read_bytes(8)?;
        Ok(u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3],
            bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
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
    fn reports_capacity_without_advancing() {
        let mut writer = Writer::<2>::new();
        assert!(writer.write_u32(1).is_err());
        assert_eq!(writer.position(), 0);
    }

    #[test]
    fn reads_little_endian_and_tracks_position() {
        let mut reader = Reader::new(&[0x34, 0x12, 0xDD, 0xCC, 0xBB, 0xAA]);
        assert_eq!(reader.read_u16().unwrap(), 0x1234);
        assert_eq!(reader.read_u32().unwrap(), 0xAABBCCDD);
        assert_eq!(reader.position(), 6);
        assert_eq!(reader.remaining(), 0);
    }

    #[test]
    fn reports_truncated_input_without_advancing() {
        let mut reader = Reader::new(&[1, 2, 3]);
        assert_eq!(reader.read_u32(), Err(DecodeError::Truncated));
        assert_eq!(reader.position(), 0);
    }
}
