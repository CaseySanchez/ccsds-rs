pub use crate::protocol_data_unit::file_size_sensitive_data_item::FileSizeSensitiveDataItemError;

use crate::protocol_data_unit::file_size_sensitive_data_item::FILE_SIZE_SENSITIVE_DATA_ITEM_LARGE_FILE_LENGTH;
use crate::protocol_data_unit::file_size_sensitive_data_item::FILE_SIZE_SENSITIVE_DATA_ITEM_SMALL_FILE_LENGTH;

/// CCSDS 727.0-B-5 - 5.1.10 File-Size Sensitive Data Items
pub struct FileSizeSensitiveDataItemMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> FileSizeSensitiveDataItemMut<'a> {
    /// CCSDS 727.0-B-5 - 5.1.10 File-Size Sensitive Data Items
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, FileSizeSensitiveDataItemError> {
        if buffer.len() != FILE_SIZE_SENSITIVE_DATA_ITEM_SMALL_FILE_LENGTH && buffer.len() != FILE_SIZE_SENSITIVE_DATA_ITEM_LARGE_FILE_LENGTH {
            return Err(FileSizeSensitiveDataItemError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.1.10 File-Size Sensitive Data Items
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.1.10 File-Size Sensitive Data Items
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.1.10 File-Size Sensitive Data Items
    pub fn value(&self) -> u64 {
        let mut value = 0u64;

        for octet in self.buffer.iter() {
            value <<= 8;
            value |= u64::from(*octet);
        }

        value
    }

    /// CCSDS 727.0-B-5 - 5.1.10 File-Size Sensitive Data Items
    pub fn set_value(&mut self, value: u64) -> Result<(), FileSizeSensitiveDataItemError> {
        let value_octets = value.to_be_bytes();
        let value_start = value_octets.len() - self.buffer.len();

        if value_octets[..value_start].iter().any(|octet| *octet != 0) {
            return Err(FileSizeSensitiveDataItemError::InvalidValue);
        }

        self.buffer.copy_from_slice(&value_octets[value_start..]);

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.1.10 File-Size Sensitive Data Items
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::file_size_sensitive_data_item::FileSizeSensitiveDataItemError;
    use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item_mut::FileSizeSensitiveDataItemMut;

    const OCTETS: [u8; 4] = [0x01, 0x02, 0x03, 0x04];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let file_size_sensitive_data_item = FileSizeSensitiveDataItemMut::new(&mut buffer).unwrap();

        assert_eq!(file_size_sensitive_data_item.buffer(), &OCTETS);
        assert_eq!(file_size_sensitive_data_item.value(), 0x0102_0304);
    }

    #[test]
    fn reads_every_length() {
        assert_eq!(FileSizeSensitiveDataItemMut::new(&mut [0xFF; 4]).unwrap().value(), 0xFFFF_FFFF);
        assert_eq!(FileSizeSensitiveDataItemMut::new(&mut [0xFF; 8]).unwrap().value(), u64::MAX);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(FileSizeSensitiveDataItemMut::new(&mut [0u8; 0]).err(), Some(FileSizeSensitiveDataItemError::InvalidLength));
        assert_eq!(FileSizeSensitiveDataItemMut::new(&mut [0u8; 3]).err(), Some(FileSizeSensitiveDataItemError::InvalidLength));
        assert_eq!(FileSizeSensitiveDataItemMut::new(&mut [0u8; 5]).err(), Some(FileSizeSensitiveDataItemError::InvalidLength));
        assert_eq!(FileSizeSensitiveDataItemMut::new(&mut [0u8; 7]).err(), Some(FileSizeSensitiveDataItemError::InvalidLength));
        assert_eq!(FileSizeSensitiveDataItemMut::new(&mut [0u8; 9]).err(), Some(FileSizeSensitiveDataItemError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 4];
        let mut file_size_sensitive_data_item = FileSizeSensitiveDataItemMut::new(&mut buffer).unwrap();

        file_size_sensitive_data_item.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(file_size_sensitive_data_item.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 4];
        let mut file_size_sensitive_data_item = FileSizeSensitiveDataItemMut::new(&mut buffer).unwrap();

        assert_eq!(file_size_sensitive_data_item.set_value(0x1_0000_0000), Err(FileSizeSensitiveDataItemError::InvalidValue));
        assert_eq!(file_size_sensitive_data_item.set_value(0x0102_0304), Ok(()));
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = FileSizeSensitiveDataItemMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
