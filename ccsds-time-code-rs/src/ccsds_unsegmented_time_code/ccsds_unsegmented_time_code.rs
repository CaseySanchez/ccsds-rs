pub use crate::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCodeError;
pub use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
pub use crate::ccsds_unsegmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;

use core::unreachable;

use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM;
use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.2 CCSDS Unsegmented Time Code (CUC)
pub struct CcsdsUnsegmentedTimeCode<'a> {
    pub time_code_preamble_field: TimeCodePreambleField<'a>,
    pub time_specification_field: TimeSpecificationField<'a>,
}

impl<'a> CcsdsUnsegmentedTimeCode<'a> {
    /// CCSDS 301.0-B-4 - 3.2 CCSDS Unsegmented Time Code (CUC)
    pub fn new(buffer: &'a [u8]) -> Result<Self, CcsdsUnsegmentedTimeCodeError> {
        if buffer.is_empty() {
            return Err(CcsdsUnsegmentedTimeCodeError::InvalidLength);
        }

        let mut time_code_preamble_field_extension = 0u8;

        time_code_preamble_field_extension |= (buffer[0] & 0b10000000) >> 7;

        let time_code_preamble_field_end = match TimeCodePreambleFieldExtension::try_from(time_code_preamble_field_extension) {
            Ok(TimeCodePreambleFieldExtension::NotExtended) => TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM,
            Ok(TimeCodePreambleFieldExtension::Extended) => TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM,
            Err(_) => unreachable!(),
        };

        let (time_code_preamble_field_buffer, time_specification_field_buffer) = match buffer.split_at_checked(time_code_preamble_field_end) {
            Some(buffers) => buffers,
            None => return Err(CcsdsUnsegmentedTimeCodeError::InvalidLength),
        };

        let time_code_preamble_field = match TimeCodePreambleField::new(time_code_preamble_field_buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(time_code_preamble_field_error) => return Err(CcsdsUnsegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error)),
        };

        let time_specification_field = match TimeSpecificationField::new(time_specification_field_buffer, time_code_preamble_field.basic_time_unit_length(), time_code_preamble_field.fractional_time_unit_length()) {
            Ok(time_specification_field) => time_specification_field,
            Err(time_specification_field_error) => return Err(CcsdsUnsegmentedTimeCodeError::TimeSpecificationFieldError(time_specification_field_error)),
        };

        Ok(Self {
            time_code_preamble_field,
            time_specification_field,
        })
    }

    /// CCSDS 301.0-B-4 - 3.2 CCSDS Unsegmented Time Code (CUC)
    pub fn validate(&self) -> Result<(), CcsdsUnsegmentedTimeCodeError> {
        if let Err(time_code_preamble_field_error) = self.time_code_preamble_field.validate() {
            return Err(CcsdsUnsegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error));
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCodeError;
    use crate::ccsds_unsegmented_time_code::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCode;
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
    use crate::ccsds_unsegmented_time_code::time_specification_field::TimeSpecificationFieldError;

    #[test]
    fn reads_time_code_with_one_octet_time_code_preamble_field() {
        let buffer = [0b0001_1110, 0x00, 0x00, 0x00, 0x2A, 0x80, 0x00];

        match CcsdsUnsegmentedTimeCode::new(&buffer) {
            Ok(ccsds_unsegmented_time_code) => {
                assert_eq!(ccsds_unsegmented_time_code.time_specification_field.basic_time_unit(), 42);
                assert_eq!(ccsds_unsegmented_time_code.time_specification_field.fractional_time_unit(), 0x8000);
            },
            Err(ccsds_unsegmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_unsegmented_time_code_error),
        }
    }

    #[test]
    fn reads_time_code_with_two_octet_time_code_preamble_field() {
        let buffer = [0b1001_0000, 0b0010_0100, 0x01, 0x02, 0x03];

        match CcsdsUnsegmentedTimeCode::new(&buffer) {
            Ok(ccsds_unsegmented_time_code) => {
                assert_eq!(ccsds_unsegmented_time_code.time_specification_field.basic_time_unit(), 0x0102);
                assert_eq!(ccsds_unsegmented_time_code.time_specification_field.fractional_time_unit(), 0x03);
            },
            Err(ccsds_unsegmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_unsegmented_time_code_error),
        }
    }

    #[test]
    fn rejects_invalid_time_code() {
        assert_eq!(CcsdsUnsegmentedTimeCode::new(&[]).and_then(|view| view.validate()).err(), Some(CcsdsUnsegmentedTimeCodeError::InvalidLength));
        assert_eq!(CcsdsUnsegmentedTimeCode::new(&[0b1001_0000]).and_then(|view| view.validate()).err(), Some(CcsdsUnsegmentedTimeCodeError::InvalidLength));
        assert_eq!(CcsdsUnsegmentedTimeCode::new(&[0b0100_0000, 0x00]).and_then(|view| view.validate()).err(), Some(CcsdsUnsegmentedTimeCodeError::TimeCodePreambleFieldError(TimeCodePreambleFieldError::InvalidTimeCodeIdentification)));
        assert_eq!(CcsdsUnsegmentedTimeCode::new(&[0b0001_0000, 0x00, 0x00]).and_then(|view| view.validate()).err(), Some(CcsdsUnsegmentedTimeCodeError::TimeSpecificationFieldError(TimeSpecificationFieldError::InvalidLength)));
    }
}
