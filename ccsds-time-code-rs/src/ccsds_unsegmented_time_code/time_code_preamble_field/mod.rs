pub mod time_code_preamble_field;
pub mod time_code_preamble_field_mut;

use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;
use crate::time_code_field::time_code_preamble_field::time_code_preamble_field_octet;

pub const TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM: usize = 1;
pub const TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM: usize = 2;

pub const NUMBER_OF_OCTETS_OF_THE_BASIC_TIME_UNIT_MINUS_ONE_MAXIMUM: u8 = 0b11;
pub const NUMBER_OF_OCTETS_OF_THE_FRACTIONAL_TIME_UNIT_MAXIMUM: u8 = 0b11;
pub const NUMBER_OF_ADDITIONAL_OCTETS_OF_THE_BASIC_TIME_MAXIMUM: u8 = 0b11;
pub const NUMBER_OF_ADDITIONAL_OCTETS_OF_THE_FRACTIONAL_TIME_MAXIMUM: u8 = 0b111;
pub const RESERVED_FOR_MISSION_DEFINITION_MAXIMUM: u8 = 0b11;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeCodePreambleFieldError {
    InvalidLength,
    InvalidTimeCodePreambleFieldExtension,
    InvalidTimeCodeIdentification,
    InvalidNumberOfOctetsOfTheBasicTimeUnitMinusOne,
    InvalidNumberOfOctetsOfTheFractionalTimeUnit,
    InvalidNumberOfAdditionalOctetsOfTheBasicTime,
    InvalidNumberOfAdditionalOctetsOfTheFractionalTime,
    InvalidReservedForMissionDefinition,
}

/// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
pub fn validate_time_code_identification(time_code_identification: TimeCodeIdentification) -> Result<(), TimeCodePreambleFieldError> {
    match time_code_identification {
        TimeCodeIdentification::CcsdsUnsegmentedTimeCode1958January1Epoch => Ok(()),
        TimeCodeIdentification::CcsdsUnsegmentedTimeCodeAgencyDefinedEpoch => Ok(()),
        _ => Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification),
    }
}

/// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
pub fn time_code_preamble_field_length(time_code_preamble_field_extension: TimeCodePreambleFieldExtension) -> usize {
    match time_code_preamble_field_extension {
        TimeCodePreambleFieldExtension::NotExtended => TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM,
        TimeCodePreambleFieldExtension::Extended => TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM,
    }
}

/// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
pub(crate) fn validate_time_code_preamble_field(buffer: &[u8]) -> Result<(), TimeCodePreambleFieldError> {
    if !(TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM..=TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM).contains(&buffer.len()) {
        return Err(TimeCodePreambleFieldError::InvalidLength);
    }

    let first_octet = time_code_preamble_field_octet(buffer, 0);

    if let Err(time_code_preamble_field_error) = validate_time_code_identification(first_octet.time_code_identification()) {
        return Err(time_code_preamble_field_error);
    }

    if time_code_preamble_field_length(first_octet.time_code_preamble_field_extension()) != buffer.len() {
        return Err(TimeCodePreambleFieldError::InvalidLength);
    }

    if buffer.len() == TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM {
        let second_octet = time_code_preamble_field_octet(buffer, 1);

        if second_octet.time_code_preamble_field_extension() != TimeCodePreambleFieldExtension::NotExtended {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension);
        }
    }

    Ok(())
}
