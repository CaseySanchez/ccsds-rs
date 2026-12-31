pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::segment_request::SegmentRequestError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::segment_request::SEGMENT_REQUEST_LARGE_FILE_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::segment_request::SEGMENT_REQUEST_SMALL_FILE_LENGTH;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item::FileSizeSensitiveDataItem;

/// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
pub struct SegmentRequest<'a> {
    buffer: &'a [u8],
}

impl<'a> SegmentRequest<'a> {
    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn new(buffer: &'a [u8]) -> Result<Self, SegmentRequestError> {
        if buffer.len() != SEGMENT_REQUEST_SMALL_FILE_LENGTH && buffer.len() != SEGMENT_REQUEST_LARGE_FILE_LENGTH {
            return Err(SegmentRequestError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn start_offset(&self) -> FileSizeSensitiveDataItem<'a> {
        let start_offset_start = 0usize;
        let start_offset_end = self.buffer.len() / 2;

        match FileSizeSensitiveDataItem::new(&self.buffer[start_offset_start..start_offset_end]) {
            Ok(start_offset) => start_offset,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn end_offset(&self) -> FileSizeSensitiveDataItem<'a> {
        let end_offset_start = self.buffer.len() / 2;
        let end_offset_end = self.buffer.len();

        match FileSizeSensitiveDataItem::new(&self.buffer[end_offset_start..end_offset_end]) {
            Ok(end_offset) => end_offset,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn into_start_offset(self) -> FileSizeSensitiveDataItem<'a> {
        let start_offset_start = 0usize;
        let start_offset_end = self.buffer.len() / 2;

        match FileSizeSensitiveDataItem::new(&self.buffer[start_offset_start..start_offset_end]) {
            Ok(start_offset) => start_offset,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn into_end_offset(self) -> FileSizeSensitiveDataItem<'a> {
        let end_offset_start = self.buffer.len() / 2;
        let end_offset_end = self.buffer.len();

        match FileSizeSensitiveDataItem::new(&self.buffer[end_offset_start..end_offset_end]) {
            Ok(end_offset) => end_offset,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::segment_request::SegmentRequestError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::segment_request::segment_request::SegmentRequest;

    const OCTETS: [u8; 8] = [0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x02];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let segment_request = SegmentRequest::new(&buffer).unwrap();

        assert_eq!(segment_request.buffer(), &OCTETS);
        assert_eq!(segment_request.start_offset().value(), 1);
        assert_eq!(segment_request.end_offset().value(), 2);
    }

    #[test]
    fn reads_large_file_offsets() {
        let buffer = [0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0];
        let segment_request = SegmentRequest::new(&buffer).unwrap();

        assert_eq!(segment_request.start_offset().value(), 1 << 32);
        assert_eq!(segment_request.end_offset().value(), 2 << 32);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(SegmentRequest::new(&[0u8; 0]).err(), Some(SegmentRequestError::InvalidLength));
        assert_eq!(SegmentRequest::new(&[0u8; 7]).err(), Some(SegmentRequestError::InvalidLength));
        assert_eq!(SegmentRequest::new(&[0u8; 9]).err(), Some(SegmentRequestError::InvalidLength));
        assert_eq!(SegmentRequest::new(&[0u8; 15]).err(), Some(SegmentRequestError::InvalidLength));
        assert_eq!(SegmentRequest::new(&[0u8; 17]).err(), Some(SegmentRequestError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let start_offset = SegmentRequest::new(&buffer).unwrap().into_start_offset();
            let expected_buffer = OCTETS;

            assert_eq!(start_offset.buffer(), SegmentRequest::new(&expected_buffer).unwrap().start_offset().buffer());
        }

        {
            let buffer = OCTETS;
            let end_offset = SegmentRequest::new(&buffer).unwrap().into_end_offset();
            let expected_buffer = OCTETS;

            assert_eq!(end_offset.buffer(), SegmentRequest::new(&expected_buffer).unwrap().end_offset().buffer());
        }
    }
}
