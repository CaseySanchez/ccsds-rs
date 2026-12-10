pub mod time_code_preamble_field;
pub mod time_code_preamble_field_mut;

pub const TIME_CODE_PREAMBLE_FIELD_LENGTH: usize = 1;

/// CCSDS 301.0-B-4 - 3.6.2 P-Field
pub const TIME_SPECIFICATION_FIELD_LENGTH_MINUS_ONE_MAXIMUM: u8 = 0b1111;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeCodePreambleFieldError {
    InvalidLength,
    InvalidTimeCodePreambleFieldExtension,
    InvalidTimeCodeIdentification,
    InvalidTimeSpecificationFieldLengthMinusOne,
}

