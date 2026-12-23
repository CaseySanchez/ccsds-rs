pub use crate::agency_defined_time_code::AgencyDefinedTimeCodeError;
pub use crate::agency_defined_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
pub use crate::agency_defined_time_code::time_specification_field::time_specification_field::TimeSpecificationField;

use core::unreachable;

use crate::agency_defined_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;

/// CCSDS 301.0-B-4 - 3.6 Agency-Defined Codes
pub struct AgencyDefinedTimeCode<'a> {
    buffer: &'a [u8],
}

impl<'a> AgencyDefinedTimeCode<'a> {
    /// CCSDS 301.0-B-4 - 3.6 Agency-Defined Codes
    pub fn new(buffer: &'a [u8]) -> Result<Self, AgencyDefinedTimeCodeError> {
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
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn time_code_preamble_field(&self) -> TimeCodePreambleField<'a> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        match TimeCodePreambleField::new(&self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.6.1 T-Field
    pub fn time_specification_field(&self) -> TimeSpecificationField<'a> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationField::new(&self.buffer[time_specification_field_start..time_specification_field_end]) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn into_time_code_preamble_field(self) -> TimeCodePreambleField<'a> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        match TimeCodePreambleField::new(&self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.6.1 T-Field
    pub fn into_time_specification_field(self) -> TimeSpecificationField<'a> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationField::new(&self.buffer[time_specification_field_start..time_specification_field_end]) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::agency_defined_time_code::AgencyDefinedTimeCodeError;
    use crate::agency_defined_time_code::agency_defined_time_code::AgencyDefinedTimeCode;
    use crate::agency_defined_time_code::time_code_preamble_field::TimeCodePreambleFieldError;

    #[test]
    fn reads_time_code() {
        let buffer = [0b0110_0001, 0xAB, 0xCD];

        match AgencyDefinedTimeCode::new(&buffer) {
            Ok(agency_defined_time_code) => assert_eq!(agency_defined_time_code.time_specification_field().buffer(), &[0xAB, 0xCD]),
            Err(agency_defined_time_code_error) => panic!("invalid time code: {:?}", agency_defined_time_code_error),
        }
    }

    #[test]
    fn rejects_invalid_time_code() {
        assert_eq!(AgencyDefinedTimeCode::new(&[]).and_then(|view| view.validate()).err(), Some(AgencyDefinedTimeCodeError::InvalidLength));
        assert_eq!(AgencyDefinedTimeCode::new(&[0b0110_0001, 0xAB]).and_then(|view| view.validate()).err(), Some(AgencyDefinedTimeCodeError::InvalidLength));
        assert_eq!(AgencyDefinedTimeCode::new(&[0b0100_0000, 0xAB]).and_then(|view| view.validate()).err(), Some(AgencyDefinedTimeCodeError::TimeCodePreambleFieldError(TimeCodePreambleFieldError::InvalidTimeCodeIdentification)));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0b0110_0000, 0xAB];

        let (octets, time_code_preamble_field, time_specification_field) = match AgencyDefinedTimeCode::new(&buffer) {
            Ok(agency_defined_time_code) => (agency_defined_time_code.buffer(), agency_defined_time_code.time_code_preamble_field(), agency_defined_time_code.time_specification_field()),
            Err(agency_defined_time_code_error) => panic!("invalid time code: {:?}", agency_defined_time_code_error),
        };

        assert_eq!(octets, &buffer);
        assert_eq!(time_code_preamble_field.buffer(), &[0b0110_0000]);
        assert_eq!(time_specification_field.buffer(), &[0xAB]);
    }

    #[test]
    fn into_subfields_outlive_agency_defined_time_code() {
        let buffer = [0b0110_0000, 0xAB];

        let time_code_preamble_field = match AgencyDefinedTimeCode::new(&buffer) {
            Ok(agency_defined_time_code) => agency_defined_time_code.into_time_code_preamble_field(),
            Err(agency_defined_time_code_error) => panic!("invalid time code: {:?}", agency_defined_time_code_error),
        };

        let time_specification_field = match AgencyDefinedTimeCode::new(&buffer) {
            Ok(agency_defined_time_code) => agency_defined_time_code.into_time_specification_field(),
            Err(agency_defined_time_code_error) => panic!("invalid time code: {:?}", agency_defined_time_code_error),
        };

        assert_eq!(time_code_preamble_field.buffer(), &[0b0110_0000]);
        assert_eq!(time_specification_field.buffer(), &[0xAB]);
    }
}
