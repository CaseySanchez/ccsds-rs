pub use crate::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCodeError;
pub use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
pub use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;
pub use crate::ccsds_unsegmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;
pub use crate::ccsds_unsegmented_time_code::time_specification_field::time_specification_field_mut::TimeSpecificationFieldMut;

use core::unreachable;

use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM;
use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.2 CCSDS Unsegmented Time Code (CUC)
pub struct CcsdsUnsegmentedTimeCodeMut<'a> {
    buffer: &'a mut [u8],
    time_code_preamble_field_length: usize,
    basic_time_unit_length: usize,
    fractional_time_unit_length: usize,
}

impl<'a> CcsdsUnsegmentedTimeCodeMut<'a> {
    /// CCSDS 301.0-B-4 - 3.2 CCSDS Unsegmented Time Code (CUC)
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, CcsdsUnsegmentedTimeCodeError> {
        if buffer.is_empty() {
            return Err(CcsdsUnsegmentedTimeCodeError::InvalidLength);
        }

        let mut time_code_preamble_field_extension = 0u8;

        time_code_preamble_field_extension |= (buffer[0] & 0b10000000) >> 7;

        let time_code_preamble_field_length = match TimeCodePreambleFieldExtension::try_from(time_code_preamble_field_extension) {
            Ok(TimeCodePreambleFieldExtension::NotExtended) => TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM,
            Ok(TimeCodePreambleFieldExtension::Extended) => TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM,
            Err(_) => unreachable!(),
        };

        let (time_code_preamble_field_buffer, time_specification_field_buffer) = match buffer.split_at_checked(time_code_preamble_field_length) {
            Some(buffers) => buffers,
            None => return Err(CcsdsUnsegmentedTimeCodeError::InvalidLength),
        };

        let time_code_preamble_field = match TimeCodePreambleField::new(time_code_preamble_field_buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        };

        let basic_time_unit_length = time_code_preamble_field.basic_time_unit_length();
        let fractional_time_unit_length = time_code_preamble_field.fractional_time_unit_length();

        if TimeSpecificationField::new(time_specification_field_buffer, basic_time_unit_length, fractional_time_unit_length).is_err() {
            return Err(CcsdsUnsegmentedTimeCodeError::InvalidLength);
        }

        Ok(Self {
            buffer,
            time_code_preamble_field_length,
            basic_time_unit_length,
            fractional_time_unit_length,
        })
    }

    /// CCSDS 301.0-B-4 - 3.2 CCSDS Unsegmented Time Code (CUC)
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.2 CCSDS Unsegmented Time Code (CUC)
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.2 CCSDS Unsegmented Time Code (CUC)
    pub fn validate(&self) -> Result<(), CcsdsUnsegmentedTimeCodeError> {
        let time_code_preamble_field = self.time_code_preamble_field();

        if let Err(time_code_preamble_field_error) = time_code_preamble_field.validate() {
            return Err(CcsdsUnsegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error));
        }

        if time_code_preamble_field.basic_time_unit_length() != self.basic_time_unit_length || time_code_preamble_field.fractional_time_unit_length() != self.fractional_time_unit_length {
            return Err(CcsdsUnsegmentedTimeCodeError::InvalidLength);
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn time_code_preamble_field(&self) -> TimeCodePreambleField<'_> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + self.time_code_preamble_field_length;

        match TimeCodePreambleField::new(&self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn time_code_preamble_field_mut(&mut self) -> TimeCodePreambleFieldMut<'_> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + self.time_code_preamble_field_length;

        match TimeCodePreambleFieldMut::new(&mut self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn time_specification_field(&self) -> TimeSpecificationField<'_> {
        let time_specification_field_start = self.time_code_preamble_field_length;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationField::new(&self.buffer[time_specification_field_start..time_specification_field_end], self.basic_time_unit_length, self.fractional_time_unit_length) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn time_specification_field_mut(&mut self) -> TimeSpecificationFieldMut<'_> {
        let time_specification_field_start = self.time_code_preamble_field_length;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationFieldMut::new(&mut self.buffer[time_specification_field_start..time_specification_field_end], self.basic_time_unit_length, self.fractional_time_unit_length) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn into_time_code_preamble_field_mut(self) -> TimeCodePreambleFieldMut<'a> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + self.time_code_preamble_field_length;

        let buffer = self.buffer;

        match TimeCodePreambleFieldMut::new(&mut buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn into_time_specification_field_mut(self) -> TimeSpecificationFieldMut<'a> {
        let time_specification_field_start = self.time_code_preamble_field_length;
        let buffer = self.buffer;

        let time_specification_field_end = buffer.len();

        match TimeSpecificationFieldMut::new(&mut buffer[time_specification_field_start..time_specification_field_end], self.basic_time_unit_length, self.fractional_time_unit_length) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCodeError;
    use crate::ccsds_unsegmented_time_code::ccsds_unsegmented_time_code_mut::CcsdsUnsegmentedTimeCodeMut;
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;

    #[test]
    fn writes_time_specification_field_in_place() {
        let mut buffer = [0b0001_0101, 0x00, 0x00, 0x00];

        match CcsdsUnsegmentedTimeCodeMut::new(&mut buffer) {
            Ok(mut ccsds_unsegmented_time_code) => {
                assert_eq!(ccsds_unsegmented_time_code.time_specification_field_mut().set_basic_time_unit(0x1234), Ok(()));
                assert_eq!(ccsds_unsegmented_time_code.time_specification_field_mut().set_fractional_time_unit(0x56), Ok(()));
            },
            Err(ccsds_unsegmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_unsegmented_time_code_error),
        }

        assert_eq!(buffer, [0b0001_0101, 0x12, 0x34, 0x56]);
    }

    #[test]
    fn rejects_invalid_time_code() {
        assert_eq!(CcsdsUnsegmentedTimeCodeMut::new(&mut []).err(), Some(CcsdsUnsegmentedTimeCodeError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_time_code_through_mutable_view() {
        assert_eq!(CcsdsUnsegmentedTimeCodeMut::new(&mut []).and_then(|view| view.validate()).err(), Some(CcsdsUnsegmentedTimeCodeError::InvalidLength));
        assert_eq!(CcsdsUnsegmentedTimeCodeMut::new(&mut [0b1001_0000]).and_then(|view| view.validate()).err(), Some(CcsdsUnsegmentedTimeCodeError::InvalidLength));
        assert_eq!(CcsdsUnsegmentedTimeCodeMut::new(&mut [0b0100_0000, 0x00]).and_then(|view| view.validate()).err(), Some(CcsdsUnsegmentedTimeCodeError::TimeCodePreambleFieldError(TimeCodePreambleFieldError::InvalidTimeCodeIdentification)));
        assert_eq!(CcsdsUnsegmentedTimeCodeMut::new(&mut [0b0001_0000, 0x00, 0x00]).and_then(|view| view.validate()).err(), Some(CcsdsUnsegmentedTimeCodeError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0b0001_0101, 0x12, 0x34, 0x56];

        let mut ccsds_unsegmented_time_code = match CcsdsUnsegmentedTimeCodeMut::new(&mut buffer) {
            Ok(ccsds_unsegmented_time_code) => ccsds_unsegmented_time_code,
            Err(ccsds_unsegmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_unsegmented_time_code_error),
        };

        assert_eq!(ccsds_unsegmented_time_code.buffer(), &[0b0001_0101, 0x12, 0x34, 0x56]);
        assert_eq!(ccsds_unsegmented_time_code.time_code_preamble_field_mut().buffer_mut(), &[0b0001_0101]);
        assert_eq!(ccsds_unsegmented_time_code.time_specification_field().buffer(), &[0x12, 0x34, 0x56]);

        ccsds_unsegmented_time_code.buffer_mut()[0] = 0b0000_0000;

        assert!(ccsds_unsegmented_time_code.validate().is_err());
        assert_eq!(ccsds_unsegmented_time_code.time_code_preamble_field().buffer(), &[0b0000_0000]);
        assert_eq!(ccsds_unsegmented_time_code.time_specification_field().buffer(), &[0x12, 0x34, 0x56]);
    }

    #[test]
    fn into_subfields_outlive_ccsds_unsegmented_time_code_mut() {
        let mut buffer = [0b0001_0101, 0x12, 0x34, 0x56];

        let mut time_specification_field = match CcsdsUnsegmentedTimeCodeMut::new(&mut buffer) {
            Ok(ccsds_unsegmented_time_code) => ccsds_unsegmented_time_code.into_time_specification_field_mut(),
            Err(ccsds_unsegmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_unsegmented_time_code_error),
        };

        time_specification_field.buffer_mut().copy_from_slice(&[0x65, 0x43, 0x21]);

        assert_eq!(buffer, [0b0001_0101, 0x65, 0x43, 0x21]);

        let mut time_code_preamble_field = match CcsdsUnsegmentedTimeCodeMut::new(&mut buffer) {
            Ok(ccsds_unsegmented_time_code) => ccsds_unsegmented_time_code.into_time_code_preamble_field_mut(),
            Err(ccsds_unsegmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_unsegmented_time_code_error),
        };

        time_code_preamble_field.buffer_mut().copy_from_slice(&[0b0000_0000]);

        assert_eq!(buffer, [0b0000_0000, 0x65, 0x43, 0x21]);
    }
}
