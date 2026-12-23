use core::unreachable;

use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;

pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::EpochIdentification;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfDaySegment;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfSubmillisecondSegment;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
pub use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.3.2 P-Field
pub struct TimeCodePreambleFieldMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TimeCodePreambleFieldMut<'a> {
    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TimeCodePreambleFieldError> {
        if buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH {
            return Err(TimeCodePreambleFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn validate(&self) -> Result<(), TimeCodePreambleFieldError> {
        if self.time_code_preamble_field_extension() != TimeCodePreambleFieldExtension::NotExtended {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension);
        }

        if self.time_code_identification() != TimeCodeIdentification::CcsdsDaySegmentedTimeCode {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification);
        }

        if self.length_of_submillisecond_segment() == LengthOfSubmillisecondSegment::Reserved {
            return Err(TimeCodePreambleFieldError::InvalidLengthOfSubmillisecondSegment);
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn time_code_preamble_field_extension(&self) -> TimeCodePreambleFieldExtension {
        let mut time_code_preamble_field_extension = 0u8;

        time_code_preamble_field_extension |= (self.buffer[0] & 0b10000000) >> 7;

        match TimeCodePreambleFieldExtension::try_from(time_code_preamble_field_extension) {
            Ok(time_code_preamble_field_extension) => time_code_preamble_field_extension,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn time_code_identification(&self) -> TimeCodeIdentification {
        let mut time_code_identification = 0u8;

        time_code_identification |= (self.buffer[0] & 0b01110000) >> 4;

        TimeCodeIdentification::from(time_code_identification)
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn epoch_identification(&self) -> EpochIdentification {
        let mut epoch_identification = 0u8;

        epoch_identification |= (self.buffer[0] & 0b00001000) >> 3;

        match EpochIdentification::try_from(epoch_identification) {
            Ok(epoch_identification) => epoch_identification,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn length_of_day_segment(&self) -> LengthOfDaySegment {
        let mut length_of_day_segment = 0u8;

        length_of_day_segment |= (self.buffer[0] & 0b00000100) >> 2;

        match LengthOfDaySegment::try_from(length_of_day_segment) {
            Ok(length_of_day_segment) => length_of_day_segment,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn length_of_submillisecond_segment(&self) -> LengthOfSubmillisecondSegment {
        let mut length_of_submillisecond_segment = 0u8;

        length_of_submillisecond_segment |= self.buffer[0] & 0b00000011;

        match LengthOfSubmillisecondSegment::try_from(length_of_submillisecond_segment) {
            Ok(length_of_submillisecond_segment) => length_of_submillisecond_segment,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn set_time_code_preamble_field_extension(&mut self, time_code_preamble_field_extension: TimeCodePreambleFieldExtension) -> Result<(), TimeCodePreambleFieldError> {
        if time_code_preamble_field_extension != TimeCodePreambleFieldExtension::NotExtended {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension);
        }

        let time_code_preamble_field_extension = u8::from(time_code_preamble_field_extension);

        self.buffer[0] &= !0b10000000;
        self.buffer[0] |= (time_code_preamble_field_extension << 7) & 0b10000000;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn set_time_code_identification(&mut self, time_code_identification: TimeCodeIdentification) -> Result<(), TimeCodePreambleFieldError> {
        if time_code_identification != TimeCodeIdentification::CcsdsDaySegmentedTimeCode {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification);
        }

        let time_code_identification = u8::from(time_code_identification);

        self.buffer[0] &= !0b01110000;
        self.buffer[0] |= (time_code_identification << 4) & 0b01110000;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn set_epoch_identification(&mut self, epoch_identification: EpochIdentification) {
        let epoch_identification = u8::from(epoch_identification);

        self.buffer[0] &= !0b00001000;
        self.buffer[0] |= (epoch_identification << 3) & 0b00001000;
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn set_length_of_day_segment(&mut self, length_of_day_segment: LengthOfDaySegment) {
        let length_of_day_segment = u8::from(length_of_day_segment);

        self.buffer[0] &= !0b00000100;
        self.buffer[0] |= (length_of_day_segment << 2) & 0b00000100;
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn set_length_of_submillisecond_segment(&mut self, length_of_submillisecond_segment: LengthOfSubmillisecondSegment) -> Result<(), TimeCodePreambleFieldError> {
        if length_of_submillisecond_segment == LengthOfSubmillisecondSegment::Reserved {
            return Err(TimeCodePreambleFieldError::InvalidLengthOfSubmillisecondSegment);
        }

        let length_of_submillisecond_segment = u8::from(length_of_submillisecond_segment);

        self.buffer[0] &= !0b00000011;
        self.buffer[0] |= length_of_submillisecond_segment & 0b00000011;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::EpochIdentification;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::LengthOfDaySegment;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::LengthOfSubmillisecondSegment;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodeIdentification;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldExtension;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;

    #[test]
    fn writes_each_field_in_place() {
        let mut buffer = [0xFFu8];

        match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(mut time_code_preamble_field) => {
                assert_eq!(time_code_preamble_field.set_time_code_preamble_field_extension(TimeCodePreambleFieldExtension::NotExtended), Ok(()));
                assert_eq!(time_code_preamble_field.set_time_code_identification(TimeCodeIdentification::CcsdsDaySegmentedTimeCode), Ok(()));
                time_code_preamble_field.set_epoch_identification(EpochIdentification::Epoch1958January1);
                time_code_preamble_field.set_length_of_day_segment(LengthOfDaySegment::SixteenBit);
                assert_eq!(time_code_preamble_field.set_length_of_submillisecond_segment(LengthOfSubmillisecondSegment::SixteenBit), Ok(()));
                assert_eq!(time_code_preamble_field.length_of_submillisecond_segment(), LengthOfSubmillisecondSegment::SixteenBit);
            },
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        }

        assert_eq!(buffer, [0b0100_0001]);
        assert!(TimeCodePreambleField::new(&buffer).is_ok());
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8];

        match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(mut time_code_preamble_field) => {
                assert_eq!(time_code_preamble_field.set_time_code_preamble_field_extension(TimeCodePreambleFieldExtension::Extended), Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension));
                assert_eq!(time_code_preamble_field.set_time_code_identification(TimeCodeIdentification::AgencyDefinedTimeCode), Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification));
                assert_eq!(time_code_preamble_field.set_length_of_submillisecond_segment(LengthOfSubmillisecondSegment::Reserved), Err(TimeCodePreambleFieldError::InvalidLengthOfSubmillisecondSegment));
            },
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        }

        assert_eq!(TimeCodePreambleFieldMut::new(&mut [0u8; 2]).err(), Some(TimeCodePreambleFieldError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_time_code_preamble_field_through_mutable_view() {
        assert_eq!(TimeCodePreambleFieldMut::new(&mut []).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleFieldMut::new(&mut [0b1100_0000]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension));
        assert_eq!(TimeCodePreambleFieldMut::new(&mut [0b0101_0000]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodeIdentification));
        assert_eq!(TimeCodePreambleFieldMut::new(&mut [0b0100_0011]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidLengthOfSubmillisecondSegment));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; TIME_CODE_PREAMBLE_FIELD_LENGTH];

        let mut time_code_preamble_field = match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        };

        assert_eq!(time_code_preamble_field.buffer(), &[0u8; TIME_CODE_PREAMBLE_FIELD_LENGTH]);

        time_code_preamble_field.buffer_mut().fill(0xFF);

        assert_eq!(time_code_preamble_field.buffer(), &[0xFF; TIME_CODE_PREAMBLE_FIELD_LENGTH]);
        assert_eq!(buffer, [0xFF; TIME_CODE_PREAMBLE_FIELD_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_time_code_preamble_field_mut() {
        let mut buffer = [0u8; TIME_CODE_PREAMBLE_FIELD_LENGTH];

        let octets = match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field.into_buffer_mut(),
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        };

        octets.copy_from_slice(&[0xFFu8; TIME_CODE_PREAMBLE_FIELD_LENGTH]);

        assert_eq!(buffer, [0xFFu8; TIME_CODE_PREAMBLE_FIELD_LENGTH]);
    }
}
