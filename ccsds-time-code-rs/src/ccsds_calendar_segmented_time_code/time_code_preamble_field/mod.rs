pub mod time_code_preamble_field;
pub mod time_code_preamble_field_mut;

use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;
use crate::time_code_field::time_code_preamble_field::time_code_preamble_field_octet;

pub const TIME_CODE_PREAMBLE_FIELD_LENGTH: usize = 1;

/// CCSDS 301.0-B-4 - 3.4.2 P-Field
pub const RESOLUTION_MAXIMUM: u8 = 0b110;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeCodePreambleFieldError {
    InvalidLength,
    InvalidTimeCodePreambleFieldExtension,
    InvalidTimeCodeIdentification,
    InvalidResolution,
}

pub const CALENDAR_VARIATION_FLAG_MONTH_OF_YEAR_DAY_OF_MONTH: u8 = 0b0;
pub const CALENDAR_VARIATION_FLAG_DAY_OF_YEAR: u8 = 0b1;

/// CCSDS 301.0-B-4 - 3.4.2 P-Field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarVariationFlag {
    MonthOfYearDayOfMonth,
    DayOfYear,
}

impl TryFrom<u8> for CalendarVariationFlag {
    type Error = u8;

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    fn try_from(calendar_variation_flag: u8) -> Result<Self, Self::Error> {
        match calendar_variation_flag {
            CALENDAR_VARIATION_FLAG_MONTH_OF_YEAR_DAY_OF_MONTH => Ok(CalendarVariationFlag::MonthOfYearDayOfMonth),
            CALENDAR_VARIATION_FLAG_DAY_OF_YEAR => Ok(CalendarVariationFlag::DayOfYear),
            _ => Err(calendar_variation_flag),
        }
    }
}

impl From<CalendarVariationFlag> for u8 {
    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    fn from(calendar_variation_flag: CalendarVariationFlag) -> u8 {
        match calendar_variation_flag {
            CalendarVariationFlag::MonthOfYearDayOfMonth => CALENDAR_VARIATION_FLAG_MONTH_OF_YEAR_DAY_OF_MONTH,
            CalendarVariationFlag::DayOfYear => CALENDAR_VARIATION_FLAG_DAY_OF_YEAR,
        }
    }
}

/// CCSDS 301.0-B-4 - 3.4.2 P-Field
pub(crate) fn validate_time_code_preamble_field(buffer: &[u8]) -> Result<(), TimeCodePreambleFieldError> {
    if buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH {
        return Err(TimeCodePreambleFieldError::InvalidLength);
    }

    let octet = time_code_preamble_field_octet(buffer, 0);

    if octet.time_code_preamble_field_extension() != TimeCodePreambleFieldExtension::NotExtended {
        return Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension);
    }

    if octet.time_code_identification() != TimeCodeIdentification::CcsdsCalendarSegmentedTimeCode {
        return Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification);
    }

    if buffer[0] & 0b00000111 > RESOLUTION_MAXIMUM {
        return Err(TimeCodePreambleFieldError::InvalidResolution);
    }

    Ok(())
}
