use crate::agency_defined_time_code::time_specification_field::TIME_SPECIFICATION_FIELD_LENGTH_MAXIMUM;
use crate::agency_defined_time_code::time_specification_field::TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM;

pub use crate::agency_defined_time_code::time_specification_field::TimeSpecificationFieldError;

/// CCSDS 301.0-B-4 - 3.6.1 T-Field
pub struct TimeSpecificationFieldMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TimeSpecificationFieldMut<'a> {
    /// CCSDS 301.0-B-4 - 3.6.1 T-Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TimeSpecificationFieldError> {
        if !(TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM..=TIME_SPECIFICATION_FIELD_LENGTH_MAXIMUM).contains(&buffer.len()) {
            return Err(TimeSpecificationFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.6.1 T-Field
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.6.1 T-Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.6.1 T-Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::agency_defined_time_code::time_specification_field::TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM;
    use crate::agency_defined_time_code::time_specification_field::TimeSpecificationFieldError;
    use crate::agency_defined_time_code::time_specification_field::time_specification_field_mut::TimeSpecificationFieldMut;

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 2];

        match TimeSpecificationFieldMut::new(&mut buffer) {
            Ok(time_specification_field) => time_specification_field.buffer.copy_from_slice(&[0xAB, 0xCD]),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }

        assert_eq!(buffer, [0xAB, 0xCD]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(TimeSpecificationFieldMut::new(&mut []).err(), Some(TimeSpecificationFieldError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM];

        let mut time_specification_field = match TimeSpecificationFieldMut::new(&mut buffer) {
            Ok(time_specification_field) => time_specification_field,
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        assert_eq!(time_specification_field.buffer(), &[0u8; TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM]);

        time_specification_field.buffer_mut().fill(0xFF);

        assert_eq!(time_specification_field.buffer(), &[0xFF; TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM]);
        assert_eq!(buffer, [0xFF; TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM]);
    }

    #[test]
    fn into_buffer_mut_outlives_time_specification_field_mut() {
        let mut buffer = [0u8; TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM];

        let octets = match TimeSpecificationFieldMut::new(&mut buffer) {
            Ok(time_specification_field) => time_specification_field.into_buffer_mut(),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        octets.copy_from_slice(&[0xFFu8; TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM]);

        assert_eq!(buffer, [0xFFu8; TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM]);
    }
}
