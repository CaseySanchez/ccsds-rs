pub mod time_specification_field;
pub mod time_specification_field_mut;

/// CCSDS 301.0-B-4 - 3.6.2 P-Field
pub const TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM: usize = 1;

/// CCSDS 301.0-B-4 - 3.6.2 P-Field
pub const TIME_SPECIFICATION_FIELD_LENGTH_MAXIMUM: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeSpecificationFieldError {
    InvalidLength,
}
