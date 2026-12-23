pub use crate::ccsds_day_segmented_time_code::CcsdsDaySegmentedTimeCodeError;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
pub use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;

use core::unreachable;

use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfDaySegment;
use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfSubmillisecondSegment;
use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;
use crate::ccsds_day_segmented_time_code::time_specification_field::TimeSpecificationFieldError;

/// CCSDS 301.0-B-4 - 3.3 CCSDS Day Segmented Time Code (CDS)
pub struct CcsdsDaySegmentedTimeCode<'a> {
    buffer: &'a [u8],
    length_of_day_segment: LengthOfDaySegment,
    length_of_submillisecond_segment: LengthOfSubmillisecondSegment,
}

impl<'a> CcsdsDaySegmentedTimeCode<'a> {
    /// CCSDS 301.0-B-4 - 3.3 CCSDS Day Segmented Time Code (CDS)
    pub fn new(buffer: &'a [u8]) -> Result<Self, CcsdsDaySegmentedTimeCodeError> {
        let (time_code_preamble_field_buffer, time_specification_field_buffer) = match buffer.split_at_checked(TIME_CODE_PREAMBLE_FIELD_LENGTH) {
            Some(buffers) => buffers,
            None => return Err(CcsdsDaySegmentedTimeCodeError::InvalidLength),
        };

        let time_code_preamble_field = match TimeCodePreambleField::new(time_code_preamble_field_buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        };

        let length_of_day_segment = time_code_preamble_field.length_of_day_segment();
        let length_of_submillisecond_segment = time_code_preamble_field.length_of_submillisecond_segment();

        if let Err(time_specification_field_error) = TimeSpecificationField::new(time_specification_field_buffer, length_of_day_segment, length_of_submillisecond_segment) {
            return Err(match time_specification_field_error {
                TimeSpecificationFieldError::InvalidLength => CcsdsDaySegmentedTimeCodeError::InvalidLength,
                _ => CcsdsDaySegmentedTimeCodeError::TimeSpecificationFieldError(time_specification_field_error),
            });
        }

        Ok(Self {
            buffer,
            length_of_day_segment,
            length_of_submillisecond_segment,
        })
    }

    /// CCSDS 301.0-B-4 - 3.3 CCSDS Day Segmented Time Code (CDS)
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.3 CCSDS Day Segmented Time Code (CDS)
    pub fn validate(&self) -> Result<(), CcsdsDaySegmentedTimeCodeError> {
        let time_code_preamble_field = self.time_code_preamble_field();

        if let Err(time_code_preamble_field_error) = time_code_preamble_field.validate() {
            return Err(CcsdsDaySegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error));
        }

        if let Err(time_specification_field_error) = self.time_specification_field().validate() {
            return Err(CcsdsDaySegmentedTimeCodeError::TimeSpecificationFieldError(time_specification_field_error));
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn time_code_preamble_field(&self) -> TimeCodePreambleField<'a> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        match TimeCodePreambleField::new(&self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn time_specification_field(&self) -> TimeSpecificationField<'a> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationField::new(&self.buffer[time_specification_field_start..time_specification_field_end], self.length_of_day_segment, self.length_of_submillisecond_segment) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn into_time_code_preamble_field(self) -> TimeCodePreambleField<'a> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        match TimeCodePreambleField::new(&self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn into_time_specification_field(self) -> TimeSpecificationField<'a> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationField::new(&self.buffer[time_specification_field_start..time_specification_field_end], self.length_of_day_segment, self.length_of_submillisecond_segment) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_day_segmented_time_code::CcsdsDaySegmentedTimeCodeError;
    use crate::ccsds_day_segmented_time_code::ccsds_day_segmented_time_code::CcsdsDaySegmentedTimeCode;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;

    #[test]
    fn reads_time_code() {
        let buffer = [0b0100_0001, 0x00, 0x02, 0x00, 0x00, 0x03, 0xE8, 0x00, 0x07];

        match CcsdsDaySegmentedTimeCode::new(&buffer) {
            Ok(ccsds_day_segmented_time_code) => {
                assert_eq!(ccsds_day_segmented_time_code.time_specification_field().day(), 2);
                assert_eq!(ccsds_day_segmented_time_code.time_specification_field().millisecond_of_day(), 1000);
                assert_eq!(ccsds_day_segmented_time_code.time_specification_field().submillisecond_of_millisecond(), Some(7));
            },
            Err(ccsds_day_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_day_segmented_time_code_error),
        }
    }

    #[test]
    fn rejects_invalid_time_code() {
        assert_eq!(CcsdsDaySegmentedTimeCode::new(&[]).and_then(|view| view.validate()).err(), Some(CcsdsDaySegmentedTimeCodeError::InvalidLength));
        assert_eq!(CcsdsDaySegmentedTimeCode::new(&[0b0101_0000, 0, 0, 0, 0, 0, 0]).and_then(|view| view.validate()).err(), Some(CcsdsDaySegmentedTimeCodeError::TimeCodePreambleFieldError(TimeCodePreambleFieldError::InvalidTimeCodeIdentification)));
        assert_eq!(CcsdsDaySegmentedTimeCode::new(&[0b0100_0000, 0, 0, 0, 0, 0]).and_then(|view| view.validate()).err(), Some(CcsdsDaySegmentedTimeCodeError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0b0100_0000, 0, 0, 0, 0, 0, 0];

        let (octets, time_code_preamble_field, time_specification_field) = match CcsdsDaySegmentedTimeCode::new(&buffer) {
            Ok(ccsds_day_segmented_time_code) => (ccsds_day_segmented_time_code.buffer(), ccsds_day_segmented_time_code.time_code_preamble_field(), ccsds_day_segmented_time_code.time_specification_field()),
            Err(ccsds_day_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_day_segmented_time_code_error),
        };

        assert_eq!(octets, &buffer);
        assert_eq!(time_code_preamble_field.buffer(), &[0b0100_0000]);
        assert_eq!(time_specification_field.buffer(), &[0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn into_subfields_outlive_ccsds_day_segmented_time_code() {
        let buffer = [0b0100_0000, 0, 0, 0, 0, 0, 0];

        let time_code_preamble_field = match CcsdsDaySegmentedTimeCode::new(&buffer) {
            Ok(ccsds_day_segmented_time_code) => ccsds_day_segmented_time_code.into_time_code_preamble_field(),
            Err(ccsds_day_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_day_segmented_time_code_error),
        };

        let time_specification_field = match CcsdsDaySegmentedTimeCode::new(&buffer) {
            Ok(ccsds_day_segmented_time_code) => ccsds_day_segmented_time_code.into_time_specification_field(),
            Err(ccsds_day_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_day_segmented_time_code_error),
        };

        assert_eq!(time_code_preamble_field.buffer(), &[0b0100_0000]);
        assert_eq!(time_specification_field.buffer(), &[0, 0, 0, 0, 0, 0]);
    }
}
