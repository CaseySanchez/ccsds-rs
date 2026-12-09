use core::unreachable;

use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::validate_time_code_preamble_field;
use crate::time_code_field::time_code_preamble_field::time_code_preamble_field_octet;

pub use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::CalendarVariationFlag;
pub use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
pub use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.4.2 P-Field
pub struct TimeCodePreambleField<'a> {
    pub buffer: &'a [u8],
}

impl<'a> TimeCodePreambleField<'a> {
    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn new(buffer: &'a [u8]) -> Result<Self, TimeCodePreambleFieldError> {
        if let Err(time_code_preamble_field_error) = validate_time_code_preamble_field(buffer) {
            return Err(time_code_preamble_field_error);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn time_code_preamble_field_extension(&self) -> TimeCodePreambleFieldExtension {
        time_code_preamble_field_octet(self.buffer, 0).time_code_preamble_field_extension()
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn time_code_identification(&self) -> TimeCodeIdentification {
        time_code_preamble_field_octet(self.buffer, 0).time_code_identification()
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn calendar_variation_flag(&self) -> CalendarVariationFlag {
        let calendar_variation_flag = (self.buffer[0] & 0b00001000) >> 3;

        match CalendarVariationFlag::try_from(calendar_variation_flag) {
            Ok(calendar_variation_flag) => calendar_variation_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn resolution(&self) -> u8 {
        self.buffer[0] & 0b00000111
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
    use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::time_code_preamble_field::CalendarVariationFlag;
    use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodeIdentification;
    use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;

    #[test]
    fn reads_each_field() {
        match TimeCodePreambleField::new(&[0b0101_1110]) {
            Ok(time_code_preamble_field) => {
                assert_eq!(time_code_preamble_field.time_code_identification(), TimeCodeIdentification::CcsdsCalendarSegmentedTimeCode);
                assert_eq!(time_code_preamble_field.calendar_variation_flag(), CalendarVariationFlag::DayOfYear);
                assert_eq!(time_code_preamble_field.resolution(), 0b110);
            },
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        }
    }

    #[test]
    fn rejects_invalid_time_code_preamble_field() {
        assert_eq!(TimeCodePreambleField::new(&[]).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleField::new(&[0b1101_0000]).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension));
        assert_eq!(TimeCodePreambleField::new(&[0b0100_0000]).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodeIdentification));
        assert_eq!(TimeCodePreambleField::new(&[0b0101_0111]).err(), Some(TimeCodePreambleFieldError::InvalidResolution));
    }
}
