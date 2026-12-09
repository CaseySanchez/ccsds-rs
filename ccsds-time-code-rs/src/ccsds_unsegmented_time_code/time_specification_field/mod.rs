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

/// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
pub(crate) fn validate_time_specification_field(buffer: &[u8], basic_time_unit_length: usize, fractional_time_unit_length: usize) -> Result<(), TimeSpecificationFieldError> {
    if !(BASIC_TIME_UNIT_LENGTH_MINIMUM..=BASIC_TIME_UNIT_LENGTH_MAXIMUM).contains(&basic_time_unit_length) {
        return Err(TimeSpecificationFieldError::InvalidBasicTimeUnitLength);
    }

    if !(FRACTIONAL_TIME_UNIT_LENGTH_MINIMUM..=FRACTIONAL_TIME_UNIT_LENGTH_MAXIMUM).contains(&fractional_time_unit_length) {
        return Err(TimeSpecificationFieldError::InvalidFractionalTimeUnitLength);
    }

    if buffer.len() != basic_time_unit_length + fractional_time_unit_length {
        return Err(TimeSpecificationFieldError::InvalidLength);
    }

    Ok(())
}
