pub use crate::agency_defined_time_code::AgencyDefinedTimeCodeError;
pub use crate::agency_defined_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;
pub use crate::agency_defined_time_code::time_specification_field::time_specification_field_mut::TimeSpecificationFieldMut;

use crate::agency_defined_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;

/// CCSDS 301.0-B-4 - 3.6 Agency-Defined Codes
pub struct AgencyDefinedTimeCodeMut<'a> {
    pub time_code_preamble_field: TimeCodePreambleFieldMut<'a>,
    pub time_specification_field: TimeSpecificationFieldMut<'a>,
}

impl<'a> AgencyDefinedTimeCodeMut<'a> {
    /// CCSDS 301.0-B-4 - 3.6 Agency-Defined Codes
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, AgencyDefinedTimeCodeError> {
        let (time_code_preamble_field_buffer, time_specification_field_buffer) = match buffer.split_at_mut_checked(TIME_CODE_PREAMBLE_FIELD_LENGTH) {
            Some(buffers) => buffers,
            None => return Err(AgencyDefinedTimeCodeError::InvalidLength),
        };

        let time_code_preamble_field = match TimeCodePreambleFieldMut::new(time_code_preamble_field_buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(time_code_preamble_field_error) => return Err(AgencyDefinedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error)),
        };

        let time_specification_field = match TimeSpecificationFieldMut::new(time_specification_field_buffer) {
            Ok(time_specification_field) => time_specification_field,
            Err(time_specification_field_error) => return Err(AgencyDefinedTimeCodeError::TimeSpecificationFieldError(time_specification_field_error)),
        };

        Ok(Self {
            time_code_preamble_field,
            time_specification_field,
        })
    }

    /// CCSDS 301.0-B-4 - 3.6 Agency-Defined Codes
    pub fn validate(&self) -> Result<(), AgencyDefinedTimeCodeError> {
        if let Err(time_code_preamble_field_error) = self.time_code_preamble_field.validate() {
            return Err(AgencyDefinedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error));
        }

        if self.time_specification_field.buffer.len() != self.time_code_preamble_field.time_specification_field_length() {
            return Err(AgencyDefinedTimeCodeError::InvalidLength);
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::agency_defined_time_code::AgencyDefinedTimeCodeError;
    use crate::agency_defined_time_code::agency_defined_time_code_mut::AgencyDefinedTimeCodeMut;
    use crate::agency_defined_time_code::time_code_preamble_field::TimeCodePreambleFieldError;

    #[test]
    fn writes_time_specification_field_in_place() {
        let mut buffer = [0b0110_0000, 0x00];

        match AgencyDefinedTimeCodeMut::new(&mut buffer) {
            Ok(agency_defined_time_code) => agency_defined_time_code.time_specification_field.buffer[0] = 0x7F,
            Err(agency_defined_time_code_error) => panic!("invalid time code: {:?}", agency_defined_time_code_error),
        }

        assert_eq!(buffer, [0b0110_0000, 0x7F]);
    }

    #[test]
    fn rejects_invalid_time_code() {
        assert_eq!(AgencyDefinedTimeCodeMut::new(&mut []).err(), Some(AgencyDefinedTimeCodeError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_time_code_through_mutable_view() {
        assert_eq!(AgencyDefinedTimeCodeMut::new(&mut []).and_then(|view| view.validate()).err(), Some(AgencyDefinedTimeCodeError::InvalidLength));
        assert_eq!(AgencyDefinedTimeCodeMut::new(&mut [0b0110_0001, 0xAB]).and_then(|view| view.validate()).err(), Some(AgencyDefinedTimeCodeError::InvalidLength));
        assert_eq!(AgencyDefinedTimeCodeMut::new(&mut [0b0100_0000, 0xAB]).and_then(|view| view.validate()).err(), Some(AgencyDefinedTimeCodeError::TimeCodePreambleFieldError(TimeCodePreambleFieldError::InvalidTimeCodeIdentification)));
    }
}
