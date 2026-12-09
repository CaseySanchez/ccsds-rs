pub mod time_specification_field;
pub mod time_specification_field_mut;

use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::RESOLUTION_MAXIMUM;

/// CCSDS 301.0-B-4 - 3.4.1 T-Field
pub const YEAR_SEGMENT_LENGTH: usize = 2;

/// CCSDS 301.0-B-4 - 3.4.1.1 Month of Year/Day of Month Calendar Variation
pub const MONTH_OF_YEAR_SEGMENT_LENGTH: usize = 1;

/// CCSDS 301.0-B-4 - 3.4.1.1 Month of Year/Day of Month Calendar Variation
pub const DAY_OF_MONTH_SEGMENT_LENGTH: usize = 1;

/// CCSDS 301.0-B-4 - 3.4.1.2 Day of Year Calendar Variation
pub const DAY_OF_YEAR_SEGMENT_LENGTH: usize = 2;

/// CCSDS 301.0-B-4 - 3.4.1 T-Field
pub const CALENDAR_SEGMENT_LENGTH: usize = 2;

/// CCSDS 301.0-B-4 - 3.4.1 T-Field
pub const HOUR_OF_DAY_SEGMENT_LENGTH: usize = 1;

/// CCSDS 301.0-B-4 - 3.4.1 T-Field
pub const MINUTE_OF_HOUR_SEGMENT_LENGTH: usize = 1;

/// CCSDS 301.0-B-4 - 3.4.1 T-Field
pub const SECOND_OF_MINUTE_SEGMENT_LENGTH: usize = 1;

/// CCSDS 301.0-B-4 - 3.4.1 T-Field
pub const SUBSECOND_SEGMENT_LENGTH: usize = 1;

/// CCSDS 301.0-B-4 - 3.4.1 T-Field
pub const SUBSECOND_SEGMENT_MAXIMUM: u8 = 99;

/// CCSDS 301.0-B-4 - 3.4.1 T-Field
pub const TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM: usize = YEAR_SEGMENT_LENGTH + CALENDAR_SEGMENT_LENGTH + HOUR_OF_DAY_SEGMENT_LENGTH + MINUTE_OF_HOUR_SEGMENT_LENGTH + SECOND_OF_MINUTE_SEGMENT_LENGTH;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeSpecificationFieldError {
    InvalidLength,
    InvalidResolution,
    InvalidCalendarVariationFlag,
    InvalidBinaryCodedDecimal,
    InvalidYear,
    InvalidMonthOfYear,
    InvalidDayOfMonth,
    InvalidDayOfYear,
    InvalidHourOfDay,
    InvalidMinuteOfHour,
    InvalidSecondOfMinute,
    InvalidSubsecond,
}

/// CCSDS 301.0-B-4 - 3.4.1 T-Field
pub fn time_specification_field_length(resolution: u8) -> Result<usize, TimeSpecificationFieldError> {
    if resolution > RESOLUTION_MAXIMUM {
        return Err(TimeSpecificationFieldError::InvalidResolution);
    }

    Ok(TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM + resolution as usize * SUBSECOND_SEGMENT_LENGTH)
}

/// CCSDS 301.0-B-4 - 3.4.1 T-Field
pub(crate) fn decode_binary_coded_decimal(buffer: &[u8]) -> Result<u16, TimeSpecificationFieldError> {
    let mut value = 0u16;

    for octet in buffer {
        let high_digit = (octet & 0b11110000) >> 4;
        let low_digit = octet & 0b00001111;

        if high_digit > 9 || low_digit > 9 {
            return Err(TimeSpecificationFieldError::InvalidBinaryCodedDecimal);
        }

        value = value * 100 + (high_digit as u16) * 10 + low_digit as u16;
    }

    Ok(value)
}

/// CCSDS 301.0-B-4 - 3.4.1 T-Field
pub(crate) fn encode_binary_coded_decimal(buffer: &mut [u8], value: u16) {
    let mut remaining_value = value;

    for octet in buffer.iter_mut().rev() {
        let low_digit = (remaining_value % 10) as u8;
        let high_digit = ((remaining_value / 10) % 10) as u8;

        *octet = (high_digit << 4) | low_digit;
        remaining_value /= 100;
    }
}
