pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::keep_alive::KeepAliveError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item::FileSizeSensitiveDataItem;

/// CCSDS 727.0-B-5 - 5.2.8 Keep Alive PDU
pub struct KeepAlive<'a> {
    buffer: &'a [u8],
}

impl<'a> KeepAlive<'a> {
    /// CCSDS 727.0-B-5 - 5.2.8 Keep Alive PDU
    pub fn new(buffer: &'a [u8], large_file_flag: LargeFileFlag) -> Result<Self, KeepAliveError> {
        if buffer.len() != large_file_flag.file_size_sensitive_data_item_length() {
            return Err(KeepAliveError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.2.8 Keep Alive PDU
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.8 Keep Alive PDU
    pub fn progress(&self) -> FileSizeSensitiveDataItem<'a> {
        let progress_start = 0usize;
        let progress_end = self.buffer.len();

        match FileSizeSensitiveDataItem::new(&self.buffer[progress_start..progress_end]) {
            Ok(progress) => progress,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.8 Keep Alive PDU
    pub fn into_progress(self) -> FileSizeSensitiveDataItem<'a> {
        let progress_start = 0usize;
        let progress_end = self.buffer.len();

        match FileSizeSensitiveDataItem::new(&self.buffer[progress_start..progress_end]) {
            Ok(progress) => progress,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::keep_alive::KeepAliveError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::keep_alive::keep_alive::KeepAlive;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;

    const OCTETS: [u8; 4] = [0x00, 0x00, 0x01, 0x00];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let keep_alive = KeepAlive::new(&buffer, LargeFileFlag::SmallFile).unwrap();

        assert_eq!(keep_alive.buffer(), &OCTETS);
        assert_eq!(keep_alive.progress().value(), 256);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(KeepAlive::new(&[0u8; 0], LargeFileFlag::SmallFile).err(), Some(KeepAliveError::InvalidLength));
        assert_eq!(KeepAlive::new(&[0u8; 3], LargeFileFlag::SmallFile).err(), Some(KeepAliveError::InvalidLength));
        assert_eq!(KeepAlive::new(&[0u8; 8], LargeFileFlag::SmallFile).err(), Some(KeepAliveError::InvalidLength));
        assert_eq!(KeepAlive::new(&[0u8; 4], LargeFileFlag::LargeFile).err(), Some(KeepAliveError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let progress = KeepAlive::new(&buffer, LargeFileFlag::SmallFile).unwrap().into_progress();
            let expected_buffer = OCTETS;

            assert_eq!(progress.buffer(), KeepAlive::new(&expected_buffer, LargeFileFlag::SmallFile).unwrap().progress().buffer());
        }
    }
}
