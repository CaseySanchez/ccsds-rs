pub use crate::ccsds_day_segmented_time_code::CcsdsDaySegmentedTimeCodeError;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;
pub use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;
pub use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field_mut::TimeSpecificationFieldMut;

use core::unreachable;

use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfDaySegment;
use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfSubmillisecondSegment;
use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;
use crate::ccsds_day_segmented_time_code::time_specification_field::TimeSpecificationFieldError;

/// CCSDS 301.0-B-4 - 3.3 CCSDS Day Segmented Time Code (CDS)
pub struct CcsdsDaySegmentedTimeCodeMut<'a> {
    buffer: &'a mut [u8],
    length_of_day_segment: LengthOfDaySegment,
    length_of_submillisecond_segment: LengthOfSubmillisecondSegment,
}

impl<'a> CcsdsDaySegmentedTimeCodeMut<'a> {
    /// CCSDS 301.0-B-4 - 3.3 CCSDS Day Segmented Time Code (CDS)
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, CcsdsDaySegmentedTimeCodeError> {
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
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.3 CCSDS Day Segmented Time Code (CDS)
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.3 CCSDS Day Segmented Time Code (CDS)
    pub fn validate(&self) -> Result<(), CcsdsDaySegmentedTimeCodeError> {
        let time_code_preamble_field = self.time_code_preamble_field();

        if let Err(time_code_preamble_field_error) = time_code_preamble_field.validate() {
            return Err(CcsdsDaySegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error));
        }

        if time_code_preamble_field.length_of_day_segment() != self.length_of_day_segment || time_code_preamble_field.length_of_submillisecond_segment() != self.length_of_submillisecond_segment {
            return Err(CcsdsDaySegmentedTimeCodeError::InvalidLength);
        }

        if let Err(time_specification_field_error) = self.time_specification_field().validate() {
            return Err(CcsdsDaySegmentedTimeCodeError::TimeSpecificationFieldError(time_specification_field_error));
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn time_code_preamble_field(&self) -> TimeCodePreambleField<'_> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        match TimeCodePreambleField::new(&self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn time_code_preamble_field_mut(&mut self) -> TimeCodePreambleFieldMut<'_> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        match TimeCodePreambleFieldMut::new(&mut self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn time_specification_field(&self) -> TimeSpecificationField<'_> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationField::new(&self.buffer[time_specification_field_start..time_specification_field_end], self.length_of_day_segment, self.length_of_submillisecond_segment) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn time_specification_field_mut(&mut self) -> TimeSpecificationFieldMut<'_> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationFieldMut::new(&mut self.buffer[time_specification_field_start..time_specification_field_end], self.length_of_day_segment, self.length_of_submillisecond_segment) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    pub fn into_time_code_preamble_field_mut(self) -> TimeCodePreambleFieldMut<'a> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        let buffer = self.buffer;

        match TimeCodePreambleFieldMut::new(&mut buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn into_time_specification_field_mut(self) -> TimeSpecificationFieldMut<'a> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let buffer = self.buffer;

        let time_specification_field_end = buffer.len();

        match TimeSpecificationFieldMut::new(&mut buffer[time_specification_field_start..time_specification_field_end], self.length_of_day_segment, self.length_of_submillisecond_segment) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_day_segmented_time_code::CcsdsDaySegmentedTimeCodeError;
    use crate::ccsds_day_segmented_time_code::ccsds_day_segmented_time_code_mut::CcsdsDaySegmentedTimeCodeMut;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;

    #[test]
    fn writes_time_specification_field_in_place() {
        let mut buffer = [0b0100_0000, 0, 0, 0, 0, 0, 0];

        match CcsdsDaySegmentedTimeCodeMut::new(&mut buffer) {
            Ok(mut ccsds_day_segmented_time_code) => {
                assert_eq!(ccsds_day_segmented_time_code.time_specification_field_mut().set_day(21_915), Ok(()));
                assert_eq!(ccsds_day_segmented_time_code.time_specification_field_mut().set_millisecond_of_day(1), Ok(()));
            },
            Err(ccsds_day_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_day_segmented_time_code_error),
        }

        assert_eq!(buffer, [0b0100_0000, 0x55, 0x9B, 0x00, 0x00, 0x00, 0x01]);
    }

    #[test]
    fn rejects_invalid_time_code() {
        assert_eq!(CcsdsDaySegmentedTimeCodeMut::new(&mut []).err(), Some(CcsdsDaySegmentedTimeCodeError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_time_code_through_mutable_view() {
        assert_eq!(CcsdsDaySegmentedTimeCodeMut::new(&mut []).and_then(|view| view.validate()).err(), Some(CcsdsDaySegmentedTimeCodeError::InvalidLength));
        assert_eq!(CcsdsDaySegmentedTimeCodeMut::new(&mut [0b0101_0000, 0, 0, 0, 0, 0, 0]).and_then(|view| view.validate()).err(), Some(CcsdsDaySegmentedTimeCodeError::TimeCodePreambleFieldError(TimeCodePreambleFieldError::InvalidTimeCodeIdentification)));
        assert_eq!(CcsdsDaySegmentedTimeCodeMut::new(&mut [0b0100_0000, 0, 0, 0, 0, 0]).and_then(|view| view.validate()).err(), Some(CcsdsDaySegmentedTimeCodeError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0b0100_0000, 0, 0, 0, 0, 0, 0];

        let mut ccsds_day_segmented_time_code = match CcsdsDaySegmentedTimeCodeMut::new(&mut buffer) {
            Ok(ccsds_day_segmented_time_code) => ccsds_day_segmented_time_code,
            Err(ccsds_day_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_day_segmented_time_code_error),
        };

        assert_eq!(ccsds_day_segmented_time_code.buffer(), &[0b0100_0000, 0, 0, 0, 0, 0, 0]);
        assert_eq!(ccsds_day_segmented_time_code.time_code_preamble_field_mut().buffer_mut(), &[0b0100_0000]);
        assert_eq!(ccsds_day_segmented_time_code.time_specification_field().buffer(), &[0, 0, 0, 0, 0, 0]);

        ccsds_day_segmented_time_code.buffer_mut()[0] = 0b0000_0000;

        assert!(ccsds_day_segmented_time_code.validate().is_err());
        assert_eq!(ccsds_day_segmented_time_code.time_code_preamble_field().buffer(), &[0b0000_0000]);
        assert_eq!(ccsds_day_segmented_time_code.time_specification_field().buffer(), &[0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn into_subfields_outlive_ccsds_day_segmented_time_code_mut() {
        let mut buffer = [0b0100_0000, 0, 0, 0, 0, 0, 0];

        let mut time_specification_field = match CcsdsDaySegmentedTimeCodeMut::new(&mut buffer) {
            Ok(ccsds_day_segmented_time_code) => ccsds_day_segmented_time_code.into_time_specification_field_mut(),
            Err(ccsds_day_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_day_segmented_time_code_error),
        };

        time_specification_field.buffer_mut().copy_from_slice(&[0x00, 0x01, 0x05, 0x26, 0x5F, 0xE7]);

        assert_eq!(buffer, [0b0100_0000, 0x00, 0x01, 0x05, 0x26, 0x5F, 0xE7]);

        let mut time_code_preamble_field = match CcsdsDaySegmentedTimeCodeMut::new(&mut buffer) {
            Ok(ccsds_day_segmented_time_code) => ccsds_day_segmented_time_code.into_time_code_preamble_field_mut(),
            Err(ccsds_day_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_day_segmented_time_code_error),
        };

        time_code_preamble_field.buffer_mut().copy_from_slice(&[0b0000_0000]);

        assert_eq!(buffer, [0b0000_0000, 0x00, 0x01, 0x05, 0x26, 0x5F, 0xE7]);
    }
}
