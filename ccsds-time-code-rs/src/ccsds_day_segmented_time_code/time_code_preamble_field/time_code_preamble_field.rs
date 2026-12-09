use core::unreachable;

use crate::ccsds_day_segmented_time_code::time_code_preamble_field::validate_time_code_preamble_field;
use crate::time_code_field::time_code_preamble_field::time_code_preamble_field_octet;

pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::EpochIdentification;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfDaySegment;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfSubmillisecondSegment;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
pub use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.3.2 P-Field
pub struct TimeCodePreambleField<'a> {
    pub buffer: &'a [u8],
}

impl<'a> TimeCodePreambleField<'a> {
    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn new(buffer: &'a [u8]) -> Result<Self, TimeCodePreambleFieldError> {
        if let Err(time_code_preamble_field_error) = validate_time_code_preamble_field(buffer) {
            return Err(time_code_preamble_field_error);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn time_code_preamble_field_extension(&self) -> TimeCodePreambleFieldExtension {
        time_code_preamble_field_octet(self.buffer, 0).time_code_preamble_field_extension()
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn time_code_identification(&self) -> TimeCodeIdentification {
        time_code_preamble_field_octet(self.buffer, 0).time_code_identification()
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn epoch_identification(&self) -> EpochIdentification {
        let epoch_identification = (self.buffer[0] & 0b00001000) >> 3;

        match EpochIdentification::try_from(epoch_identification) {
            Ok(epoch_identification) => epoch_identification,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn length_of_day_segment(&self) -> LengthOfDaySegment {
        let length_of_day_segment = (self.buffer[0] & 0b00000100) >> 2;

        match LengthOfDaySegment::try_from(length_of_day_segment) {
            Ok(length_of_day_segment) => length_of_day_segment,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn length_of_submillisecond_segment(&self) -> LengthOfSubmillisecondSegment {
        let length_of_submillisecond_segment = self.buffer[0] & 0b00000011;

        match LengthOfSubmillisecondSegment::try_from(length_of_submillisecond_segment) {
            Ok(length_of_submillisecond_segment) => length_of_submillisecond_segment,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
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
        assert_eq!(TimeCodePreambleField::new(&[]).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleField::new(&[0b1100_0000]).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension));
        assert_eq!(TimeCodePreambleField::new(&[0b0101_0000]).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodeIdentification));
        assert_eq!(TimeCodePreambleField::new(&[0b0100_0011]).err(), Some(TimeCodePreambleFieldError::InvalidLengthOfSubmillisecondSegment));
    }
}
