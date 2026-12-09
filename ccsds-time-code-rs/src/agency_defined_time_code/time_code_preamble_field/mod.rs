pub mod time_code_preamble_field;
pub mod time_code_preamble_field_mut;

use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;
use crate::time_code_field::time_code_preamble_field::time_code_preamble_field_octet;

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

/// CCSDS 301.0-B-4 - 3.6.2 P-Field
pub(crate) fn validate_time_code_preamble_field(buffer: &[u8]) -> Result<(), TimeCodePreambleFieldError> {
    if buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH {
        return Err(TimeCodePreambleFieldError::InvalidLength);
    }

    let octet = time_code_preamble_field_octet(buffer, 0);

    if octet.time_code_preamble_field_extension() != TimeCodePreambleFieldExtension::NotExtended {
        return Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension);
    }

    if octet.time_code_identification() != TimeCodeIdentification::AgencyDefinedTimeCode {
        return Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification);
    }

    Ok(())
}
