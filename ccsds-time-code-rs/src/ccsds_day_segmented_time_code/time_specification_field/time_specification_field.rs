use crate::ccsds_day_segmented_time_code::time_specification_field::MILLISECOND_OF_DAY_SEGMENT_LENGTH;
use crate::ccsds_day_segmented_time_code::time_specification_field::day_segment_length;
use crate::ccsds_day_segmented_time_code::time_specification_field::read_segment;
use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field_length;
use crate::ccsds_day_segmented_time_code::time_specification_field::validate_millisecond_of_day;
use crate::ccsds_day_segmented_time_code::time_specification_field::validate_submillisecond_of_millisecond;

pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfDaySegment;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfSubmillisecondSegment;
pub use crate::ccsds_day_segmented_time_code::time_specification_field::TimeSpecificationFieldError;

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub struct TimeSpecificationField<'a> {
    pub buffer: &'a [u8],
    pub length_of_day_segment: LengthOfDaySegment,
    pub length_of_submillisecond_segment: LengthOfSubmillisecondSegment,
}

impl<'a> TimeSpecificationField<'a> {
    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn new(buffer: &'a [u8], length_of_day_segment: LengthOfDaySegment, length_of_submillisecond_segment: LengthOfSubmillisecondSegment) -> Result<Self, TimeSpecificationFieldError> {
        let time_specification_field_length = match time_specification_field_length(length_of_day_segment, length_of_submillisecond_segment) {
            Ok(time_specification_field_length) => time_specification_field_length,
            Err(time_specification_field_error) => return Err(time_specification_field_error),
        };

        if buffer.len() != time_specification_field_length {
            return Err(TimeSpecificationFieldError::InvalidLength);
        }

        let time_specification_field = Self {
            buffer,
            length_of_day_segment,
            length_of_submillisecond_segment,
        };

        if let Err(time_specification_field_error) = validate_millisecond_of_day(time_specification_field.millisecond_of_day()) {
            return Err(time_specification_field_error);
        }

        if let Some(submillisecond_of_millisecond) = time_specification_field.submillisecond_of_millisecond()
            && let Err(time_specification_field_error) = validate_submillisecond_of_millisecond(length_of_submillisecond_segment, submillisecond_of_millisecond)
        {
            return Err(time_specification_field_error);
        }

        Ok(time_specification_field)
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn day(&self) -> u32 {
        let day_start = 0usize;
        let day_end = day_start + day_segment_length(self.length_of_day_segment);

        read_segment(&self.buffer[day_start..day_end])
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn millisecond_of_day(&self) -> u32 {
        let millisecond_of_day_start = day_segment_length(self.length_of_day_segment);
        let millisecond_of_day_end = millisecond_of_day_start + MILLISECOND_OF_DAY_SEGMENT_LENGTH;

        read_segment(&self.buffer[millisecond_of_day_start..millisecond_of_day_end])
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn submillisecond_of_millisecond(&self) -> Option<u32> {
        let submillisecond_of_millisecond_start = day_segment_length(self.length_of_day_segment) + MILLISECOND_OF_DAY_SEGMENT_LENGTH;
        let submillisecond_of_millisecond_end = self.buffer.len();

        if submillisecond_of_millisecond_end == submillisecond_of_millisecond_start {
            return None;
        }

        Some(read_segment(&self.buffer[submillisecond_of_millisecond_start..submillisecond_of_millisecond_end]))
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_day_segmented_time_code::time_specification_field::TimeSpecificationFieldError;
    use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field::LengthOfDaySegment;
    use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field::LengthOfSubmillisecondSegment;
    use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;

    #[test]
    fn reads_each_segment() {
        let buffer = [0x00, 0x01, 0x05, 0x26, 0x5F, 0xE7, 0x03, 0xE7];

        match TimeSpecificationField::new(&buffer, LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::SixteenBit) {
            Ok(time_specification_field) => {
                assert_eq!(time_specification_field.day(), 1);
                assert_eq!(time_specification_field.millisecond_of_day(), 86_400_999);
                assert_eq!(time_specification_field.submillisecond_of_millisecond(), Some(999));
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }
    }

    #[test]
    fn reads_24_bit_day_without_submillisecond_segment() {
        let buffer = [0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00];

        match TimeSpecificationField::new(&buffer, LengthOfDaySegment::TwentyFourBit, LengthOfSubmillisecondSegment::Absent) {
            Ok(time_specification_field) => {
                assert_eq!(time_specification_field.day(), 0xFF_FFFF);
                assert_eq!(time_specification_field.submillisecond_of_millisecond(), None);
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }
    }

    #[test]
    fn accepts_any_32_bit_submillisecond_segment() {
        let buffer = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF];

        assert!(TimeSpecificationField::new(&buffer, LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::ThirtyTwoBit).is_ok());
    }

    #[test]
    fn rejects_invalid_time_specification_field() {
        assert_eq!(TimeSpecificationField::new(&[0; 6], LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Reserved).err(), Some(TimeSpecificationFieldError::InvalidLengthOfSubmillisecondSegment));
        assert_eq!(TimeSpecificationField::new(&[0; 7], LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Absent).err(), Some(TimeSpecificationFieldError::InvalidLength));
        assert_eq!(TimeSpecificationField::new(&[0x00, 0x00, 0x05, 0x26, 0x5F, 0xE8], LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Absent).err(), Some(TimeSpecificationFieldError::InvalidMillisecondOfDay));
        assert_eq!(TimeSpecificationField::new(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0xE8], LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::SixteenBit).err(), Some(TimeSpecificationFieldError::InvalidSubmillisecondOfMillisecond));
    }
}
