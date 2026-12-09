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
use crate::ccsds_calendar_segmented_time_code::time_specification_field::encode_binary_coded_decimal;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::time_specification_field_length;
use crate::range_of_segment_counters::DAY_OF_MONTH_MAXIMUM;
use crate::range_of_segment_counters::DAY_OF_MONTH_MINIMUM;
use crate::range_of_segment_counters::validate_day_of_year;
use crate::range_of_segment_counters::validate_hour_of_day;
use crate::range_of_segment_counters::validate_minute_of_hour;
use crate::range_of_segment_counters::validate_month_of_year;
use crate::range_of_segment_counters::validate_second_of_minute;
use crate::range_of_segment_counters::validate_year;

pub use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::CalendarVariationFlag;
pub use crate::ccsds_calendar_segmented_time_code::time_specification_field::TimeSpecificationFieldError;
pub use crate::ccsds_calendar_segmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;

/// CCSDS 301.0-B-4 - 3.4.1 T-Field
pub struct TimeSpecificationFieldMut<'a> {
    pub buffer: &'a mut [u8],
    pub calendar_variation_flag: CalendarVariationFlag,
}

impl<'a> TimeSpecificationFieldMut<'a> {
    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn new(buffer: &'a mut [u8], calendar_variation_flag: CalendarVariationFlag, resolution: u8) -> Result<Self, TimeSpecificationFieldError> {
        let time_specification_field_length = match time_specification_field_length(resolution) {
            Ok(time_specification_field_length) => time_specification_field_length,
            Err(time_specification_field_error) => return Err(time_specification_field_error),
        };

        if buffer.len() != time_specification_field_length {
            return Err(TimeSpecificationFieldError::InvalidLength);
        }

        Ok(Self {
            buffer,
            calendar_variation_flag,
        })
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn time_specification_field(&self) -> TimeSpecificationField<'_> {
        TimeSpecificationField {
            buffer: self.buffer,
            calendar_variation_flag: self.calendar_variation_flag,
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn set_year(&mut self, year: u16) -> Result<(), TimeSpecificationFieldError> {
        if !validate_year(year) {
            return Err(TimeSpecificationFieldError::InvalidYear);
        }

        let year_start = 0usize;
        let year_end = year_start + YEAR_SEGMENT_LENGTH;

        encode_binary_coded_decimal(&mut self.buffer[year_start..year_end], year);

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

        encode_binary_coded_decimal(&mut self.buffer[month_of_year_start..month_of_year_end], month_of_year as u16);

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

        encode_binary_coded_decimal(&mut self.buffer[day_of_month_start..day_of_month_end], day_of_month as u16);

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

        encode_binary_coded_decimal(&mut self.buffer[day_of_year_start..day_of_year_end], day_of_year);

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn set_hour_of_day(&mut self, hour_of_day: u8) -> Result<(), TimeSpecificationFieldError> {
        if !validate_hour_of_day(hour_of_day) {
            return Err(TimeSpecificationFieldError::InvalidHourOfDay);
        }

        let hour_of_day_start = YEAR_SEGMENT_LENGTH + CALENDAR_SEGMENT_LENGTH;
        let hour_of_day_end = hour_of_day_start + HOUR_OF_DAY_SEGMENT_LENGTH;

        encode_binary_coded_decimal(&mut self.buffer[hour_of_day_start..hour_of_day_end], hour_of_day as u16);

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn set_minute_of_hour(&mut self, minute_of_hour: u8) -> Result<(), TimeSpecificationFieldError> {
        if !validate_minute_of_hour(minute_of_hour) {
            return Err(TimeSpecificationFieldError::InvalidMinuteOfHour);
        }

        let minute_of_hour_start = YEAR_SEGMENT_LENGTH + CALENDAR_SEGMENT_LENGTH + HOUR_OF_DAY_SEGMENT_LENGTH;
        let minute_of_hour_end = minute_of_hour_start + MINUTE_OF_HOUR_SEGMENT_LENGTH;

        encode_binary_coded_decimal(&mut self.buffer[minute_of_hour_start..minute_of_hour_end], minute_of_hour as u16);

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn set_second_of_minute(&mut self, second_of_minute: u8) -> Result<(), TimeSpecificationFieldError> {
        if !validate_second_of_minute(second_of_minute) {
            return Err(TimeSpecificationFieldError::InvalidSecondOfMinute);
        }

        let second_of_minute_start = YEAR_SEGMENT_LENGTH + CALENDAR_SEGMENT_LENGTH + HOUR_OF_DAY_SEGMENT_LENGTH + MINUTE_OF_HOUR_SEGMENT_LENGTH;
        let second_of_minute_end = second_of_minute_start + SECOND_OF_MINUTE_SEGMENT_LENGTH;

        encode_binary_coded_decimal(&mut self.buffer[second_of_minute_start..second_of_minute_end], second_of_minute as u16);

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

        encode_binary_coded_decimal(&mut self.buffer[subsecond_start..subsecond_end], subsecond as u16);

        Ok(())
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
                assert_eq!(time_specification_field.time_specification_field().year(), Ok(1988));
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
}
