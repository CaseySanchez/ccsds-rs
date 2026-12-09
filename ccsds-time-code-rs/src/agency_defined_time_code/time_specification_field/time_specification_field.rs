use crate::agency_defined_time_code::time_specification_field::TIME_SPECIFICATION_FIELD_LENGTH_MAXIMUM;
use crate::agency_defined_time_code::time_specification_field::TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM;

pub use crate::agency_defined_time_code::time_specification_field::TimeSpecificationFieldError;

/// CCSDS 301.0-B-4 - 3.6.1 T-Field
pub struct TimeSpecificationField<'a> {
    pub buffer: &'a [u8],
}

impl<'a> TimeSpecificationField<'a> {
    /// CCSDS 301.0-B-4 - 3.6.1 T-Field
    pub fn new(buffer: &'a [u8]) -> Result<Self, TimeSpecificationFieldError> {
        if !(TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM..=TIME_SPECIFICATION_FIELD_LENGTH_MAXIMUM).contains(&buffer.len()) {
            return Err(TimeSpecificationFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }
}

#[cfg(test)]
mod test {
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
}
