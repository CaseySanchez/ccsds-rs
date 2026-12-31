pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::keep_alive::KeepAliveError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item::FileSizeSensitiveDataItem;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item_mut::FileSizeSensitiveDataItemMut;

/// CCSDS 727.0-B-5 - 5.2.8 Keep Alive PDU
pub struct KeepAliveMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> KeepAliveMut<'a> {
    /// CCSDS 727.0-B-5 - 5.2.8 Keep Alive PDU
    pub fn new(buffer: &'a mut [u8], large_file_flag: LargeFileFlag) -> Result<Self, KeepAliveError> {
        if buffer.len() != large_file_flag.file_size_sensitive_data_item_length() {
            return Err(KeepAliveError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.2.8 Keep Alive PDU
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.8 Keep Alive PDU
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.8 Keep Alive PDU
    pub fn progress(&self) -> FileSizeSensitiveDataItem<'_> {
        let progress_start = 0usize;
        let progress_end = self.buffer.len();

        match FileSizeSensitiveDataItem::new(&self.buffer[progress_start..progress_end]) {
            Ok(progress) => progress,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.8 Keep Alive PDU
    pub fn progress_mut(&mut self) -> FileSizeSensitiveDataItemMut<'_> {
        let progress_start = 0usize;
        let progress_end = self.buffer.len();

        match FileSizeSensitiveDataItemMut::new(&mut self.buffer[progress_start..progress_end]) {
            Ok(progress) => progress,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.8 Keep Alive PDU
    pub fn into_progress_mut(self) -> FileSizeSensitiveDataItemMut<'a> {
        let progress_start = 0usize;
        let progress_end = self.buffer.len();

        let buffer = self.buffer;

        match FileSizeSensitiveDataItemMut::new(&mut buffer[progress_start..progress_end]) {
            Ok(progress) => progress,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::keep_alive::KeepAliveError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::keep_alive::keep_alive_mut::KeepAliveMut;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;

    const OCTETS: [u8; 4] = [0x00, 0x00, 0x01, 0x00];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let keep_alive = KeepAliveMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

        assert_eq!(keep_alive.buffer(), &OCTETS);
        assert_eq!(keep_alive.progress().value(), 256);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(KeepAliveMut::new(&mut [0u8; 0], LargeFileFlag::SmallFile).err(), Some(KeepAliveError::InvalidLength));
        assert_eq!(KeepAliveMut::new(&mut [0u8; 3], LargeFileFlag::SmallFile).err(), Some(KeepAliveError::InvalidLength));
        assert_eq!(KeepAliveMut::new(&mut [0u8; 8], LargeFileFlag::SmallFile).err(), Some(KeepAliveError::InvalidLength));
        assert_eq!(KeepAliveMut::new(&mut [0u8; 4], LargeFileFlag::LargeFile).err(), Some(KeepAliveError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 4];
        let mut keep_alive = KeepAliveMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

        keep_alive.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(keep_alive.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 4];
        let mut keep_alive = KeepAliveMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

        assert_eq!(keep_alive.progress_mut().set_value(256), Ok(()));
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let progress = KeepAliveMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap().into_progress_mut();
            let mut expected_buffer = OCTETS;

            assert_eq!(progress.buffer(), KeepAliveMut::new(&mut expected_buffer, LargeFileFlag::SmallFile).unwrap().progress().buffer());
        }
    }
}
