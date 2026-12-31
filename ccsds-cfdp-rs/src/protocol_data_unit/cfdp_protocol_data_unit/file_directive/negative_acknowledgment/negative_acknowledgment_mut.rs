pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::NegativeAcknowledgmentError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::segment_request::segment_request::SegmentRequest;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::segment_request::segment_request_mut::SegmentRequestMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item::FileSizeSensitiveDataItem;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item_mut::FileSizeSensitiveDataItemMut;

/// CCSDS 727.0-B-5 - 5.2.6 NAK PDU
pub struct NegativeAcknowledgmentMut<'a> {
    buffer: &'a mut [u8],
    file_size_sensitive_data_item_length: usize,
}

impl<'a> NegativeAcknowledgmentMut<'a> {
    /// CCSDS 727.0-B-5 - 5.2.6 NAK PDU
    pub fn new(buffer: &'a mut [u8], large_file_flag: LargeFileFlag) -> Result<Self, NegativeAcknowledgmentError> {
        let file_size_sensitive_data_item_length = large_file_flag.file_size_sensitive_data_item_length();

        if buffer.len() < 2 * file_size_sensitive_data_item_length || !buffer.len().is_multiple_of(2 * file_size_sensitive_data_item_length) {
            return Err(NegativeAcknowledgmentError::InvalidLength);
        }

        Ok(Self {
            buffer,
            file_size_sensitive_data_item_length,
        })
    }

    /// CCSDS 727.0-B-5 - 5.2.6 NAK PDU
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.6 NAK PDU
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.6 NAK PDU
    pub fn start_of_scope(&self) -> FileSizeSensitiveDataItem<'_> {
        let start_of_scope_start = 0usize;
        let start_of_scope_end = start_of_scope_start + self.file_size_sensitive_data_item_length;

        match FileSizeSensitiveDataItem::new(&self.buffer[start_of_scope_start..start_of_scope_end]) {
            Ok(start_of_scope) => start_of_scope,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6 NAK PDU
    pub fn start_of_scope_mut(&mut self) -> FileSizeSensitiveDataItemMut<'_> {
        let start_of_scope_start = 0usize;
        let start_of_scope_end = start_of_scope_start + self.file_size_sensitive_data_item_length;

        match FileSizeSensitiveDataItemMut::new(&mut self.buffer[start_of_scope_start..start_of_scope_end]) {
            Ok(start_of_scope) => start_of_scope,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6 NAK PDU
    pub fn end_of_scope(&self) -> FileSizeSensitiveDataItem<'_> {
        let start_of_scope_start = 0usize;
        let start_of_scope_end = start_of_scope_start + self.file_size_sensitive_data_item_length;
        let end_of_scope_start = start_of_scope_end;
        let end_of_scope_end = end_of_scope_start + self.file_size_sensitive_data_item_length;

        match FileSizeSensitiveDataItem::new(&self.buffer[end_of_scope_start..end_of_scope_end]) {
            Ok(end_of_scope) => end_of_scope,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6 NAK PDU
    pub fn end_of_scope_mut(&mut self) -> FileSizeSensitiveDataItemMut<'_> {
        let start_of_scope_start = 0usize;
        let start_of_scope_end = start_of_scope_start + self.file_size_sensitive_data_item_length;
        let end_of_scope_start = start_of_scope_end;
        let end_of_scope_end = end_of_scope_start + self.file_size_sensitive_data_item_length;

        match FileSizeSensitiveDataItemMut::new(&mut self.buffer[end_of_scope_start..end_of_scope_end]) {
            Ok(end_of_scope) => end_of_scope,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn number_of_segment_requests(&self) -> usize {
        self.buffer.len() / (2 * self.file_size_sensitive_data_item_length) - 1
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn segment_request(&self, index: usize) -> Option<SegmentRequest<'_>> {
        let segment_request_length = 2 * self.file_size_sensitive_data_item_length;

        if index >= self.number_of_segment_requests() {
            return None;
        }

        let segment_request_start = (index + 1) * segment_request_length;
        let segment_request_end = segment_request_start + segment_request_length;

        match SegmentRequest::new(&self.buffer[segment_request_start..segment_request_end]) {
            Ok(segment_request) => Some(segment_request),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6.2 NAK PDU
    pub fn segment_request_mut(&mut self, index: usize) -> Option<SegmentRequestMut<'_>> {
        let segment_request_length = 2 * self.file_size_sensitive_data_item_length;

        if index >= self.number_of_segment_requests() {
            return None;
        }

        let segment_request_start = (index + 1) * segment_request_length;
        let segment_request_end = segment_request_start + segment_request_length;

        match SegmentRequestMut::new(&mut self.buffer[segment_request_start..segment_request_end]) {
            Ok(segment_request) => Some(segment_request),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6 NAK PDU
    pub fn into_start_of_scope_mut(self) -> FileSizeSensitiveDataItemMut<'a> {
        let start_of_scope_start = 0usize;
        let start_of_scope_end = start_of_scope_start + self.file_size_sensitive_data_item_length;

        let buffer = self.buffer;

        match FileSizeSensitiveDataItemMut::new(&mut buffer[start_of_scope_start..start_of_scope_end]) {
            Ok(start_of_scope) => start_of_scope,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.6 NAK PDU
    pub fn into_end_of_scope_mut(self) -> FileSizeSensitiveDataItemMut<'a> {
        let start_of_scope_start = 0usize;
        let start_of_scope_end = start_of_scope_start + self.file_size_sensitive_data_item_length;
        let end_of_scope_start = start_of_scope_end;
        let end_of_scope_end = end_of_scope_start + self.file_size_sensitive_data_item_length;

        let buffer = self.buffer;

        match FileSizeSensitiveDataItemMut::new(&mut buffer[end_of_scope_start..end_of_scope_end]) {
            Ok(end_of_scope) => end_of_scope,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::NegativeAcknowledgmentError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::negative_acknowledgment_mut::NegativeAcknowledgmentMut;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;

    const OCTETS: [u8; 24] = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x04];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let negative_acknowledgment = NegativeAcknowledgmentMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

        assert_eq!(negative_acknowledgment.buffer(), &OCTETS);
        assert_eq!(negative_acknowledgment.start_of_scope().value(), 0);
        assert_eq!(negative_acknowledgment.end_of_scope().value(), 9);
        assert_eq!(negative_acknowledgment.number_of_segment_requests(), 2);
        assert_eq!(negative_acknowledgment.segment_request(0).unwrap().start_offset().value(), 1);
        assert_eq!(negative_acknowledgment.segment_request(1).unwrap().end_offset().value(), 4);
        assert!(negative_acknowledgment.segment_request(2).is_none());
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(NegativeAcknowledgmentMut::new(&mut [0u8; 0], LargeFileFlag::SmallFile).err(), Some(NegativeAcknowledgmentError::InvalidLength));
        assert_eq!(NegativeAcknowledgmentMut::new(&mut [0u8; 4], LargeFileFlag::SmallFile).err(), Some(NegativeAcknowledgmentError::InvalidLength));
        assert_eq!(NegativeAcknowledgmentMut::new(&mut [0u8; 12], LargeFileFlag::SmallFile).err(), Some(NegativeAcknowledgmentError::InvalidLength));
        assert_eq!(NegativeAcknowledgmentMut::new(&mut [0u8; 8], LargeFileFlag::LargeFile).err(), Some(NegativeAcknowledgmentError::InvalidLength));
        assert_eq!(NegativeAcknowledgmentMut::new(&mut [0u8; 24], LargeFileFlag::LargeFile).err(), Some(NegativeAcknowledgmentError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 24];
        let mut negative_acknowledgment = NegativeAcknowledgmentMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

        negative_acknowledgment.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(negative_acknowledgment.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 24];
        let mut negative_acknowledgment = NegativeAcknowledgmentMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

        assert_eq!(negative_acknowledgment.start_of_scope_mut().set_value(0), Ok(()));
        assert_eq!(negative_acknowledgment.end_of_scope_mut().set_value(9), Ok(()));

        for (index, (start_offset, end_offset)) in [(1, 2), (3, 4)].into_iter().enumerate() {
            let mut segment_request = negative_acknowledgment.segment_request_mut(index).unwrap();

            assert_eq!(segment_request.start_offset_mut().set_value(start_offset), Ok(()));
            assert_eq!(segment_request.end_offset_mut().set_value(end_offset), Ok(()));
        }

        assert!(negative_acknowledgment.segment_request_mut(2).is_none());
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let start_of_scope = NegativeAcknowledgmentMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap().into_start_of_scope_mut();
            let mut expected_buffer = OCTETS;

            assert_eq!(start_of_scope.buffer(), NegativeAcknowledgmentMut::new(&mut expected_buffer, LargeFileFlag::SmallFile).unwrap().start_of_scope().buffer());
        }

        {
            let mut buffer = OCTETS;
            let end_of_scope = NegativeAcknowledgmentMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap().into_end_of_scope_mut();
            let mut expected_buffer = OCTETS;

            assert_eq!(end_of_scope.buffer(), NegativeAcknowledgmentMut::new(&mut expected_buffer, LargeFileFlag::SmallFile).unwrap().end_of_scope().buffer());
        }
    }
}
