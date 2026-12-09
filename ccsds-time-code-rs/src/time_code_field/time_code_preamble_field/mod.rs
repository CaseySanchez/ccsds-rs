pub mod time_code_preamble_field;
pub mod time_code_preamble_field_mut;

use crate::time_code_field::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;

pub const TIME_CODE_PREAMBLE_FIELD_OCTET_LENGTH: usize = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeCodePreambleFieldError {
    InvalidLength,
    InvalidDetailBits,
}

pub const TIME_CODE_PREAMBLE_FIELD_EXTENSION_NOT_EXTENDED: u8 = 0b0;
pub const TIME_CODE_PREAMBLE_FIELD_EXTENSION_EXTENDED: u8 = 0b1;

/// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeCodePreambleFieldExtension {
    NotExtended,
    Extended,
}

impl TryFrom<u8> for TimeCodePreambleFieldExtension {
    type Error = u8;

    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    fn try_from(time_code_preamble_field_extension: u8) -> Result<Self, Self::Error> {
        match time_code_preamble_field_extension {
            TIME_CODE_PREAMBLE_FIELD_EXTENSION_NOT_EXTENDED => Ok(TimeCodePreambleFieldExtension::NotExtended),
            TIME_CODE_PREAMBLE_FIELD_EXTENSION_EXTENDED => Ok(TimeCodePreambleFieldExtension::Extended),
            _ => Err(time_code_preamble_field_extension),
        }
    }
}

impl From<TimeCodePreambleFieldExtension> for u8 {
    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    fn from(time_code_preamble_field_extension: TimeCodePreambleFieldExtension) -> u8 {
        match time_code_preamble_field_extension {
            TimeCodePreambleFieldExtension::NotExtended => TIME_CODE_PREAMBLE_FIELD_EXTENSION_NOT_EXTENDED,
            TimeCodePreambleFieldExtension::Extended => TIME_CODE_PREAMBLE_FIELD_EXTENSION_EXTENDED,
        }
    }
}

pub const TIME_CODE_IDENTIFICATION_CCSDS_UNSEGMENTED_TIME_CODE_1958_JANUARY_1_EPOCH: u8 = 0b001;
pub const TIME_CODE_IDENTIFICATION_CCSDS_UNSEGMENTED_TIME_CODE_AGENCY_DEFINED_EPOCH: u8 = 0b010;
pub const TIME_CODE_IDENTIFICATION_CCSDS_DAY_SEGMENTED_TIME_CODE: u8 = 0b100;
pub const TIME_CODE_IDENTIFICATION_CCSDS_CALENDAR_SEGMENTED_TIME_CODE: u8 = 0b101;
pub const TIME_CODE_IDENTIFICATION_AGENCY_DEFINED_TIME_CODE: u8 = 0b110;
pub const TIME_CODE_IDENTIFICATION_MAXIMUM: u8 = 0b111;

/// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeCodeIdentification {
    CcsdsUnsegmentedTimeCode1958January1Epoch,
    CcsdsUnsegmentedTimeCodeAgencyDefinedEpoch,
    CcsdsDaySegmentedTimeCode,
    CcsdsCalendarSegmentedTimeCode,
    AgencyDefinedTimeCode,
    Reserved(u8),
}

impl From<u8> for TimeCodeIdentification {
    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    fn from(time_code_identification: u8) -> Self {
        match time_code_identification {
            TIME_CODE_IDENTIFICATION_CCSDS_UNSEGMENTED_TIME_CODE_1958_JANUARY_1_EPOCH => TimeCodeIdentification::CcsdsUnsegmentedTimeCode1958January1Epoch,
            TIME_CODE_IDENTIFICATION_CCSDS_UNSEGMENTED_TIME_CODE_AGENCY_DEFINED_EPOCH => TimeCodeIdentification::CcsdsUnsegmentedTimeCodeAgencyDefinedEpoch,
            TIME_CODE_IDENTIFICATION_CCSDS_DAY_SEGMENTED_TIME_CODE => TimeCodeIdentification::CcsdsDaySegmentedTimeCode,
            TIME_CODE_IDENTIFICATION_CCSDS_CALENDAR_SEGMENTED_TIME_CODE => TimeCodeIdentification::CcsdsCalendarSegmentedTimeCode,
            TIME_CODE_IDENTIFICATION_AGENCY_DEFINED_TIME_CODE => TimeCodeIdentification::AgencyDefinedTimeCode,
            _ => TimeCodeIdentification::Reserved(time_code_identification),
        }
    }
}

impl From<TimeCodeIdentification> for u8 {
    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    fn from(time_code_identification: TimeCodeIdentification) -> u8 {
        match time_code_identification {
            TimeCodeIdentification::CcsdsUnsegmentedTimeCode1958January1Epoch => TIME_CODE_IDENTIFICATION_CCSDS_UNSEGMENTED_TIME_CODE_1958_JANUARY_1_EPOCH,
            TimeCodeIdentification::CcsdsUnsegmentedTimeCodeAgencyDefinedEpoch => TIME_CODE_IDENTIFICATION_CCSDS_UNSEGMENTED_TIME_CODE_AGENCY_DEFINED_EPOCH,
            TimeCodeIdentification::CcsdsDaySegmentedTimeCode => TIME_CODE_IDENTIFICATION_CCSDS_DAY_SEGMENTED_TIME_CODE,
            TimeCodeIdentification::CcsdsCalendarSegmentedTimeCode => TIME_CODE_IDENTIFICATION_CCSDS_CALENDAR_SEGMENTED_TIME_CODE,
            TimeCodeIdentification::AgencyDefinedTimeCode => TIME_CODE_IDENTIFICATION_AGENCY_DEFINED_TIME_CODE,
            TimeCodeIdentification::Reserved(time_code_identification) => time_code_identification,
        }
    }
}

pub const DETAIL_BITS_MAXIMUM: u8 = 0b1111;

/// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
pub(crate) fn time_code_preamble_field_octet(buffer: &[u8], octet_index: usize) -> TimeCodePreambleField<'_> {
    let octet_start = octet_index * TIME_CODE_PREAMBLE_FIELD_OCTET_LENGTH;
    let octet_end = octet_start + TIME_CODE_PREAMBLE_FIELD_OCTET_LENGTH;

    TimeCodePreambleField { buffer: &buffer[octet_start..octet_end] }
}
