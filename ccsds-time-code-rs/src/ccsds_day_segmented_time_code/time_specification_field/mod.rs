pub mod time_specification_field;
pub mod time_specification_field_mut;

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub const DAY_SEGMENT_16_BIT_LENGTH: usize = 2;

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub const DAY_SEGMENT_24_BIT_LENGTH: usize = 3;

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub const MILLISECOND_OF_DAY_SEGMENT_LENGTH: usize = 4;

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub const SUBMILLISECOND_SEGMENT_16_BIT_LENGTH: usize = 2;

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub const SUBMILLISECOND_SEGMENT_32_BIT_LENGTH: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeSpecificationFieldError {
    InvalidLength,
    InvalidLengthOfSubmillisecondSegment,
    InvalidDay,
    InvalidMillisecondOfDay,
    InvalidSubmillisecondOfMillisecond,
}

