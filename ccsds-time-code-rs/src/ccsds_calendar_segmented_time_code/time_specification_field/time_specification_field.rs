use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::RESOLUTION_MAXIMUM;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::CALENDAR_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::DAY_OF_MONTH_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::DAY_OF_YEAR_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::HOUR_OF_DAY_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::MINUTE_OF_HOUR_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::MONTH_OF_YEAR_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::SECOND_OF_MINUTE_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::SUBSECOND_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::YEAR_SEGMENT_LENGTH;
use crate::range_of_segment_counters::validate_day_of_month;
use crate::range_of_segment_counters::validate_day_of_year;
use crate::range_of_segment_counters::validate_hour_of_day;
use crate::range_of_segment_counters::validate_minute_of_hour;
use crate::range_of_segment_counters::validate_month_of_year;
use crate::range_of_segment_counters::validate_second_of_minute;
use crate::range_of_segment_counters::validate_year;

pub use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::CalendarVariationFlag;
pub use crate::ccsds_calendar_segmented_time_code::time_specification_field::TimeSpecificationFieldError;

/// CCSDS 301.0-B-4 - 3.4.1 T-Field
pub struct TimeSpecificationField<'a> {
    buffer: &'a [u8],
    calendar_variation_flag: CalendarVariationFlag,
}

impl<'a> TimeSpecificationField<'a> {
    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn new(buffer: &'a [u8], calendar_variation_flag: CalendarVariationFlag, resolution: u8) -> Result<Self, TimeSpecificationFieldError> {
        if resolution > RESOLUTION_MAXIMUM {
            return Err(TimeSpecificationFieldError::InvalidResolution);
        }

        if buffer.len() != TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM + resolution as usize * SUBSECOND_SEGMENT_LENGTH {
            return Err(TimeSpecificationFieldError::InvalidLength);
        }

        Ok(Self {
            buffer,
            calendar_variation_flag,
        })
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
    pub fn validate(&self) -> Result<(), TimeSpecificationFieldError> {
        let year = match self.year() {
            Ok(year) => year,
            Err(time_specification_field_error) => return Err(time_specification_field_error),
        };

        if !validate_year(year) {
            return Err(TimeSpecificationFieldError::InvalidYear);
        }

        match self.calendar_variation_flag {
            CalendarVariationFlag::MonthOfYearDayOfMonth => {
                let month_of_year = match self.month_of_year() {
                    Ok(Some(month_of_year)) => month_of_year,
                    Ok(None) => return Err(TimeSpecificationFieldError::InvalidCalendarVariationFlag),
                    Err(time_specification_field_error) => return Err(time_specification_field_error),
                };

                if !validate_month_of_year(month_of_year) {
                    return Err(TimeSpecificationFieldError::InvalidMonthOfYear);
                }

                let day_of_month = match self.day_of_month() {
                    Ok(Some(day_of_month)) => day_of_month,
                    Ok(None) => return Err(TimeSpecificationFieldError::InvalidCalendarVariationFlag),
                    Err(time_specification_field_error) => return Err(time_specification_field_error),
                };

                if !validate_day_of_month(Some(year), Some(month_of_year), day_of_month) {
                    return Err(TimeSpecificationFieldError::InvalidDayOfMonth);
                }
            },
            CalendarVariationFlag::DayOfYear => {
                let day_of_year = match self.day_of_year() {
                    Ok(Some(day_of_year)) => day_of_year,
                    Ok(None) => return Err(TimeSpecificationFieldError::InvalidCalendarVariationFlag),
                    Err(time_specification_field_error) => return Err(time_specification_field_error),
                };

                if !validate_day_of_year(Some(year), day_of_year) {
                    return Err(TimeSpecificationFieldError::InvalidDayOfYear);
                }
            },
        }

        let hour_of_day = match self.hour_of_day() {
            Ok(hour_of_day) => hour_of_day,
            Err(time_specification_field_error) => return Err(time_specification_field_error),
        };

        if !validate_hour_of_day(hour_of_day) {
            return Err(TimeSpecificationFieldError::InvalidHourOfDay);
        }

        let minute_of_hour = match self.minute_of_hour() {
            Ok(minute_of_hour) => minute_of_hour,
            Err(time_specification_field_error) => return Err(time_specification_field_error),
        };

        if !validate_minute_of_hour(minute_of_hour) {
            return Err(TimeSpecificationFieldError::InvalidMinuteOfHour);
        }

        let second_of_minute = match self.second_of_minute() {
            Ok(second_of_minute) => second_of_minute,
            Err(time_specification_field_error) => return Err(time_specification_field_error),
        };

        if !validate_second_of_minute(second_of_minute) {
            return Err(TimeSpecificationFieldError::InvalidSecondOfMinute);
        }

        for index in 0..self.resolution() {
            if let Err(time_specification_field_error) = self.subsecond(index) {
                return Err(time_specification_field_error);
            }
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn resolution(&self) -> u8 {
        ((self.buffer.len() - TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM) / SUBSECOND_SEGMENT_LENGTH) as u8
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn year(&self) -> Result<u16, TimeSpecificationFieldError> {
        let year_start = 0usize;
        let year_end = year_start + YEAR_SEGMENT_LENGTH;

        self.decode_binary_coded_decimal(year_start, year_end)
    }

    /// CCSDS 301.0-B-4 - 3.4.1.1 Month of Year/Day of Month Calendar Variation
    pub fn month_of_year(&self) -> Result<Option<u8>, TimeSpecificationFieldError> {
        if self.calendar_variation_flag != CalendarVariationFlag::MonthOfYearDayOfMonth {
            return Ok(None);
        }

        let month_of_year_start = YEAR_SEGMENT_LENGTH;
        let month_of_year_end = month_of_year_start + MONTH_OF_YEAR_SEGMENT_LENGTH;

        match self.decode_binary_coded_decimal(month_of_year_start, month_of_year_end) {
            Ok(month_of_year) => Ok(Some(month_of_year as u8)),
            Err(time_specification_field_error) => Err(time_specification_field_error),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.1.1 Month of Year/Day of Month Calendar Variation
    pub fn day_of_month(&self) -> Result<Option<u8>, TimeSpecificationFieldError> {
        if self.calendar_variation_flag != CalendarVariationFlag::MonthOfYearDayOfMonth {
            return Ok(None);
        }

        let day_of_month_start = YEAR_SEGMENT_LENGTH + MONTH_OF_YEAR_SEGMENT_LENGTH;
        let day_of_month_end = day_of_month_start + DAY_OF_MONTH_SEGMENT_LENGTH;

        match self.decode_binary_coded_decimal(day_of_month_start, day_of_month_end) {
            Ok(day_of_month) => Ok(Some(day_of_month as u8)),
            Err(time_specification_field_error) => Err(time_specification_field_error),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.1.2 Day of Year Calendar Variation
    pub fn day_of_year(&self) -> Result<Option<u16>, TimeSpecificationFieldError> {
        if self.calendar_variation_flag != CalendarVariationFlag::DayOfYear {
            return Ok(None);
        }

        let day_of_year_start = YEAR_SEGMENT_LENGTH;
        let day_of_year_end = day_of_year_start + DAY_OF_YEAR_SEGMENT_LENGTH;

        let mut most_significant_digit = 0u8;

        most_significant_digit |= (self.buffer[day_of_year_start] & 0b11110000) >> 4;

        if most_significant_digit != 0 {
            return Err(TimeSpecificationFieldError::InvalidDayOfYear);
        }

        match self.decode_binary_coded_decimal(day_of_year_start, day_of_year_end) {
            Ok(day_of_year) => Ok(Some(day_of_year)),
            Err(time_specification_field_error) => Err(time_specification_field_error),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn hour_of_day(&self) -> Result<u8, TimeSpecificationFieldError> {
        let hour_of_day_start = YEAR_SEGMENT_LENGTH + CALENDAR_SEGMENT_LENGTH;
        let hour_of_day_end = hour_of_day_start + HOUR_OF_DAY_SEGMENT_LENGTH;

        match self.decode_binary_coded_decimal(hour_of_day_start, hour_of_day_end) {
            Ok(hour_of_day) => Ok(hour_of_day as u8),
            Err(time_specification_field_error) => Err(time_specification_field_error),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn minute_of_hour(&self) -> Result<u8, TimeSpecificationFieldError> {
        let minute_of_hour_start = YEAR_SEGMENT_LENGTH + CALENDAR_SEGMENT_LENGTH + HOUR_OF_DAY_SEGMENT_LENGTH;
        let minute_of_hour_end = minute_of_hour_start + MINUTE_OF_HOUR_SEGMENT_LENGTH;

        match self.decode_binary_coded_decimal(minute_of_hour_start, minute_of_hour_end) {
            Ok(minute_of_hour) => Ok(minute_of_hour as u8),
            Err(time_specification_field_error) => Err(time_specification_field_error),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn second_of_minute(&self) -> Result<u8, TimeSpecificationFieldError> {
        let second_of_minute_start = YEAR_SEGMENT_LENGTH + CALENDAR_SEGMENT_LENGTH + HOUR_OF_DAY_SEGMENT_LENGTH + MINUTE_OF_HOUR_SEGMENT_LENGTH;
        let second_of_minute_end = second_of_minute_start + SECOND_OF_MINUTE_SEGMENT_LENGTH;

        match self.decode_binary_coded_decimal(second_of_minute_start, second_of_minute_end) {
            Ok(second_of_minute) => Ok(second_of_minute as u8),
            Err(time_specification_field_error) => Err(time_specification_field_error),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn subsecond(&self, index: u8) -> Result<u8, TimeSpecificationFieldError> {
        if index >= self.resolution() {
            return Err(TimeSpecificationFieldError::InvalidResolution);
        }

        let subsecond_start = TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM + index as usize * SUBSECOND_SEGMENT_LENGTH;
        let subsecond_end = subsecond_start + SUBSECOND_SEGMENT_LENGTH;

        match self.decode_binary_coded_decimal(subsecond_start, subsecond_end) {
            Ok(subsecond) => Ok(subsecond as u8),
            Err(time_specification_field_error) => Err(time_specification_field_error),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    fn decode_binary_coded_decimal(&self, binary_coded_decimal_start: usize, binary_coded_decimal_end: usize) -> Result<u16, TimeSpecificationFieldError> {
        let mut value = 0u16;

        for octet in &self.buffer[binary_coded_decimal_start..binary_coded_decimal_end] {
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
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_calendar_segmented_time_code::time_specification_field::TimeSpecificationFieldError;
    use crate::ccsds_calendar_segmented_time_code::time_specification_field::time_specification_field::CalendarVariationFlag;
    use crate::ccsds_calendar_segmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;

    fn time_specification_field(buffer: &[u8], calendar_variation_flag: CalendarVariationFlag, resolution: u8) -> TimeSpecificationField<'_> {
        match TimeSpecificationField::new(buffer, calendar_variation_flag, resolution) {
            Ok(time_specification_field) => time_specification_field,
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }
    }

    #[test]
    fn reads_month_of_year_day_of_month_variation() {
        let buffer = [0x19, 0x88, 0x01, 0x18, 0x17, 0x20, 0x43, 0x12, 0x34];
        let time_specification_field = time_specification_field(&buffer, CalendarVariationFlag::MonthOfYearDayOfMonth, 2);

        assert_eq!(time_specification_field.year(), Ok(1988));
        assert_eq!(time_specification_field.month_of_year(), Ok(Some(1)));
        assert_eq!(time_specification_field.day_of_month(), Ok(Some(18)));
        assert_eq!(time_specification_field.day_of_year(), Ok(None));
        assert_eq!(time_specification_field.hour_of_day(), Ok(17));
        assert_eq!(time_specification_field.minute_of_hour(), Ok(20));
        assert_eq!(time_specification_field.second_of_minute(), Ok(43));
        assert_eq!(time_specification_field.subsecond(0), Ok(12));
        assert_eq!(time_specification_field.subsecond(1), Ok(34));
        assert_eq!(time_specification_field.subsecond(2), Err(TimeSpecificationFieldError::InvalidResolution));
    }

    #[test]
    fn reads_day_of_year_variation() {
        let buffer = [0x20, 0x24, 0x03, 0x66, 0x23, 0x59, 0x60];
        let time_specification_field = time_specification_field(&buffer, CalendarVariationFlag::DayOfYear, 0);

        assert_eq!(time_specification_field.day_of_year(), Ok(Some(366)));
        assert_eq!(time_specification_field.month_of_year(), Ok(None));
        assert_eq!(time_specification_field.second_of_minute(), Ok(60));
        assert_eq!(time_specification_field.resolution(), 0);
    }

    #[test]
    fn rejects_values_outside_range_of_segment_counters() {
        let cases: [([u8; 7], CalendarVariationFlag, TimeSpecificationFieldError); 10] = [
            ([0x00, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00], CalendarVariationFlag::MonthOfYearDayOfMonth, TimeSpecificationFieldError::InvalidYear),
            ([0x19, 0x8A, 0x01, 0x01, 0x00, 0x00, 0x00], CalendarVariationFlag::MonthOfYearDayOfMonth, TimeSpecificationFieldError::InvalidBinaryCodedDecimal),
            ([0x20, 0x23, 0x13, 0x01, 0x00, 0x00, 0x00], CalendarVariationFlag::MonthOfYearDayOfMonth, TimeSpecificationFieldError::InvalidMonthOfYear),
            ([0x20, 0x23, 0x02, 0x29, 0x00, 0x00, 0x00], CalendarVariationFlag::MonthOfYearDayOfMonth, TimeSpecificationFieldError::InvalidDayOfMonth),
            ([0x20, 0x23, 0x03, 0x66, 0x00, 0x00, 0x00], CalendarVariationFlag::DayOfYear, TimeSpecificationFieldError::InvalidDayOfYear),
            ([0x20, 0x23, 0x10, 0x01, 0x00, 0x00, 0x00], CalendarVariationFlag::DayOfYear, TimeSpecificationFieldError::InvalidDayOfYear),
            ([0x20, 0x23, 0x00, 0x00, 0x00, 0x00, 0x00], CalendarVariationFlag::DayOfYear, TimeSpecificationFieldError::InvalidDayOfYear),
            ([0x20, 0x23, 0x01, 0x01, 0x24, 0x00, 0x00], CalendarVariationFlag::MonthOfYearDayOfMonth, TimeSpecificationFieldError::InvalidHourOfDay),
            ([0x20, 0x23, 0x01, 0x01, 0x00, 0x60, 0x00], CalendarVariationFlag::MonthOfYearDayOfMonth, TimeSpecificationFieldError::InvalidMinuteOfHour),
            ([0x20, 0x23, 0x01, 0x01, 0x00, 0x00, 0x61], CalendarVariationFlag::MonthOfYearDayOfMonth, TimeSpecificationFieldError::InvalidSecondOfMinute),
        ];

        for (buffer, calendar_variation_flag, time_specification_field_error) in cases {
            assert_eq!(TimeSpecificationField::new(&buffer, calendar_variation_flag, 0).and_then(|view| view.validate()).err(), Some(time_specification_field_error));
        }
    }

    #[test]
    fn rejects_invalid_length_and_subsecond() {
        assert_eq!(TimeSpecificationField::new(&[0; 7], CalendarVariationFlag::DayOfYear, 7).and_then(|view| view.validate()).err(), Some(TimeSpecificationFieldError::InvalidResolution));
        assert_eq!(TimeSpecificationField::new(&[0; 8], CalendarVariationFlag::DayOfYear, 0).and_then(|view| view.validate()).err(), Some(TimeSpecificationFieldError::InvalidLength));
        assert_eq!(TimeSpecificationField::new(&[0x20, 0x23, 0x01, 0x01, 0x00, 0x00, 0x00, 0xA0], CalendarVariationFlag::MonthOfYearDayOfMonth, 1).and_then(|view| view.validate()).err(), Some(TimeSpecificationFieldError::InvalidBinaryCodedDecimal));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 7];

        let octets = match TimeSpecificationField::new(&buffer, CalendarVariationFlag::DayOfYear, 0) {
            Ok(time_specification_field) => time_specification_field.buffer(),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_time_specification_field() {
        let buffer = [0xFFu8; 7];

        let octets = match TimeSpecificationField::new(&buffer, CalendarVariationFlag::DayOfYear, 0) {
            Ok(time_specification_field) => time_specification_field.into_buffer(),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        assert_eq!(octets, &buffer);
    }
}
