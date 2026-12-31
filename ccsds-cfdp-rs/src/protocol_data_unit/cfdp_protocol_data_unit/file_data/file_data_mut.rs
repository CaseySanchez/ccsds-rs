pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::FileDataError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::SEGMENT_ADMINISTRATIVE_OCTET_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::SEGMENT_METADATA_LENGTH_MAXIMUM;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentMetadataFlag;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item::FileSizeSensitiveDataItem;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item_mut::FileSizeSensitiveDataItemMut;

/// CCSDS 727.0-B-5 - 5.3 File Data PDU
pub struct FileDataMut<'a> {
    buffer: &'a mut [u8],
    file_size_sensitive_data_item_length: usize,
    segment_metadata_flag: SegmentMetadataFlag,
}

impl<'a> FileDataMut<'a> {
    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn new(buffer: &'a mut [u8], segment_metadata_flag: SegmentMetadataFlag, large_file_flag: LargeFileFlag) -> Result<Self, FileDataError> {
        let file_size_sensitive_data_item_length = large_file_flag.file_size_sensitive_data_item_length();

        let segment_administrative_octet_length = match segment_metadata_flag {
            SegmentMetadataFlag::NotPresent => 0,
            SegmentMetadataFlag::Present => SEGMENT_ADMINISTRATIVE_OCTET_LENGTH,
        };

        if buffer.len() < segment_administrative_octet_length + file_size_sensitive_data_item_length {
            return Err(FileDataError::InvalidLength);
        }

        Ok(Self {
            buffer,
            file_size_sensitive_data_item_length,
            segment_metadata_flag,
        })
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn validate(&self) -> Result<(), FileDataError> {
        match self.offset() {
            Ok(_) => Ok(()),
            Err(file_data_error) => Err(file_data_error),
        }
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn record_continuation_state(&self) -> Option<RecordContinuationState> {
        if self.segment_metadata_flag == SegmentMetadataFlag::NotPresent {
            return None;
        }

        let mut record_continuation_state = 0u8;

        record_continuation_state |= (self.buffer[0] & 0b1100_0000) >> 6;

        match RecordContinuationState::try_from(record_continuation_state) {
            Ok(record_continuation_state) => Some(record_continuation_state),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn set_record_continuation_state(&mut self, record_continuation_state: RecordContinuationState) -> Result<(), FileDataError> {
        if self.segment_metadata_flag == SegmentMetadataFlag::NotPresent {
            return Err(FileDataError::AbsentSegmentMetadata);
        }

        self.buffer[0] = (self.buffer[0] & 0b0011_1111) | (u8::from(record_continuation_state) << 6);

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn segment_metadata_length(&self) -> Option<u8> {
        if self.segment_metadata_flag == SegmentMetadataFlag::NotPresent {
            return None;
        }

        let mut segment_metadata_length = 0u8;

        segment_metadata_length |= self.buffer[0] & 0b0011_1111;

        Some(segment_metadata_length)
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn set_segment_metadata_length(&mut self, segment_metadata_length: u8) -> Result<(), FileDataError> {
        if self.segment_metadata_flag == SegmentMetadataFlag::NotPresent {
            return Err(FileDataError::AbsentSegmentMetadata);
        }

        if segment_metadata_length > SEGMENT_METADATA_LENGTH_MAXIMUM {
            return Err(FileDataError::InvalidSegmentMetadataLength);
        }

        self.buffer[0] = (self.buffer[0] & 0b1100_0000) | segment_metadata_length;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn segment_metadata(&self) -> Result<Option<&'_ [u8]>, FileDataError> {
        let segment_metadata_length = match self.segment_metadata_length() {
            Some(segment_metadata_length) if segment_metadata_length > 0 => usize::from(segment_metadata_length),
            _ => return Ok(None),
        };

        let segment_metadata_start = SEGMENT_ADMINISTRATIVE_OCTET_LENGTH;
        let segment_metadata_end = segment_metadata_start + segment_metadata_length;

        match self.buffer.get(segment_metadata_start..segment_metadata_end) {
            Some(segment_metadata) => Ok(Some(segment_metadata)),
            None => Err(FileDataError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn segment_metadata_mut(&mut self) -> Result<Option<&mut [u8]>, FileDataError> {
        let segment_metadata_length = match self.segment_metadata_length() {
            Some(segment_metadata_length) if segment_metadata_length > 0 => usize::from(segment_metadata_length),
            _ => return Ok(None),
        };

        let segment_metadata_start = SEGMENT_ADMINISTRATIVE_OCTET_LENGTH;
        let segment_metadata_end = segment_metadata_start + segment_metadata_length;

        match self.buffer.get_mut(segment_metadata_start..segment_metadata_end) {
            Some(segment_metadata) => Ok(Some(segment_metadata)),
            None => Err(FileDataError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn offset(&self) -> Result<FileSizeSensitiveDataItem<'_>, FileDataError> {
        let offset_start = match self.segment_metadata_length() {
            Some(segment_metadata_length) => SEGMENT_ADMINISTRATIVE_OCTET_LENGTH + usize::from(segment_metadata_length),
            None => 0,
        };
        let offset_end = offset_start + self.file_size_sensitive_data_item_length;

        let offset_buffer = match self.buffer.get(offset_start..offset_end) {
            Some(offset_buffer) => offset_buffer,
            None => return Err(FileDataError::InvalidLength),
        };

        match FileSizeSensitiveDataItem::new(offset_buffer) {
            Ok(offset) => Ok(offset),
            Err(_) => Err(FileDataError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn offset_mut(&mut self) -> Result<FileSizeSensitiveDataItemMut<'_>, FileDataError> {
        let offset_start = match self.segment_metadata_length() {
            Some(segment_metadata_length) => SEGMENT_ADMINISTRATIVE_OCTET_LENGTH + usize::from(segment_metadata_length),
            None => 0,
        };
        let offset_end = offset_start + self.file_size_sensitive_data_item_length;

        let offset_buffer = match self.buffer.get_mut(offset_start..offset_end) {
            Some(offset_buffer) => offset_buffer,
            None => return Err(FileDataError::InvalidLength),
        };

        match FileSizeSensitiveDataItemMut::new(offset_buffer) {
            Ok(offset) => Ok(offset),
            Err(_) => Err(FileDataError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn file_data(&self) -> Result<&'_ [u8], FileDataError> {
        let offset_start = match self.segment_metadata_length() {
            Some(segment_metadata_length) => SEGMENT_ADMINISTRATIVE_OCTET_LENGTH + usize::from(segment_metadata_length),
            None => 0,
        };
        let offset_end = offset_start + self.file_size_sensitive_data_item_length;
        let file_data_start = offset_end;

        match self.buffer.get(file_data_start..) {
            Some(file_data) => Ok(file_data),
            None => Err(FileDataError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn file_data_mut(&mut self) -> Result<&mut [u8], FileDataError> {
        let offset_start = match self.segment_metadata_length() {
            Some(segment_metadata_length) => SEGMENT_ADMINISTRATIVE_OCTET_LENGTH + usize::from(segment_metadata_length),
            None => 0,
        };
        let offset_end = offset_start + self.file_size_sensitive_data_item_length;
        let file_data_start = offset_end;

        match self.buffer.get_mut(file_data_start..) {
            Some(file_data) => Ok(file_data),
            None => Err(FileDataError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn into_offset_mut(self) -> Result<FileSizeSensitiveDataItemMut<'a>, FileDataError> {
        let offset_start = match self.segment_metadata_length() {
            Some(segment_metadata_length) => SEGMENT_ADMINISTRATIVE_OCTET_LENGTH + usize::from(segment_metadata_length),
            None => 0,
        };
        let offset_end = offset_start + self.file_size_sensitive_data_item_length;

        let buffer = self.buffer;

        let offset_buffer = match buffer.get_mut(offset_start..offset_end) {
            Some(offset_buffer) => offset_buffer,
            None => return Err(FileDataError::InvalidLength),
        };

        match FileSizeSensitiveDataItemMut::new(offset_buffer) {
            Ok(offset) => Ok(offset),
            Err(_) => Err(FileDataError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::FileDataError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::file_data_mut::FileDataMut;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentMetadataFlag;

    const OCTETS: [u8; 9] = [0xC2, 0xAA, 0xBB, 0x00, 0x00, 0x00, 0x05, 0x01, 0x02];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let file_data = FileDataMut::new(&mut buffer, SegmentMetadataFlag::Present, LargeFileFlag::SmallFile).unwrap();

        assert_eq!(file_data.buffer(), &OCTETS);
        assert_eq!(file_data.record_continuation_state(), Some(RecordContinuationState::StartAndEndOfRecord));
        assert_eq!(file_data.segment_metadata_length(), Some(2));
        assert_eq!(file_data.segment_metadata().unwrap().unwrap(), &[0xAA, 0xBB]);
        assert_eq!(file_data.offset().unwrap().value(), 5);
        assert_eq!(file_data.file_data().unwrap(), &[1, 2]);
        assert_eq!(file_data.validate(), Ok(()));
    }

    #[test]
    fn reads_absent_segment_metadata() {
        let mut buffer = [0, 0, 0, 0, 0, 0, 0, 7, 9];
        let mut file_data = FileDataMut::new(&mut buffer, SegmentMetadataFlag::NotPresent, LargeFileFlag::LargeFile).unwrap();

        assert!(file_data.record_continuation_state().is_none());
        assert!(file_data.segment_metadata_length().is_none());
        assert!(file_data.segment_metadata().unwrap().is_none());
        assert_eq!(file_data.offset().unwrap().value(), 7);
        assert_eq!(file_data.file_data().unwrap(), &[9]);
        assert_eq!(file_data.set_record_continuation_state(RecordContinuationState::StartOfRecord), Err(FileDataError::AbsentSegmentMetadata));
        assert_eq!(file_data.set_segment_metadata_length(1), Err(FileDataError::AbsentSegmentMetadata));
        assert!(file_data.segment_metadata_mut().unwrap().is_none());
    }

    #[test]
    fn rejects_truncated_segment_metadata() {
        let mut buffer = [0x05, 0, 0, 0, 0];
        let file_data = FileDataMut::new(&mut buffer, SegmentMetadataFlag::Present, LargeFileFlag::SmallFile).unwrap();

        assert_eq!(file_data.segment_metadata(), Err(FileDataError::InvalidLength));
        assert_eq!(file_data.offset().err(), Some(FileDataError::InvalidLength));
        assert_eq!(file_data.file_data(), Err(FileDataError::InvalidLength));
        assert_eq!(file_data.validate(), Err(FileDataError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(FileDataMut::new(&mut [0u8; 0], SegmentMetadataFlag::Present, LargeFileFlag::SmallFile).err(), Some(FileDataError::InvalidLength));
        assert_eq!(FileDataMut::new(&mut [0u8; 4], SegmentMetadataFlag::Present, LargeFileFlag::SmallFile).err(), Some(FileDataError::InvalidLength));
        assert_eq!(FileDataMut::new(&mut [0u8; 3], SegmentMetadataFlag::NotPresent, LargeFileFlag::SmallFile).err(), Some(FileDataError::InvalidLength));
        assert_eq!(FileDataMut::new(&mut [0u8; 8], SegmentMetadataFlag::Present, LargeFileFlag::LargeFile).err(), Some(FileDataError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 9];
        let mut file_data = FileDataMut::new(&mut buffer, SegmentMetadataFlag::Present, LargeFileFlag::SmallFile).unwrap();

        file_data.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(file_data.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 9];
        let mut file_data = FileDataMut::new(&mut buffer, SegmentMetadataFlag::Present, LargeFileFlag::SmallFile).unwrap();

        assert_eq!(file_data.set_record_continuation_state(RecordContinuationState::StartAndEndOfRecord), Ok(()));
        assert_eq!(file_data.set_segment_metadata_length(64), Err(FileDataError::InvalidSegmentMetadataLength));
        assert_eq!(file_data.set_segment_metadata_length(2), Ok(()));
        file_data.segment_metadata_mut().unwrap().unwrap().copy_from_slice(&[0xAA, 0xBB]);
        assert_eq!(file_data.offset_mut().unwrap().set_value(5), Ok(()));
        file_data.file_data_mut().unwrap().copy_from_slice(&[1, 2]);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let offset = FileDataMut::new(&mut buffer, SegmentMetadataFlag::Present, LargeFileFlag::SmallFile).unwrap().into_offset_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(offset.buffer(), FileDataMut::new(&mut expected_buffer, SegmentMetadataFlag::Present, LargeFileFlag::SmallFile).unwrap().offset().unwrap().buffer());
        }
    }
}
