pub mod file_data;
pub mod file_data_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileDataError {
    InvalidLength,
    AbsentSegmentMetadata,
    InvalidSegmentMetadataLength,
}

pub const SEGMENT_ADMINISTRATIVE_OCTET_LENGTH: usize = 1;

/// CCSDS 727.0-B-5 - 5.3 File Data PDU
pub const SEGMENT_METADATA_LENGTH_MAXIMUM: u8 = 63;

pub const RECORD_CONTINUATION_STATE_NEITHER_START_NOR_END: u8 = 0;
pub const RECORD_CONTINUATION_STATE_START_OF_RECORD: u8 = 1;
pub const RECORD_CONTINUATION_STATE_END_OF_RECORD: u8 = 2;
pub const RECORD_CONTINUATION_STATE_START_AND_END_OF_RECORD: u8 = 3;

/// CCSDS 727.0-B-5 - 5.3 File Data PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordContinuationState {
    NeitherStartNorEnd,
    StartOfRecord,
    EndOfRecord,
    StartAndEndOfRecord,
}

impl TryFrom<u8> for RecordContinuationState {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    fn try_from(record_continuation_state: u8) -> Result<Self, Self::Error> {
        match record_continuation_state {
            RECORD_CONTINUATION_STATE_NEITHER_START_NOR_END => Ok(RecordContinuationState::NeitherStartNorEnd),
            RECORD_CONTINUATION_STATE_START_OF_RECORD => Ok(RecordContinuationState::StartOfRecord),
            RECORD_CONTINUATION_STATE_END_OF_RECORD => Ok(RecordContinuationState::EndOfRecord),
            RECORD_CONTINUATION_STATE_START_AND_END_OF_RECORD => Ok(RecordContinuationState::StartAndEndOfRecord),
            _ => Err(record_continuation_state),
        }
    }
}

impl From<RecordContinuationState> for u8 {
    /// CCSDS 727.0-B-5 - 5.3 File Data PDU
    fn from(record_continuation_state: RecordContinuationState) -> u8 {
        match record_continuation_state {
            RecordContinuationState::NeitherStartNorEnd => RECORD_CONTINUATION_STATE_NEITHER_START_NOR_END,
            RecordContinuationState::StartOfRecord => RECORD_CONTINUATION_STATE_START_OF_RECORD,
            RecordContinuationState::EndOfRecord => RECORD_CONTINUATION_STATE_END_OF_RECORD,
            RecordContinuationState::StartAndEndOfRecord => RECORD_CONTINUATION_STATE_START_AND_END_OF_RECORD,
        }
    }
}
