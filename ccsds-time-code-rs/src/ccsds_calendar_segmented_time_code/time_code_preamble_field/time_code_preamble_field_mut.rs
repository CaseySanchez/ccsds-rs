use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::RESOLUTION_MAXIMUM;
use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;

pub use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::CalendarVariationFlag;
pub use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
pub use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
pub use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.4.2 P-Field
pub struct TimeCodePreambleFieldMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> TimeCodePreambleFieldMut<'a> {
    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TimeCodePreambleFieldError> {
        if buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH {
            return Err(TimeCodePreambleFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn time_code_preamble_field(&self) -> TimeCodePreambleField<'_> {
        TimeCodePreambleField { buffer: self.buffer }
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn set_time_code_preamble_field_extension(&mut self, time_code_preamble_field_extension: TimeCodePreambleFieldExtension) -> Result<(), TimeCodePreambleFieldError> {
        if time_code_preamble_field_extension != TimeCodePreambleFieldExtension::NotExtended {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension);
        }

        let time_code_preamble_field_extension = u8::from(time_code_preamble_field_extension);

        self.buffer[0] &= !0b10000000;
        self.buffer[0] |= (time_code_preamble_field_extension << 7) & 0b10000000;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn set_time_code_identification(&mut self, time_code_identification: TimeCodeIdentification) -> Result<(), TimeCodePreambleFieldError> {
        if time_code_identification != TimeCodeIdentification::CcsdsCalendarSegmentedTimeCode {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification);
        }

        let time_code_identification = u8::from(time_code_identification);

        self.buffer[0] &= !0b01110000;
        self.buffer[0] |= (time_code_identification << 4) & 0b01110000;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn set_calendar_variation_flag(&mut self, calendar_variation_flag: CalendarVariationFlag) {
        let calendar_variation_flag = u8::from(calendar_variation_flag);

        self.buffer[0] &= !0b00001000;
        self.buffer[0] |= (calendar_variation_flag << 3) & 0b00001000;
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn set_resolution(&mut self, resolution: u8) -> Result<(), TimeCodePreambleFieldError> {
        if resolution > RESOLUTION_MAXIMUM {
            return Err(TimeCodePreambleFieldError::InvalidResolution);
        }

        self.buffer[0] &= !0b00000111;
        self.buffer[0] |= resolution & 0b00000111;

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
    use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
    use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::CalendarVariationFlag;
    use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodeIdentification;
    use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldExtension;
    use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;

    #[test]
    fn writes_each_field_in_place() {
        let mut buffer = [0u8];

        match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(mut time_code_preamble_field) => {
                assert_eq!(time_code_preamble_field.set_time_code_preamble_field_extension(TimeCodePreambleFieldExtension::NotExtended), Ok(()));
                assert_eq!(time_code_preamble_field.set_time_code_identification(TimeCodeIdentification::CcsdsCalendarSegmentedTimeCode), Ok(()));
                time_code_preamble_field.set_calendar_variation_flag(CalendarVariationFlag::DayOfYear);
                assert_eq!(time_code_preamble_field.set_resolution(0b011), Ok(()));
                assert_eq!(time_code_preamble_field.time_code_preamble_field().resolution(), 0b011);
            },
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        }

        assert_eq!(buffer, [0b0101_1011]);
        assert!(TimeCodePreambleField::new(&buffer).is_ok());
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8];

        match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(mut time_code_preamble_field) => {
                assert_eq!(time_code_preamble_field.set_time_code_preamble_field_extension(TimeCodePreambleFieldExtension::Extended), Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension));
                assert_eq!(time_code_preamble_field.set_time_code_identification(TimeCodeIdentification::CcsdsDaySegmentedTimeCode), Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification));
                assert_eq!(time_code_preamble_field.set_resolution(0b111), Err(TimeCodePreambleFieldError::InvalidResolution));
            },
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        }
    }
}
