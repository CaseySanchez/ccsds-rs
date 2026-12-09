use crate::ccsds_day_segmented_time_code::time_specification_field::MILLISECOND_OF_DAY_SEGMENT_LENGTH;
use crate::ccsds_day_segmented_time_code::time_specification_field::day_segment_length;
use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field_length;
use crate::ccsds_day_segmented_time_code::time_specification_field::validate_millisecond_of_day;
use crate::ccsds_day_segmented_time_code::time_specification_field::validate_submillisecond_of_millisecond;
use crate::ccsds_day_segmented_time_code::time_specification_field::write_segment;

pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfDaySegment;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfSubmillisecondSegment;
pub use crate::ccsds_day_segmented_time_code::time_specification_field::TimeSpecificationFieldError;
pub use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub struct TimeSpecificationFieldMut<'a> {
    pub buffer: &'a mut [u8],
    pub length_of_day_segment: LengthOfDaySegment,
    pub length_of_submillisecond_segment: LengthOfSubmillisecondSegment,
}

impl<'a> TimeSpecificationFieldMut<'a> {
    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn new(buffer: &'a mut [u8], length_of_day_segment: LengthOfDaySegment, length_of_submillisecond_segment: LengthOfSubmillisecondSegment) -> Result<Self, TimeSpecificationFieldError> {
        let time_specification_field_length = match time_specification_field_length(length_of_day_segment, length_of_submillisecond_segment) {
            Ok(time_specification_field_length) => time_specification_field_length,
            Err(time_specification_field_error) => return Err(time_specification_field_error),
        };

        if buffer.len() != time_specification_field_length {
            return Err(TimeSpecificationFieldError::InvalidLength);
        }

        Ok(Self {
            buffer,
            length_of_day_segment,
            length_of_submillisecond_segment,
        })
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn time_specification_field(&self) -> TimeSpecificationField<'_> {
        TimeSpecificationField {
            buffer: self.buffer,
            length_of_day_segment: self.length_of_day_segment,
            length_of_submillisecond_segment: self.length_of_submillisecond_segment,
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn set_day(&mut self, day: u32) -> Result<(), TimeSpecificationFieldError> {
        let day_start = 0usize;
        let day_end = day_start + day_segment_length(self.length_of_day_segment);

        if day.checked_shr(8 * (day_end - day_start) as u32).unwrap_or(0) != 0 {
            return Err(TimeSpecificationFieldError::InvalidDay);
        }

        write_segment(&mut self.buffer[day_start..day_end], day);

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn set_millisecond_of_day(&mut self, millisecond_of_day: u32) -> Result<(), TimeSpecificationFieldError> {
        if let Err(time_specification_field_error) = validate_millisecond_of_day(millisecond_of_day) {
            return Err(time_specification_field_error);
        }

        let millisecond_of_day_start = day_segment_length(self.length_of_day_segment);
        let millisecond_of_day_end = millisecond_of_day_start + MILLISECOND_OF_DAY_SEGMENT_LENGTH;

        write_segment(&mut self.buffer[millisecond_of_day_start..millisecond_of_day_end], millisecond_of_day);

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn set_submillisecond_of_millisecond(&mut self, submillisecond_of_millisecond: u32) -> Result<(), TimeSpecificationFieldError> {
        if let Err(time_specification_field_error) = validate_submillisecond_of_millisecond(self.length_of_submillisecond_segment, submillisecond_of_millisecond) {
            return Err(time_specification_field_error);
        }

        let submillisecond_of_millisecond_start = day_segment_length(self.length_of_day_segment) + MILLISECOND_OF_DAY_SEGMENT_LENGTH;
        let submillisecond_of_millisecond_end = self.buffer.len();

        write_segment(&mut self.buffer[submillisecond_of_millisecond_start..submillisecond_of_millisecond_end], submillisecond_of_millisecond);

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_day_segmented_time_code::time_specification_field::TimeSpecificationFieldError;
    use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field_mut::LengthOfDaySegment;
    use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field_mut::LengthOfSubmillisecondSegment;
    use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field_mut::TimeSpecificationFieldMut;

    #[test]
    fn writes_each_segment_in_place() {
        let mut buffer = [0u8; 8];

        match TimeSpecificationFieldMut::new(&mut buffer, LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::SixteenBit) {
            Ok(mut time_specification_field) => {
                assert_eq!(time_specification_field.set_day(0x1234), Ok(()));
                assert_eq!(time_specification_field.set_millisecond_of_day(86_400_999), Ok(()));
                assert_eq!(time_specification_field.set_submillisecond_of_millisecond(999), Ok(()));
                assert_eq!(time_specification_field.time_specification_field().day(), 0x1234);
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }

        assert_eq!(buffer, [0x12, 0x34, 0x05, 0x26, 0x5F, 0xE7, 0x03, 0xE7]);
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 6];

        match TimeSpecificationFieldMut::new(&mut buffer, LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Absent) {
            Ok(mut time_specification_field) => {
                assert_eq!(time_specification_field.set_day(0x1_0000), Err(TimeSpecificationFieldError::InvalidDay));
                assert_eq!(time_specification_field.set_millisecond_of_day(86_401_000), Err(TimeSpecificationFieldError::InvalidMillisecondOfDay));
                assert_eq!(time_specification_field.set_submillisecond_of_millisecond(0), Err(TimeSpecificationFieldError::InvalidLengthOfSubmillisecondSegment));
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }
    }
}
