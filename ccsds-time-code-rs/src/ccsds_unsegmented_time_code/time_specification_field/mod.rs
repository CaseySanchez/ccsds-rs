pub mod time_specification_field;
pub mod time_specification_field_mut;

/// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
pub const BASIC_TIME_UNIT_LENGTH_MINIMUM: usize = 1;

/// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
pub const BASIC_TIME_UNIT_LENGTH_MAXIMUM: usize = 7;

/// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
pub const FRACTIONAL_TIME_UNIT_LENGTH_MINIMUM: usize = 0;

/// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
pub const FRACTIONAL_TIME_UNIT_LENGTH_MAXIMUM: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeSpecificationFieldError {
    InvalidLength,
    InvalidBasicTimeUnitLength,
    InvalidFractionalTimeUnitLength,
    InvalidBasicTimeUnit,
    InvalidFractionalTimeUnit,
}

