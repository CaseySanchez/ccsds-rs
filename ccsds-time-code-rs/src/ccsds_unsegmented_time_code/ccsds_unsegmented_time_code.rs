pub use crate::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCodeError;
pub use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
pub use crate::ccsds_unsegmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;

use core::unreachable;

use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM;
use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.2 CCSDS Unsegmented Time Code (CUC)
pub struct CcsdsUnsegmentedTimeCode<'a> {
    buffer: &'a [u8],
    time_code_preamble_field_length: usize,
    basic_time_unit_length: usize,
    fractional_time_unit_length: usize,
}

impl<'a> CcsdsUnsegmentedTimeCode<'a> {
    /// CCSDS 301.0-B-4 - 3.2 CCSDS Unsegmented Time Code (CUC)
    pub fn new(buffer: &'a [u8]) -> Result<Self, CcsdsUnsegmentedTimeCodeError> {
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
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.2 CCSDS Unsegmented Time Code (CUC)
    pub fn validate(&self) -> Result<(), CcsdsUnsegmentedTimeCodeError> {
        let time_code_preamble_field = self.time_code_preamble_field();

        if let Err(time_code_preamble_field_error) = time_code_preamble_field.validate() {
            return Err(CcsdsUnsegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error));
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn time_code_preamble_field(&self) -> TimeCodePreambleField<'a> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + self.time_code_preamble_field_length;

        match TimeCodePreambleField::new(&self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn time_specification_field(&self) -> TimeSpecificationField<'a> {
        let time_specification_field_start = self.time_code_preamble_field_length;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationField::new(&self.buffer[time_specification_field_start..time_specification_field_end], self.basic_time_unit_length, self.fractional_time_unit_length) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn into_time_code_preamble_field(self) -> TimeCodePreambleField<'a> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + self.time_code_preamble_field_length;

        match TimeCodePreambleField::new(&self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn into_time_specification_field(self) -> TimeSpecificationField<'a> {
        let time_specification_field_start = self.time_code_preamble_field_length;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationField::new(&self.buffer[time_specification_field_start..time_specification_field_end], self.basic_time_unit_length, self.fractional_time_unit_length) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCodeError;
    use crate::ccsds_unsegmented_time_code::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCode;
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;

    #[test]
    fn reads_time_code_with_one_octet_time_code_preamble_field() {
        let buffer = [0b0001_1110, 0x00, 0x00, 0x00, 0x2A, 0x80, 0x00];

        match CcsdsUnsegmentedTimeCode::new(&buffer) {
            Ok(ccsds_unsegmented_time_code) => {
                assert_eq!(ccsds_unsegmented_time_code.time_specification_field().basic_time_unit(), 42);
                assert_eq!(ccsds_unsegmented_time_code.time_specification_field().fractional_time_unit(), 0x8000);
            },
            Err(ccsds_unsegmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_unsegmented_time_code_error),
        }
    }

    #[test]
    fn reads_time_code_with_two_octet_time_code_preamble_field() {
        let buffer = [0b1001_0000, 0b0010_0100, 0x01, 0x02, 0x03];

        match CcsdsUnsegmentedTimeCode::new(&buffer) {
            Ok(ccsds_unsegmented_time_code) => {
                assert_eq!(ccsds_unsegmented_time_code.time_specification_field().basic_time_unit(), 0x0102);
                assert_eq!(ccsds_unsegmented_time_code.time_specification_field().fractional_time_unit(), 0x03);
            },
            Err(ccsds_unsegmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_unsegmented_time_code_error),
        }
    }

    #[test]
    fn rejects_invalid_time_code() {
        assert_eq!(CcsdsUnsegmentedTimeCode::new(&[]).and_then(|view| view.validate()).err(), Some(CcsdsUnsegmentedTimeCodeError::InvalidLength));
        assert_eq!(CcsdsUnsegmentedTimeCode::new(&[0b1001_0000]).and_then(|view| view.validate()).err(), Some(CcsdsUnsegmentedTimeCodeError::InvalidLength));
        assert_eq!(CcsdsUnsegmentedTimeCode::new(&[0b0100_0000, 0x00]).and_then(|view| view.validate()).err(), Some(CcsdsUnsegmentedTimeCodeError::TimeCodePreambleFieldError(TimeCodePreambleFieldError::InvalidTimeCodeIdentification)));
        assert_eq!(CcsdsUnsegmentedTimeCode::new(&[0b0001_0000, 0x00, 0x00]).and_then(|view| view.validate()).err(), Some(CcsdsUnsegmentedTimeCodeError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0b0001_0101, 0x12, 0x34, 0x56];

        let (octets, time_code_preamble_field, time_specification_field) = match CcsdsUnsegmentedTimeCode::new(&buffer) {
            Ok(ccsds_unsegmented_time_code) => (ccsds_unsegmented_time_code.buffer(), ccsds_unsegmented_time_code.time_code_preamble_field(), ccsds_unsegmented_time_code.time_specification_field()),
            Err(ccsds_unsegmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_unsegmented_time_code_error),
        };

        assert_eq!(octets, &buffer);
        assert_eq!(time_code_preamble_field.buffer(), &[0b0001_0101]);
        assert_eq!(time_specification_field.buffer(), &[0x12, 0x34, 0x56]);
    }

    #[test]
    fn into_subfields_outlive_ccsds_unsegmented_time_code() {
        let buffer = [0b0001_0101, 0x12, 0x34, 0x56];

        let time_code_preamble_field = match CcsdsUnsegmentedTimeCode::new(&buffer) {
            Ok(ccsds_unsegmented_time_code) => ccsds_unsegmented_time_code.into_time_code_preamble_field(),
            Err(ccsds_unsegmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_unsegmented_time_code_error),
        };

        let time_specification_field = match CcsdsUnsegmentedTimeCode::new(&buffer) {
            Ok(ccsds_unsegmented_time_code) => ccsds_unsegmented_time_code.into_time_specification_field(),
            Err(ccsds_unsegmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_unsegmented_time_code_error),
        };

        assert_eq!(time_code_preamble_field.buffer(), &[0b0001_0101]);
        assert_eq!(time_specification_field.buffer(), &[0x12, 0x34, 0x56]);
    }
}
