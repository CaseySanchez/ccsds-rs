pub use crate::agency_defined_time_code::AgencyDefinedTimeCodeError;
pub use crate::agency_defined_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
pub use crate::agency_defined_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;
pub use crate::agency_defined_time_code::time_specification_field::time_specification_field::TimeSpecificationField;
pub use crate::agency_defined_time_code::time_specification_field::time_specification_field_mut::TimeSpecificationFieldMut;

use core::unreachable;

use crate::agency_defined_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;

/// CCSDS 301.0-B-4 - 3.6 Agency-Defined Codes
pub struct AgencyDefinedTimeCodeMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> AgencyDefinedTimeCodeMut<'a> {
    /// CCSDS 301.0-B-4 - 3.6 Agency-Defined Codes
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, AgencyDefinedTimeCodeError> {
        let (_, time_specification_field_buffer) = match buffer.split_at_checked(TIME_CODE_PREAMBLE_FIELD_LENGTH) {
            Some(buffers) => buffers,
            None => return Err(AgencyDefinedTimeCodeError::InvalidLength),
        };

        if TimeSpecificationField::new(time_specification_field_buffer).is_err() {
            return Err(AgencyDefinedTimeCodeError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.6 Agency-Defined Codes
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.6 Agency-Defined Codes
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.6 Agency-Defined Codes
    pub fn validate(&self) -> Result<(), AgencyDefinedTimeCodeError> {
        let time_code_preamble_field = self.time_code_preamble_field();

        if let Err(time_code_preamble_field_error) = time_code_preamble_field.validate() {
            return Err(AgencyDefinedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error));
        }

        if self.time_specification_field().buffer().len() != time_code_preamble_field.time_specification_field_length() {
            return Err(AgencyDefinedTimeCodeError::InvalidLength);
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn time_code_preamble_field(&self) -> TimeCodePreambleField<'_> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        match TimeCodePreambleField::new(&self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn time_code_preamble_field_mut(&mut self) -> TimeCodePreambleFieldMut<'_> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        match TimeCodePreambleFieldMut::new(&mut self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.6.1 T-Field
    pub fn time_specification_field(&self) -> TimeSpecificationField<'_> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationField::new(&self.buffer[time_specification_field_start..time_specification_field_end]) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.6.1 T-Field
    pub fn time_specification_field_mut(&mut self) -> TimeSpecificationFieldMut<'_> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationFieldMut::new(&mut self.buffer[time_specification_field_start..time_specification_field_end]) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn into_time_code_preamble_field_mut(self) -> TimeCodePreambleFieldMut<'a> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        let buffer = self.buffer;

        match TimeCodePreambleFieldMut::new(&mut buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.6.1 T-Field
    pub fn into_time_specification_field_mut(self) -> TimeSpecificationFieldMut<'a> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let buffer = self.buffer;

        let time_specification_field_end = buffer.len();

        match TimeSpecificationFieldMut::new(&mut buffer[time_specification_field_start..time_specification_field_end]) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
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
            Ok(mut agency_defined_time_code) => agency_defined_time_code.time_specification_field_mut().buffer_mut()[0] = 0x7F,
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

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0b0110_0000, 0xAB];

        let mut agency_defined_time_code = match AgencyDefinedTimeCodeMut::new(&mut buffer) {
            Ok(agency_defined_time_code) => agency_defined_time_code,
            Err(agency_defined_time_code_error) => panic!("invalid time code: {:?}", agency_defined_time_code_error),
        };

        assert_eq!(agency_defined_time_code.buffer(), &[0b0110_0000, 0xAB]);
        assert_eq!(agency_defined_time_code.time_code_preamble_field_mut().buffer_mut(), &[0b0110_0000]);
        assert_eq!(agency_defined_time_code.time_specification_field().buffer(), &[0xAB]);

        agency_defined_time_code.buffer_mut()[0] = 0b0000_0000;

        assert!(agency_defined_time_code.validate().is_err());
        assert_eq!(agency_defined_time_code.time_code_preamble_field().buffer(), &[0b0000_0000]);
        assert_eq!(agency_defined_time_code.time_specification_field().buffer(), &[0xAB]);
    }

    #[test]
    fn into_subfields_outlive_agency_defined_time_code_mut() {
        let mut buffer = [0b0110_0000, 0xAB];

        let mut time_specification_field = match AgencyDefinedTimeCodeMut::new(&mut buffer) {
            Ok(agency_defined_time_code) => agency_defined_time_code.into_time_specification_field_mut(),
            Err(agency_defined_time_code_error) => panic!("invalid time code: {:?}", agency_defined_time_code_error),
        };

        time_specification_field.buffer_mut().copy_from_slice(&[0x7F]);

        assert_eq!(buffer, [0b0110_0000, 0x7F]);

        let mut time_code_preamble_field = match AgencyDefinedTimeCodeMut::new(&mut buffer) {
            Ok(agency_defined_time_code) => agency_defined_time_code.into_time_code_preamble_field_mut(),
            Err(agency_defined_time_code_error) => panic!("invalid time code: {:?}", agency_defined_time_code_error),
        };

        time_code_preamble_field.buffer_mut().copy_from_slice(&[0b0000_0000]);

        assert_eq!(buffer, [0b0000_0000, 0x7F]);
    }
}
