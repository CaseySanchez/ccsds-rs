use crate::agency_defined_time_code::time_specification_field::TIME_SPECIFICATION_FIELD_LENGTH_MAXIMUM;
use crate::agency_defined_time_code::time_specification_field::TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM;

pub use crate::agency_defined_time_code::time_specification_field::TimeSpecificationFieldError;

/// CCSDS 301.0-B-4 - 3.6.1 T-Field
pub struct TimeSpecificationFieldMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> TimeSpecificationFieldMut<'a> {
    /// CCSDS 301.0-B-4 - 3.6.1 T-Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TimeSpecificationFieldError> {
        if !(TIME_SPECIFICATION_FIELD_LENGTH_MINIMUM..=TIME_SPECIFICATION_FIELD_LENGTH_MAXIMUM).contains(&buffer.len()) {
            return Err(TimeSpecificationFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }
}

#[cfg(test)]
mod test {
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
}
