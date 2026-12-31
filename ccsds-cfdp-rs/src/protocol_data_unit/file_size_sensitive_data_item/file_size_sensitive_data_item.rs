pub use crate::protocol_data_unit::file_size_sensitive_data_item::FileSizeSensitiveDataItemError;

use crate::protocol_data_unit::file_size_sensitive_data_item::FILE_SIZE_SENSITIVE_DATA_ITEM_LARGE_FILE_LENGTH;
use crate::protocol_data_unit::file_size_sensitive_data_item::FILE_SIZE_SENSITIVE_DATA_ITEM_SMALL_FILE_LENGTH;

/// CCSDS 727.0-B-5 - 5.1.10 File-Size Sensitive Data Items
pub struct FileSizeSensitiveDataItem<'a> {
    buffer: &'a [u8],
}

impl<'a> FileSizeSensitiveDataItem<'a> {
    /// CCSDS 727.0-B-5 - 5.1.10 File-Size Sensitive Data Items
    pub fn new(buffer: &'a [u8]) -> Result<Self, FileSizeSensitiveDataItemError> {
        if buffer.len() != FILE_SIZE_SENSITIVE_DATA_ITEM_SMALL_FILE_LENGTH && buffer.len() != FILE_SIZE_SENSITIVE_DATA_ITEM_LARGE_FILE_LENGTH {
            return Err(FileSizeSensitiveDataItemError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.1.10 File-Size Sensitive Data Items
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::file_size_sensitive_data_item::FileSizeSensitiveDataItemError;
    use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item::FileSizeSensitiveDataItem;

    const OCTETS: [u8; 4] = [0x01, 0x02, 0x03, 0x04];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let file_size_sensitive_data_item = FileSizeSensitiveDataItem::new(&buffer).unwrap();

        assert_eq!(file_size_sensitive_data_item.buffer(), &OCTETS);
        assert_eq!(file_size_sensitive_data_item.value(), 0x0102_0304);
    }

    #[test]
    fn reads_every_length() {
        assert_eq!(FileSizeSensitiveDataItem::new(&[0xFF; 4]).unwrap().value(), 0xFFFF_FFFF);
        assert_eq!(FileSizeSensitiveDataItem::new(&[0xFF; 8]).unwrap().value(), u64::MAX);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(FileSizeSensitiveDataItem::new(&[0u8; 0]).err(), Some(FileSizeSensitiveDataItemError::InvalidLength));
        assert_eq!(FileSizeSensitiveDataItem::new(&[0u8; 3]).err(), Some(FileSizeSensitiveDataItemError::InvalidLength));
        assert_eq!(FileSizeSensitiveDataItem::new(&[0u8; 5]).err(), Some(FileSizeSensitiveDataItemError::InvalidLength));
        assert_eq!(FileSizeSensitiveDataItem::new(&[0u8; 7]).err(), Some(FileSizeSensitiveDataItemError::InvalidLength));
        assert_eq!(FileSizeSensitiveDataItem::new(&[0u8; 9]).err(), Some(FileSizeSensitiveDataItemError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = FileSizeSensitiveDataItem::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
