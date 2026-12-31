pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::FileDataError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::SEGMENT_ADMINISTRATIVE_OCTET_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentMetadataFlag;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item::FileSizeSensitiveDataItem;

/// CCSDS 727.0-B-5 - 5.3 File Data PDU
pub struct FileData<'a> {
    buffer: &'a [u8],
    file_size_sensitive_data_item_length: usize,
    segment_metadata_flag: SegmentMetadataFlag,
}

impl<'a> FileData<'a> {
    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn new(buffer: &'a [u8], segment_metadata_flag: SegmentMetadataFlag, large_file_flag: LargeFileFlag) -> Result<Self, FileDataError> {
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
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn segment_metadata_length(&self) -> Option<u8> {
        if self.segment_metadata_flag == SegmentMetadataFlag::NotPresent {
            return None;
        }

        let mut segment_metadata_length = 0u8;

        segment_metadata_length |= self.buffer[0] & 0b0011_1111;

        Some(segment_metadata_length)
    }

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    pub fn segment_metadata(&self) -> Result<Option<&'a [u8]>, FileDataError> {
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
    pub fn offset(&self) -> Result<FileSizeSensitiveDataItem<'a>, FileDataError> {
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
    pub fn file_data(&self) -> Result<&'a [u8], FileDataError> {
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
    pub fn into_offset(self) -> Result<FileSizeSensitiveDataItem<'a>, FileDataError> {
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
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::FileDataError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::file_data::FileData;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentMetadataFlag;

    const OCTETS: [u8; 9] = [0xC2, 0xAA, 0xBB, 0x00, 0x00, 0x00, 0x05, 0x01, 0x02];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let file_data = FileData::new(&buffer, SegmentMetadataFlag::Present, LargeFileFlag::SmallFile).unwrap();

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
        let buffer = [0, 0, 0, 0, 0, 0, 0, 7, 9];
        let file_data = FileData::new(&buffer, SegmentMetadataFlag::NotPresent, LargeFileFlag::LargeFile).unwrap();

        assert!(file_data.record_continuation_state().is_none());
        assert!(file_data.segment_metadata_length().is_none());
        assert!(file_data.segment_metadata().unwrap().is_none());
        assert_eq!(file_data.offset().unwrap().value(), 7);
        assert_eq!(file_data.file_data().unwrap(), &[9]);
    }

    #[test]
    fn rejects_truncated_segment_metadata() {
        let buffer = [0x05, 0, 0, 0, 0];
        let file_data = FileData::new(&buffer, SegmentMetadataFlag::Present, LargeFileFlag::SmallFile).unwrap();

        assert_eq!(file_data.segment_metadata(), Err(FileDataError::InvalidLength));
        assert_eq!(file_data.offset().err(), Some(FileDataError::InvalidLength));
        assert_eq!(file_data.file_data(), Err(FileDataError::InvalidLength));
        assert_eq!(file_data.validate(), Err(FileDataError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(FileData::new(&[0u8; 0], SegmentMetadataFlag::Present, LargeFileFlag::SmallFile).err(), Some(FileDataError::InvalidLength));
        assert_eq!(FileData::new(&[0u8; 4], SegmentMetadataFlag::Present, LargeFileFlag::SmallFile).err(), Some(FileDataError::InvalidLength));
        assert_eq!(FileData::new(&[0u8; 3], SegmentMetadataFlag::NotPresent, LargeFileFlag::SmallFile).err(), Some(FileDataError::InvalidLength));
        assert_eq!(FileData::new(&[0u8; 8], SegmentMetadataFlag::Present, LargeFileFlag::LargeFile).err(), Some(FileDataError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let offset = FileData::new(&buffer, SegmentMetadataFlag::Present, LargeFileFlag::SmallFile).unwrap().into_offset().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(offset.buffer(), FileData::new(&expected_buffer, SegmentMetadataFlag::Present, LargeFileFlag::SmallFile).unwrap().offset().unwrap().buffer());
        }
    }
}
