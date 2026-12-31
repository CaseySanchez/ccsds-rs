pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::segment_request::SegmentRequestError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::segment_request::SEGMENT_REQUEST_LARGE_FILE_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::segment_request::SEGMENT_REQUEST_SMALL_FILE_LENGTH;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item::FileSizeSensitiveDataItem;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item_mut::FileSizeSensitiveDataItemMut;

/// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
pub struct SegmentRequestMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> SegmentRequestMut<'a> {
    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, SegmentRequestError> {
        if buffer.len() != SEGMENT_REQUEST_SMALL_FILE_LENGTH && buffer.len() != SEGMENT_REQUEST_LARGE_FILE_LENGTH {
            return Err(SegmentRequestError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn start_offset(&self) -> FileSizeSensitiveDataItem<'_> {
        let start_offset_start = 0usize;
        let start_offset_end = self.buffer.len() / 2;

        match FileSizeSensitiveDataItem::new(&self.buffer[start_offset_start..start_offset_end]) {
            Ok(start_offset) => start_offset,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn start_offset_mut(&mut self) -> FileSizeSensitiveDataItemMut<'_> {
        let start_offset_start = 0usize;
        let start_offset_end = self.buffer.len() / 2;

        match FileSizeSensitiveDataItemMut::new(&mut self.buffer[start_offset_start..start_offset_end]) {
            Ok(start_offset) => start_offset,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn end_offset(&self) -> FileSizeSensitiveDataItem<'_> {
        let end_offset_start = self.buffer.len() / 2;
        let end_offset_end = self.buffer.len();

        match FileSizeSensitiveDataItem::new(&self.buffer[end_offset_start..end_offset_end]) {
            Ok(end_offset) => end_offset,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn end_offset_mut(&mut self) -> FileSizeSensitiveDataItemMut<'_> {
        let end_offset_start = self.buffer.len() / 2;
        let end_offset_end = self.buffer.len();

        match FileSizeSensitiveDataItemMut::new(&mut self.buffer[end_offset_start..end_offset_end]) {
            Ok(end_offset) => end_offset,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn into_start_offset_mut(self) -> FileSizeSensitiveDataItemMut<'a> {
        let start_offset_start = 0usize;
        let start_offset_end = self.buffer.len() / 2;

        let buffer = self.buffer;

        match FileSizeSensitiveDataItemMut::new(&mut buffer[start_offset_start..start_offset_end]) {
            Ok(start_offset) => start_offset,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn into_end_offset_mut(self) -> FileSizeSensitiveDataItemMut<'a> {
        let end_offset_start = self.buffer.len() / 2;
        let end_offset_end = self.buffer.len();

        let buffer = self.buffer;

        match FileSizeSensitiveDataItemMut::new(&mut buffer[end_offset_start..end_offset_end]) {
            Ok(end_offset) => end_offset,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::segment_request::SegmentRequestError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::segment_request::segment_request_mut::SegmentRequestMut;

    const OCTETS: [u8; 8] = [0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x02];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let segment_request = SegmentRequestMut::new(&mut buffer).unwrap();

        assert_eq!(segment_request.buffer(), &OCTETS);
        assert_eq!(segment_request.start_offset().value(), 1);
        assert_eq!(segment_request.end_offset().value(), 2);
    }

    #[test]
    fn reads_large_file_offsets() {
        let mut buffer = [0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0];
        let segment_request = SegmentRequestMut::new(&mut buffer).unwrap();

        assert_eq!(segment_request.start_offset().value(), 1 << 32);
        assert_eq!(segment_request.end_offset().value(), 2 << 32);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(SegmentRequestMut::new(&mut [0u8; 0]).err(), Some(SegmentRequestError::InvalidLength));
        assert_eq!(SegmentRequestMut::new(&mut [0u8; 7]).err(), Some(SegmentRequestError::InvalidLength));
        assert_eq!(SegmentRequestMut::new(&mut [0u8; 9]).err(), Some(SegmentRequestError::InvalidLength));
        assert_eq!(SegmentRequestMut::new(&mut [0u8; 15]).err(), Some(SegmentRequestError::InvalidLength));
        assert_eq!(SegmentRequestMut::new(&mut [0u8; 17]).err(), Some(SegmentRequestError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 8];
        let mut segment_request = SegmentRequestMut::new(&mut buffer).unwrap();

        segment_request.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(segment_request.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 8];
        let mut segment_request = SegmentRequestMut::new(&mut buffer).unwrap();

        assert_eq!(segment_request.start_offset_mut().set_value(1), Ok(()));
        assert_eq!(segment_request.end_offset_mut().set_value(2), Ok(()));
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let start_offset = SegmentRequestMut::new(&mut buffer).unwrap().into_start_offset_mut();
            let mut expected_buffer = OCTETS;

            assert_eq!(start_offset.buffer(), SegmentRequestMut::new(&mut expected_buffer).unwrap().start_offset().buffer());
        }

        {
            let mut buffer = OCTETS;
            let end_offset = SegmentRequestMut::new(&mut buffer).unwrap().into_end_offset_mut();
            let mut expected_buffer = OCTETS;

            assert_eq!(end_offset.buffer(), SegmentRequestMut::new(&mut expected_buffer).unwrap().end_offset().buffer());
        }
    }
}
