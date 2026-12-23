use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::RESOLUTION_MAXIMUM;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::CALENDAR_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::DAY_OF_MONTH_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::DAY_OF_YEAR_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::HOUR_OF_DAY_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::MINUTE_OF_HOUR_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::MONTH_OF_YEAR_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::SECOND_OF_MINUTE_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::SUBSECOND_SEGMENT_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::SUBSECOND_SEGMENT_MAXIMUM;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::YEAR_SEGMENT_LENGTH;
use crate::range_of_segment_counters::DAY_OF_MONTH_MAXIMUM;
use crate::range_of_segment_counters::DAY_OF_MONTH_MINIMUM;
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
pub struct TimeSpecificationFieldMut<'a> {
    buffer: &'a mut [u8],
    calendar_variation_flag: CalendarVariationFlag,
}

impl<'a> TimeSpecificationFieldMut<'a> {
    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn new(buffer: &'a mut [u8], calendar_variation_flag: CalendarVariationFlag, resolution: u8) -> Result<Self, TimeSpecificationFieldError> {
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
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_year(&mut self, year: u16) -> Result<(), TimeSpecificationFieldError> {
        if !validate_year(year) {
            return Err(TimeSpecificationFieldError::InvalidYear);
        }

        let year_start = 0usize;
        let year_end = year_start + YEAR_SEGMENT_LENGTH;

        self.encode_binary_coded_decimal(year_start, year_end, year);

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.1.1 Month of Year/Day of Month Calendar Variation
    pub fn set_month_of_year(&mut self, month_of_year: u8) -> Result<(), TimeSpecificationFieldError> {
        if self.calendar_variation_flag != CalendarVariationFlag::MonthOfYearDayOfMonth {
            return Err(TimeSpecificationFieldError::InvalidCalendarVariationFlag);
        }

        if !validate_month_of_year(month_of_year) {
            return Err(TimeSpecificationFieldError::InvalidMonthOfYear);
        }

        let month_of_year_start = YEAR_SEGMENT_LENGTH;
        let month_of_year_end = month_of_year_start + MONTH_OF_YEAR_SEGMENT_LENGTH;

        self.encode_binary_coded_decimal(month_of_year_start, month_of_year_end, month_of_year as u16);

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.1.1 Month of Year/Day of Month Calendar Variation
    pub fn set_day_of_month(&mut self, day_of_month: u8) -> Result<(), TimeSpecificationFieldError> {
        if self.calendar_variation_flag != CalendarVariationFlag::MonthOfYearDayOfMonth {
            return Err(TimeSpecificationFieldError::InvalidCalendarVariationFlag);
        }

        if !(DAY_OF_MONTH_MINIMUM..=DAY_OF_MONTH_MAXIMUM).contains(&day_of_month) {
            return Err(TimeSpecificationFieldError::InvalidDayOfMonth);
        }

        let day_of_month_start = YEAR_SEGMENT_LENGTH + MONTH_OF_YEAR_SEGMENT_LENGTH;
        let day_of_month_end = day_of_month_start + DAY_OF_MONTH_SEGMENT_LENGTH;

        self.encode_binary_coded_decimal(day_of_month_start, day_of_month_end, day_of_month as u16);

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.1.2 Day of Year Calendar Variation
    pub fn set_day_of_year(&mut self, day_of_year: u16) -> Result<(), TimeSpecificationFieldError> {
        if self.calendar_variation_flag != CalendarVariationFlag::DayOfYear {
            return Err(TimeSpecificationFieldError::InvalidCalendarVariationFlag);
        }

        if !validate_day_of_year(None, day_of_year) {
            return Err(TimeSpecificationFieldError::InvalidDayOfYear);
        }

        let day_of_year_start = YEAR_SEGMENT_LENGTH;
        let day_of_year_end = day_of_year_start + DAY_OF_YEAR_SEGMENT_LENGTH;

        self.encode_binary_coded_decimal(day_of_year_start, day_of_year_end, day_of_year);

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn set_hour_of_day(&mut self, hour_of_day: u8) -> Result<(), TimeSpecificationFieldError> {
        if !validate_hour_of_day(hour_of_day) {
            return Err(TimeSpecificationFieldError::InvalidHourOfDay);
        }

        let hour_of_day_start = YEAR_SEGMENT_LENGTH + CALENDAR_SEGMENT_LENGTH;
        let hour_of_day_end = hour_of_day_start + HOUR_OF_DAY_SEGMENT_LENGTH;

        self.encode_binary_coded_decimal(hour_of_day_start, hour_of_day_end, hour_of_day as u16);

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn set_minute_of_hour(&mut self, minute_of_hour: u8) -> Result<(), TimeSpecificationFieldError> {
        if !validate_minute_of_hour(minute_of_hour) {
            return Err(TimeSpecificationFieldError::InvalidMinuteOfHour);
        }

        let minute_of_hour_start = YEAR_SEGMENT_LENGTH + CALENDAR_SEGMENT_LENGTH + HOUR_OF_DAY_SEGMENT_LENGTH;
        let minute_of_hour_end = minute_of_hour_start + MINUTE_OF_HOUR_SEGMENT_LENGTH;

        self.encode_binary_coded_decimal(minute_of_hour_start, minute_of_hour_end, minute_of_hour as u16);

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn set_second_of_minute(&mut self, second_of_minute: u8) -> Result<(), TimeSpecificationFieldError> {
        if !validate_second_of_minute(second_of_minute) {
            return Err(TimeSpecificationFieldError::InvalidSecondOfMinute);
        }

        let second_of_minute_start = YEAR_SEGMENT_LENGTH + CALENDAR_SEGMENT_LENGTH + HOUR_OF_DAY_SEGMENT_LENGTH + MINUTE_OF_HOUR_SEGMENT_LENGTH;
        let second_of_minute_end = second_of_minute_start + SECOND_OF_MINUTE_SEGMENT_LENGTH;

        self.encode_binary_coded_decimal(second_of_minute_start, second_of_minute_end, second_of_minute as u16);

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn set_subsecond(&mut self, index: u8, subsecond: u8) -> Result<(), TimeSpecificationFieldError> {
        let subsecond_start = TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM + index as usize * SUBSECOND_SEGMENT_LENGTH;
        let subsecond_end = subsecond_start + SUBSECOND_SEGMENT_LENGTH;

        if subsecond_end > self.buffer.len() {
            return Err(TimeSpecificationFieldError::InvalidResolution);
        }

        if subsecond > SUBSECOND_SEGMENT_MAXIMUM {
            return Err(TimeSpecificationFieldError::InvalidSubsecond);
        }

        self.encode_binary_coded_decimal(subsecond_start, subsecond_end, subsecond as u16);

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    fn encode_binary_coded_decimal(&mut self, binary_coded_decimal_start: usize, binary_coded_decimal_end: usize, value: u16) {
        let mut remaining_value = value;

        for octet in self.buffer[binary_coded_decimal_start..binary_coded_decimal_end].iter_mut().rev() {
            let low_digit = (remaining_value % 10) as u8;
            let high_digit = ((remaining_value / 10) % 10) as u8;

            *octet = (high_digit << 4) | low_digit;
            remaining_value /= 100;
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_calendar_segmented_time_code::time_specification_field::TimeSpecificationFieldError;
    use crate::ccsds_calendar_segmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;
    use crate::ccsds_calendar_segmented_time_code::time_specification_field::time_specification_field_mut::CalendarVariationFlag;
    use crate::ccsds_calendar_segmented_time_code::time_specification_field::time_specification_field_mut::TimeSpecificationFieldMut;

    #[test]
    fn writes_month_of_year_day_of_month_variation_in_place() {
        let mut buffer = [0u8; 8];

        match TimeSpecificationFieldMut::new(&mut buffer, CalendarVariationFlag::MonthOfYearDayOfMonth, 1) {
            Ok(mut time_specification_field) => {
                assert_eq!(time_specification_field.set_year(1988), Ok(()));
                assert_eq!(time_specification_field.set_month_of_year(1), Ok(()));
                assert_eq!(time_specification_field.set_day_of_month(18), Ok(()));
                assert_eq!(time_specification_field.set_hour_of_day(17), Ok(()));
                assert_eq!(time_specification_field.set_minute_of_hour(20), Ok(()));
                assert_eq!(time_specification_field.set_second_of_minute(43), Ok(()));
                assert_eq!(time_specification_field.set_subsecond(0, 12), Ok(()));
                assert_eq!(time_specification_field.year(), Ok(1988));
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }

        assert_eq!(buffer, [0x19, 0x88, 0x01, 0x18, 0x17, 0x20, 0x43, 0x12]);
        assert!(TimeSpecificationField::new(&buffer, CalendarVariationFlag::MonthOfYearDayOfMonth, 1).is_ok());
    }

    #[test]
    fn writes_day_of_year_variation_in_place() {
        let mut buffer = [0u8; 7];

        match TimeSpecificationFieldMut::new(&mut buffer, CalendarVariationFlag::DayOfYear, 0) {
            Ok(mut time_specification_field) => {
                assert_eq!(time_specification_field.set_year(2024), Ok(()));
                assert_eq!(time_specification_field.set_day_of_year(366), Ok(()));
                assert_eq!(time_specification_field.set_month_of_year(1), Err(TimeSpecificationFieldError::InvalidCalendarVariationFlag));
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }

        assert_eq!(buffer, [0x20, 0x24, 0x03, 0x66, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 7];

        match TimeSpecificationFieldMut::new(&mut buffer, CalendarVariationFlag::MonthOfYearDayOfMonth, 0) {
            Ok(mut time_specification_field) => {
                assert_eq!(time_specification_field.set_year(0), Err(TimeSpecificationFieldError::InvalidYear));
                assert_eq!(time_specification_field.set_month_of_year(13), Err(TimeSpecificationFieldError::InvalidMonthOfYear));
                assert_eq!(time_specification_field.set_day_of_month(32), Err(TimeSpecificationFieldError::InvalidDayOfMonth));
                assert_eq!(time_specification_field.set_day_of_year(1), Err(TimeSpecificationFieldError::InvalidCalendarVariationFlag));
                assert_eq!(time_specification_field.set_hour_of_day(24), Err(TimeSpecificationFieldError::InvalidHourOfDay));
                assert_eq!(time_specification_field.set_minute_of_hour(60), Err(TimeSpecificationFieldError::InvalidMinuteOfHour));
                assert_eq!(time_specification_field.set_second_of_minute(61), Err(TimeSpecificationFieldError::InvalidSecondOfMinute));
                assert_eq!(time_specification_field.set_subsecond(0, 1), Err(TimeSpecificationFieldError::InvalidResolution));
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }

        let mut buffer = [0u8; 8];

        match TimeSpecificationFieldMut::new(&mut buffer, CalendarVariationFlag::MonthOfYearDayOfMonth, 1) {
            Ok(mut time_specification_field) => assert_eq!(time_specification_field.set_subsecond(0, 100), Err(TimeSpecificationFieldError::InvalidSubsecond)),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }
    }

    #[test]
    fn rejects_invalid_length_and_subsecond_through_mutable_view() {
        assert_eq!(TimeSpecificationFieldMut::new(&mut [0; 7], CalendarVariationFlag::DayOfYear, 7).and_then(|view| view.validate()).err(), Some(TimeSpecificationFieldError::InvalidResolution));
        assert_eq!(TimeSpecificationFieldMut::new(&mut [0; 8], CalendarVariationFlag::DayOfYear, 0).and_then(|view| view.validate()).err(), Some(TimeSpecificationFieldError::InvalidLength));
        assert_eq!(TimeSpecificationFieldMut::new(&mut [0x20, 0x23, 0x01, 0x01, 0x00, 0x00, 0x00, 0xA0], CalendarVariationFlag::MonthOfYearDayOfMonth, 1).and_then(|view| view.validate()).err(), Some(TimeSpecificationFieldError::InvalidBinaryCodedDecimal));
    }

    #[test]
    fn rejects_values_outside_range_of_segment_counters_through_mutable_view() {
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

        for (mut buffer, calendar_variation_flag, time_specification_field_error) in cases {
            assert_eq!(TimeSpecificationFieldMut::new(&mut buffer, calendar_variation_flag, 0).and_then(|view| view.validate()).err(), Some(time_specification_field_error));
        }
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 7];

        let mut time_specification_field = match TimeSpecificationFieldMut::new(&mut buffer, CalendarVariationFlag::DayOfYear, 0) {
            Ok(time_specification_field) => time_specification_field,
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        assert_eq!(time_specification_field.buffer(), &[0u8; 7]);

        time_specification_field.buffer_mut().fill(0xFF);

        assert_eq!(time_specification_field.buffer(), &[0xFF; 7]);
        assert_eq!(buffer, [0xFF; 7]);
    }

    #[test]
    fn into_buffer_mut_outlives_time_specification_field_mut() {
        let mut buffer = [0u8; 7];

        let octets = match TimeSpecificationFieldMut::new(&mut buffer, CalendarVariationFlag::DayOfYear, 0) {
            Ok(time_specification_field) => time_specification_field.into_buffer_mut(),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        octets.copy_from_slice(&[0xFFu8; 7]);

        assert_eq!(buffer, [0xFFu8; 7]);
    }
}
