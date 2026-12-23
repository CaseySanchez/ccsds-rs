use crate::agency_defined_time_code::time_specification_field::TIME_SPECIFICATION_FIELD_LENGTH_MAXIMUM;
use crate::agency_defined_time_code::time_specification_field::TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM;

pub use crate::agency_defined_time_code::time_specification_field::TimeSpecificationFieldError;

/// CCSDS 301.0-B-4 - 3.6.1 T-Field
pub struct TimeSpecificationField<'a> {
    buffer: &'a [u8],
}

impl<'a> TimeSpecificationField<'a> {
    /// CCSDS 301.0-B-4 - 3.6.1 T-Field
    pub fn new(buffer: &'a [u8]) -> Result<Self, TimeSpecificationFieldError> {
        if !(TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM..=TIME_SPECIFICATION_FIELD_LENGTH_MAXIMUM).contains(&buffer.len()) {
            return Err(TimeSpecificationFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.6.1 T-Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.6.1 T-Field
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::agency_defined_time_code::time_specification_field::TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM;
    use crate::agency_defined_time_code::time_specification_field::TimeSpecificationFieldError;
    use crate::agency_defined_time_code::time_specification_field::time_specification_field::TimeSpecificationField;

    #[test]
    fn accepts_one_to_sixteen_octets() {
        assert!(TimeSpecificationField::new(&[0; 1]).is_ok());
        assert!(TimeSpecificationField::new(&[0; 16]).is_ok());
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(TimeSpecificationField::new(&[]).err(), Some(TimeSpecificationFieldError::InvalidLength));
        assert_eq!(TimeSpecificationField::new(&[0; 17]).err(), Some(TimeSpecificationFieldError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM];

        let octets = match TimeSpecificationField::new(&buffer) {
            Ok(time_specification_field) => time_specification_field.buffer(),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_time_specification_field() {
        let buffer = [0xFFu8; TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM];

        let octets = match TimeSpecificationField::new(&buffer) {
            Ok(time_specification_field) => time_specification_field.into_buffer(),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        assert_eq!(octets, &buffer);
    }
}
