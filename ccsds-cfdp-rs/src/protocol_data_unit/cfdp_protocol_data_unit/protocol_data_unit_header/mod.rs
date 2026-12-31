pub mod protocol_data_unit_header;
pub mod protocol_data_unit_header_mut;

use crate::protocol_data_unit::file_size_sensitive_data_item::FILE_SIZE_SENSITIVE_DATA_ITEM_LARGE_FILE_LENGTH;
use crate::protocol_data_unit::file_size_sensitive_data_item::FILE_SIZE_SENSITIVE_DATA_ITEM_SMALL_FILE_LENGTH;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolDataUnitHeaderError {
    InvalidLength,
    InvalidVersion,
    InvalidLengthOfEntityIdentifiers,
    InvalidLengthOfTransactionSequenceNumber,
    LengthMismatch,
}

pub const PROTOCOL_DATA_UNIT_HEADER_FIXED_LENGTH: usize = 4;
pub const PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH: usize = 7;
pub const PROTOCOL_DATA_UNIT_HEADER_MAXIMUM_LENGTH: usize = 28;

/// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
pub const VERSION: u8 = 0b001;
pub const VERSION_MAXIMUM: u8 = 0b111;

pub const LENGTH_OF_ENTITY_IDENTIFIERS_MINIMUM: u8 = 1;
pub const LENGTH_OF_ENTITY_IDENTIFIERS_MAXIMUM: u8 = 8;

pub const LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MINIMUM: u8 = 1;
pub const LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MAXIMUM: u8 = 8;

pub const PROTOCOL_DATA_UNIT_TYPE_FILE_DIRECTIVE: u8 = 0;
pub const PROTOCOL_DATA_UNIT_TYPE_FILE_DATA: u8 = 1;

/// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolDataUnitType {
    FileDirective,
    FileData,
}

impl TryFrom<u8> for ProtocolDataUnitType {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn try_from(protocol_data_unit_type: u8) -> Result<Self, Self::Error> {
        match protocol_data_unit_type {
            PROTOCOL_DATA_UNIT_TYPE_FILE_DIRECTIVE => Ok(ProtocolDataUnitType::FileDirective),
            PROTOCOL_DATA_UNIT_TYPE_FILE_DATA => Ok(ProtocolDataUnitType::FileData),
            _ => Err(protocol_data_unit_type),
        }
    }
}

impl From<ProtocolDataUnitType> for u8 {
    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn from(protocol_data_unit_type: ProtocolDataUnitType) -> u8 {
        match protocol_data_unit_type {
            ProtocolDataUnitType::FileDirective => PROTOCOL_DATA_UNIT_TYPE_FILE_DIRECTIVE,
            ProtocolDataUnitType::FileData => PROTOCOL_DATA_UNIT_TYPE_FILE_DATA,
        }
    }
}

pub const DIRECTION_TOWARD_FILE_RECEIVER: u8 = 0;
pub const DIRECTION_TOWARD_FILE_SENDER: u8 = 1;

/// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    TowardFileReceiver,
    TowardFileSender,
}

impl TryFrom<u8> for Direction {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn try_from(direction: u8) -> Result<Self, Self::Error> {
        match direction {
            DIRECTION_TOWARD_FILE_RECEIVER => Ok(Direction::TowardFileReceiver),
            DIRECTION_TOWARD_FILE_SENDER => Ok(Direction::TowardFileSender),
            _ => Err(direction),
        }
    }
}

impl From<Direction> for u8 {
    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn from(direction: Direction) -> u8 {
        match direction {
            Direction::TowardFileReceiver => DIRECTION_TOWARD_FILE_RECEIVER,
            Direction::TowardFileSender => DIRECTION_TOWARD_FILE_SENDER,
        }
    }
}

pub const TRANSMISSION_MODE_ACKNOWLEDGED: u8 = 0;
pub const TRANSMISSION_MODE_UNACKNOWLEDGED: u8 = 1;

/// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransmissionMode {
    Acknowledged,
    Unacknowledged,
}

impl TryFrom<u8> for TransmissionMode {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn try_from(transmission_mode: u8) -> Result<Self, Self::Error> {
        match transmission_mode {
            TRANSMISSION_MODE_ACKNOWLEDGED => Ok(TransmissionMode::Acknowledged),
            TRANSMISSION_MODE_UNACKNOWLEDGED => Ok(TransmissionMode::Unacknowledged),
            _ => Err(transmission_mode),
        }
    }
}

impl From<TransmissionMode> for u8 {
    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn from(transmission_mode: TransmissionMode) -> u8 {
        match transmission_mode {
            TransmissionMode::Acknowledged => TRANSMISSION_MODE_ACKNOWLEDGED,
            TransmissionMode::Unacknowledged => TRANSMISSION_MODE_UNACKNOWLEDGED,
        }
    }
}

pub const CYCLIC_REDUNDANCY_CHECK_FLAG_NOT_PRESENT: u8 = 0;
pub const CYCLIC_REDUNDANCY_CHECK_FLAG_PRESENT: u8 = 1;

/// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CyclicRedundancyCheckFlag {
    NotPresent,
    Present,
}

impl TryFrom<u8> for CyclicRedundancyCheckFlag {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn try_from(cyclic_redundancy_check_flag: u8) -> Result<Self, Self::Error> {
        match cyclic_redundancy_check_flag {
            CYCLIC_REDUNDANCY_CHECK_FLAG_NOT_PRESENT => Ok(CyclicRedundancyCheckFlag::NotPresent),
            CYCLIC_REDUNDANCY_CHECK_FLAG_PRESENT => Ok(CyclicRedundancyCheckFlag::Present),
            _ => Err(cyclic_redundancy_check_flag),
        }
    }
}

impl From<CyclicRedundancyCheckFlag> for u8 {
    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn from(cyclic_redundancy_check_flag: CyclicRedundancyCheckFlag) -> u8 {
        match cyclic_redundancy_check_flag {
            CyclicRedundancyCheckFlag::NotPresent => CYCLIC_REDUNDANCY_CHECK_FLAG_NOT_PRESENT,
            CyclicRedundancyCheckFlag::Present => CYCLIC_REDUNDANCY_CHECK_FLAG_PRESENT,
        }
    }
}

pub const LARGE_FILE_FLAG_SMALL_FILE: u8 = 0;
pub const LARGE_FILE_FLAG_LARGE_FILE: u8 = 1;

/// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LargeFileFlag {
    SmallFile,
    LargeFile,
}

impl TryFrom<u8> for LargeFileFlag {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn try_from(large_file_flag: u8) -> Result<Self, Self::Error> {
        match large_file_flag {
            LARGE_FILE_FLAG_SMALL_FILE => Ok(LargeFileFlag::SmallFile),
            LARGE_FILE_FLAG_LARGE_FILE => Ok(LargeFileFlag::LargeFile),
            _ => Err(large_file_flag),
        }
    }
}

impl From<LargeFileFlag> for u8 {
    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn from(large_file_flag: LargeFileFlag) -> u8 {
        match large_file_flag {
            LargeFileFlag::SmallFile => LARGE_FILE_FLAG_SMALL_FILE,
            LargeFileFlag::LargeFile => LARGE_FILE_FLAG_LARGE_FILE,
        }
    }
}

pub const SEGMENTATION_CONTROL_RECORD_BOUNDARIES_NOT_PRESERVED: u8 = 0;
pub const SEGMENTATION_CONTROL_RECORD_BOUNDARIES_PRESERVED: u8 = 1;

/// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentationControl {
    RecordBoundariesNotPreserved,
    RecordBoundariesPreserved,
}

impl TryFrom<u8> for SegmentationControl {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn try_from(segmentation_control: u8) -> Result<Self, Self::Error> {
        match segmentation_control {
            SEGMENTATION_CONTROL_RECORD_BOUNDARIES_NOT_PRESERVED => Ok(SegmentationControl::RecordBoundariesNotPreserved),
            SEGMENTATION_CONTROL_RECORD_BOUNDARIES_PRESERVED => Ok(SegmentationControl::RecordBoundariesPreserved),
            _ => Err(segmentation_control),
        }
    }
}

impl From<SegmentationControl> for u8 {
    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn from(segmentation_control: SegmentationControl) -> u8 {
        match segmentation_control {
            SegmentationControl::RecordBoundariesNotPreserved => SEGMENTATION_CONTROL_RECORD_BOUNDARIES_NOT_PRESERVED,
            SegmentationControl::RecordBoundariesPreserved => SEGMENTATION_CONTROL_RECORD_BOUNDARIES_PRESERVED,
        }
    }
}

pub const SEGMENT_METADATA_FLAG_NOT_PRESENT: u8 = 0;
pub const SEGMENT_METADATA_FLAG_PRESENT: u8 = 1;

/// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentMetadataFlag {
    NotPresent,
    Present,
}

impl TryFrom<u8> for SegmentMetadataFlag {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn try_from(segment_metadata_flag: u8) -> Result<Self, Self::Error> {
        match segment_metadata_flag {
            SEGMENT_METADATA_FLAG_NOT_PRESENT => Ok(SegmentMetadataFlag::NotPresent),
            SEGMENT_METADATA_FLAG_PRESENT => Ok(SegmentMetadataFlag::Present),
            _ => Err(segment_metadata_flag),
        }
    }
}

impl From<SegmentMetadataFlag> for u8 {
    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    fn from(segment_metadata_flag: SegmentMetadataFlag) -> u8 {
        match segment_metadata_flag {
            SegmentMetadataFlag::NotPresent => SEGMENT_METADATA_FLAG_NOT_PRESENT,
            SegmentMetadataFlag::Present => SEGMENT_METADATA_FLAG_PRESENT,
        }
    }
}

impl LargeFileFlag {
    /// CCSDS 727.0-B-5 - 5.1.10 File-Size Sensitive Data Items
    pub fn file_size_sensitive_data_item_length(self) -> usize {
        match self {
            LargeFileFlag::SmallFile => FILE_SIZE_SENSITIVE_DATA_ITEM_SMALL_FILE_LENGTH,
            LargeFileFlag::LargeFile => FILE_SIZE_SENSITIVE_DATA_ITEM_LARGE_FILE_LENGTH,
        }
    }
}
