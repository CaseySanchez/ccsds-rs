use crate::ccsds_unsegmented_time_code::time_specification_field::BASIC_TIME_UNIT_LENGTH_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_specification_field::BASIC_TIME_UNIT_LENGTH_MINIMUM;
use crate::ccsds_unsegmented_time_code::time_specification_field::FRACTIONAL_TIME_UNIT_LENGTH_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_specification_field::FRACTIONAL_TIME_UNIT_LENGTH_MINIMUM;

pub use crate::ccsds_unsegmented_time_code::time_specification_field::TimeSpecificationFieldError;

/// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
pub struct TimeSpecificationField<'a> {
    buffer: &'a [u8],
    basic_time_unit_length: usize,
}

impl<'a> TimeSpecificationField<'a> {
    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn new(buffer: &'a [u8], basic_time_unit_length: usize, fractional_time_unit_length: usize) -> Result<Self, TimeSpecificationFieldError> {
        if !(BASIC_TIME_UNIT_LENGTH_MINIMUM..=BASIC_TIME_UNIT_LENGTH_MAXIMUM).contains(&basic_time_unit_length) {
            return Err(TimeSpecificationFieldError::InvalidBasicTimeUnitLength);
        }

        if !(FRACTIONAL_TIME_UNIT_LENGTH_MINIMUM..=FRACTIONAL_TIME_UNIT_LENGTH_MAXIMUM).contains(&fractional_time_unit_length) {
            return Err(TimeSpecificationFieldError::InvalidFractionalTimeUnitLength);
        }

        if buffer.len() != basic_time_unit_length + fractional_time_unit_length {
            return Err(TimeSpecificationFieldError::InvalidLength);
        }

        Ok(Self { buffer, basic_time_unit_length })
    }

    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn basic_time_unit(&self) -> u64 {
        let basic_time_unit_start = 0usize;
        let basic_time_unit_end = basic_time_unit_start + self.basic_time_unit_length;

        let mut basic_time_unit = 0u64;

        for octet in &self.buffer[basic_time_unit_start..basic_time_unit_end] {
            basic_time_unit <<= 8;
            basic_time_unit |= *octet as u64;
        }

        basic_time_unit
    }

    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn fractional_time_unit(&self) -> u128 {
        let fractional_time_unit_start = self.basic_time_unit_length;
        let fractional_time_unit_end = self.buffer.len();

        let mut fractional_time_unit = 0u128;

        for octet in &self.buffer[fractional_time_unit_start..fractional_time_unit_end] {
            fractional_time_unit <<= 8;
            fractional_time_unit |= *octet as u128;
        }

        fractional_time_unit
    }

    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn fractional_time_unit_length(&self) -> usize {
        self.buffer.len() - self.basic_time_unit_length
    }

    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_unsegmented_time_code::time_specification_field::TimeSpecificationFieldError;
    use crate::ccsds_unsegmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;

    #[test]
    fn reads_basic_and_fractional_time_units() {
        let buffer = [0x01, 0x02, 0x03, 0x04, 0x80, 0x01];

        match TimeSpecificationField::new(&buffer, 4, 2) {
            Ok(time_specification_field) => {
                assert_eq!(time_specification_field.basic_time_unit(), 0x01020304);
                assert_eq!(time_specification_field.fractional_time_unit(), 0x8001);
                assert_eq!(time_specification_field.fractional_time_unit_length(), 2);
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }
    }

    #[test]
    fn reads_maximum_lengths() {
        let buffer = [0xFF; 17];

        match TimeSpecificationField::new(&buffer, 7, 10) {
            Ok(time_specification_field) => {
                assert_eq!(time_specification_field.basic_time_unit(), 0x00FF_FFFF_FFFF_FFFF);
                assert_eq!(time_specification_field.fractional_time_unit(), 0xFFFF_FFFF_FFFF_FFFF_FFFF);
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(TimeSpecificationField::new(&[], 0, 0).err(), Some(TimeSpecificationFieldError::InvalidBasicTimeUnitLength));
        assert_eq!(TimeSpecificationField::new(&[0; 8], 8, 0).err(), Some(TimeSpecificationFieldError::InvalidBasicTimeUnitLength));
        assert_eq!(TimeSpecificationField::new(&[0; 12], 1, 11).err(), Some(TimeSpecificationFieldError::InvalidFractionalTimeUnitLength));
        assert_eq!(TimeSpecificationField::new(&[0; 3], 1, 1).err(), Some(TimeSpecificationFieldError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 6];

        let octets = match TimeSpecificationField::new(&buffer, 4, 2) {
            Ok(time_specification_field) => time_specification_field.buffer(),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_time_specification_field() {
        let buffer = [0xFFu8; 6];

        let octets = match TimeSpecificationField::new(&buffer, 4, 2) {
            Ok(time_specification_field) => time_specification_field.into_buffer(),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        assert_eq!(octets, &buffer);
    }
}
