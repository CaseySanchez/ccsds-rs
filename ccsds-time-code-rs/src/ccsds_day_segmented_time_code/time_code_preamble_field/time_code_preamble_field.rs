use core::unreachable;

use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;

pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::EpochIdentification;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfDaySegment;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfSubmillisecondSegment;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
pub use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.3.2 P-Field
pub struct TimeCodePreambleField<'a> {
    buffer: &'a [u8],
}

impl<'a> TimeCodePreambleField<'a> {
    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn new(buffer: &'a [u8]) -> Result<Self, TimeCodePreambleFieldError> {
        if buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH {
            return Err(TimeCodePreambleFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field::EpochIdentification;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field::LengthOfDaySegment;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field::LengthOfSubmillisecondSegment;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodeIdentification;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;

    #[test]
    fn reads_each_field() {
        match TimeCodePreambleField::new(&[0b0100_1110]) {
            Ok(time_code_preamble_field) => {
                assert_eq!(time_code_preamble_field.time_code_identification(), TimeCodeIdentification::CcsdsDaySegmentedTimeCode);
                assert_eq!(time_code_preamble_field.epoch_identification(), EpochIdentification::AgencyDefinedEpoch);
                assert_eq!(time_code_preamble_field.length_of_day_segment(), LengthOfDaySegment::TwentyFourBit);
                assert_eq!(time_code_preamble_field.length_of_submillisecond_segment(), LengthOfSubmillisecondSegment::ThirtyTwoBit);
            },
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        }
    }

    #[test]
    fn rejects_invalid_time_code_preamble_field() {
        assert_eq!(TimeCodePreambleField::new(&[]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleField::new(&[0b1100_0000]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension));
        assert_eq!(TimeCodePreambleField::new(&[0b0101_0000]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodeIdentification));
        assert_eq!(TimeCodePreambleField::new(&[0b0100_0011]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidLengthOfSubmillisecondSegment));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; TIME_CODE_PREAMBLE_FIELD_LENGTH];

        let octets = match TimeCodePreambleField::new(&buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field.buffer(),
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_time_code_preamble_field() {
        let buffer = [0xFFu8; TIME_CODE_PREAMBLE_FIELD_LENGTH];

        let octets = match TimeCodePreambleField::new(&buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field.into_buffer(),
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        };

        assert_eq!(octets, &buffer);
    }
}
