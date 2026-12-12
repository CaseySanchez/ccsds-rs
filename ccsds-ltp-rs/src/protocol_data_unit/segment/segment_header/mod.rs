use crate::protocol_data_unit::segment::extension::ExtensionError;
use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

pub mod segment_header;
pub mod session_identifier;

/// RFC 5326 - 3.1 Segment Header
pub const CONTROL_BYTE_LENGTH: usize = 1;

/// RFC 5326 - 3.1 Segment Header
pub const VERSION_NUMBER: u8 = 0b0000;

/// RFC 5326 - 3.1 Segment Header
pub const VERSION_NUMBER_MAXIMUM: u8 = 0b1111;

/// RFC 5326 - 3.1.4 Extensions Field
pub const EXTENSION_COUNT_LENGTH: usize = 1;

/// RFC 5326 - 3.1.4 Extensions Field
pub const EXTENSION_COUNT_MAXIMUM: u8 = 15;

/// RFC 5326 - 3.1.2 Segment Type Codes
pub const SEGMENT_TYPE_CODE_RED_DATA: u8 = 0;

/// RFC 5326 - 3.1.2 Segment Type Codes
pub const SEGMENT_TYPE_CODE_RED_DATA_CHECKPOINT: u8 = 1;

/// RFC 5326 - 3.1.2 Segment Type Codes
pub const SEGMENT_TYPE_CODE_RED_DATA_CHECKPOINT_END_OF_RED_PART: u8 = 2;

/// RFC 5326 - 3.1.2 Segment Type Codes
pub const SEGMENT_TYPE_CODE_RED_DATA_CHECKPOINT_END_OF_RED_PART_END_OF_BLOCK: u8 = 3;

/// RFC 5326 - 3.1.2 Segment Type Codes
pub const SEGMENT_TYPE_CODE_GREEN_DATA: u8 = 4;

/// RFC 5326 - 3.1.2 Segment Type Codes
pub const SEGMENT_TYPE_CODE_GREEN_DATA_END_OF_BLOCK: u8 = 7;

/// RFC 5326 - 3.1.2 Segment Type Codes
pub const SEGMENT_TYPE_CODE_REPORT_SEGMENT: u8 = 8;

/// RFC 5326 - 3.1.2 Segment Type Codes
pub const SEGMENT_TYPE_CODE_REPORT_ACKNOWLEDGMENT_SEGMENT: u8 = 9;

/// RFC 5326 - 3.1.2 Segment Type Codes
pub const SEGMENT_TYPE_CODE_CANCEL_SEGMENT_FROM_BLOCK_SENDER: u8 = 12;

/// RFC 5326 - 3.1.2 Segment Type Codes
pub const SEGMENT_TYPE_CODE_CANCEL_ACKNOWLEDGMENT_SEGMENT_TO_BLOCK_SENDER: u8 = 13;

/// RFC 5326 - 3.1.2 Segment Type Codes
pub const SEGMENT_TYPE_CODE_CANCEL_SEGMENT_FROM_BLOCK_RECEIVER: u8 = 14;

/// RFC 5326 - 3.1.2 Segment Type Codes
pub const SEGMENT_TYPE_CODE_CANCEL_ACKNOWLEDGMENT_SEGMENT_TO_BLOCK_RECEIVER: u8 = 15;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentHeaderError {
    InvalidLength,
    InvalidVersionNumber,
    UndefinedSegmentTypeCode(u8),
    InvalidExtensionCount,
    SelfDelimitingNumericValueError(SelfDelimitingNumericValueError),
    ExtensionError(ExtensionError),
}

/// RFC 5326 - 3.1.2 Segment Type Codes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentTypeCode {
    RedData,
    RedDataCheckpoint,
    RedDataCheckpointEndOfRedPart,
    RedDataCheckpointEndOfRedPartEndOfBlock,
    GreenData,
    GreenDataEndOfBlock,
    ReportSegment,
    ReportAcknowledgmentSegment,
    CancelSegmentFromBlockSender,
    CancelAcknowledgmentSegmentToBlockSender,
    CancelSegmentFromBlockReceiver,
    CancelAcknowledgmentSegmentToBlockReceiver,
}

impl SegmentTypeCode {
    /// RFC 5326 - 3.1.3 Segment Class Masks
    pub fn is_data_segment(&self) -> bool {
        matches!(
            self,
            SegmentTypeCode::RedData
                | SegmentTypeCode::RedDataCheckpoint
                | SegmentTypeCode::RedDataCheckpointEndOfRedPart
                | SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock
                | SegmentTypeCode::GreenData
                | SegmentTypeCode::GreenDataEndOfBlock
        )
    }

    /// RFC 5326 - 3.1.3 Segment Class Masks
    pub fn is_red_data(&self) -> bool {
        matches!(
            self,
            SegmentTypeCode::RedData | SegmentTypeCode::RedDataCheckpoint | SegmentTypeCode::RedDataCheckpointEndOfRedPart | SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock
        )
    }

    /// RFC 5326 - 3.1.3 Segment Class Masks
    pub fn is_green_data(&self) -> bool {
        matches!(self, SegmentTypeCode::GreenData | SegmentTypeCode::GreenDataEndOfBlock)
    }

    /// RFC 5326 - 3.1.3 Segment Class Masks
    pub fn is_checkpoint(&self) -> bool {
        matches!(
            self,
            SegmentTypeCode::RedDataCheckpoint | SegmentTypeCode::RedDataCheckpointEndOfRedPart | SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock
        )
    }

    /// RFC 5326 - 3.1.3 Segment Class Masks
    pub fn is_end_of_red_part(&self) -> bool {
        matches!(self, SegmentTypeCode::RedDataCheckpointEndOfRedPart | SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock)
    }

    /// RFC 5326 - 3.1.3 Segment Class Masks
    pub fn is_end_of_block(&self) -> bool {
        matches!(self, SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock | SegmentTypeCode::GreenDataEndOfBlock)
    }

    /// RFC 5326 - 3.1.3 Segment Class Masks
    pub fn is_cancel_segment(&self) -> bool {
        matches!(self, SegmentTypeCode::CancelSegmentFromBlockSender | SegmentTypeCode::CancelSegmentFromBlockReceiver)
    }

    /// RFC 5326 - 3.1.3 Segment Class Masks
    pub fn is_cancel_acknowledgment_segment(&self) -> bool {
        matches!(self, SegmentTypeCode::CancelAcknowledgmentSegmentToBlockSender | SegmentTypeCode::CancelAcknowledgmentSegmentToBlockReceiver)
    }
}

impl TryFrom<u8> for SegmentTypeCode {
    type Error = SegmentHeaderError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            SEGMENT_TYPE_CODE_RED_DATA => Ok(SegmentTypeCode::RedData),
            SEGMENT_TYPE_CODE_RED_DATA_CHECKPOINT => Ok(SegmentTypeCode::RedDataCheckpoint),
            SEGMENT_TYPE_CODE_RED_DATA_CHECKPOINT_END_OF_RED_PART => Ok(SegmentTypeCode::RedDataCheckpointEndOfRedPart),
            SEGMENT_TYPE_CODE_RED_DATA_CHECKPOINT_END_OF_RED_PART_END_OF_BLOCK => Ok(SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock),
            SEGMENT_TYPE_CODE_GREEN_DATA => Ok(SegmentTypeCode::GreenData),
            SEGMENT_TYPE_CODE_GREEN_DATA_END_OF_BLOCK => Ok(SegmentTypeCode::GreenDataEndOfBlock),
            SEGMENT_TYPE_CODE_REPORT_SEGMENT => Ok(SegmentTypeCode::ReportSegment),
            SEGMENT_TYPE_CODE_REPORT_ACKNOWLEDGMENT_SEGMENT => Ok(SegmentTypeCode::ReportAcknowledgmentSegment),
            SEGMENT_TYPE_CODE_CANCEL_SEGMENT_FROM_BLOCK_SENDER => Ok(SegmentTypeCode::CancelSegmentFromBlockSender),
            SEGMENT_TYPE_CODE_CANCEL_ACKNOWLEDGMENT_SEGMENT_TO_BLOCK_SENDER => Ok(SegmentTypeCode::CancelAcknowledgmentSegmentToBlockSender),
            SEGMENT_TYPE_CODE_CANCEL_SEGMENT_FROM_BLOCK_RECEIVER => Ok(SegmentTypeCode::CancelSegmentFromBlockReceiver),
            SEGMENT_TYPE_CODE_CANCEL_ACKNOWLEDGMENT_SEGMENT_TO_BLOCK_RECEIVER => Ok(SegmentTypeCode::CancelAcknowledgmentSegmentToBlockReceiver),
            _ => Err(SegmentHeaderError::UndefinedSegmentTypeCode(value)),
        }
    }
}

impl From<SegmentTypeCode> for u8 {
    fn from(value: SegmentTypeCode) -> Self {
        match value {
            SegmentTypeCode::RedData => SEGMENT_TYPE_CODE_RED_DATA,
            SegmentTypeCode::RedDataCheckpoint => SEGMENT_TYPE_CODE_RED_DATA_CHECKPOINT,
            SegmentTypeCode::RedDataCheckpointEndOfRedPart => SEGMENT_TYPE_CODE_RED_DATA_CHECKPOINT_END_OF_RED_PART,
            SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock => SEGMENT_TYPE_CODE_RED_DATA_CHECKPOINT_END_OF_RED_PART_END_OF_BLOCK,
            SegmentTypeCode::GreenData => SEGMENT_TYPE_CODE_GREEN_DATA,
            SegmentTypeCode::GreenDataEndOfBlock => SEGMENT_TYPE_CODE_GREEN_DATA_END_OF_BLOCK,
            SegmentTypeCode::ReportSegment => SEGMENT_TYPE_CODE_REPORT_SEGMENT,
            SegmentTypeCode::ReportAcknowledgmentSegment => SEGMENT_TYPE_CODE_REPORT_ACKNOWLEDGMENT_SEGMENT,
            SegmentTypeCode::CancelSegmentFromBlockSender => SEGMENT_TYPE_CODE_CANCEL_SEGMENT_FROM_BLOCK_SENDER,
            SegmentTypeCode::CancelAcknowledgmentSegmentToBlockSender => SEGMENT_TYPE_CODE_CANCEL_ACKNOWLEDGMENT_SEGMENT_TO_BLOCK_SENDER,
            SegmentTypeCode::CancelSegmentFromBlockReceiver => SEGMENT_TYPE_CODE_CANCEL_SEGMENT_FROM_BLOCK_RECEIVER,
            SegmentTypeCode::CancelAcknowledgmentSegmentToBlockReceiver => SEGMENT_TYPE_CODE_CANCEL_ACKNOWLEDGMENT_SEGMENT_TO_BLOCK_RECEIVER,
        }
    }
}
