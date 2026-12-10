pub mod time_specification_field;
pub mod time_specification_field_mut;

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

