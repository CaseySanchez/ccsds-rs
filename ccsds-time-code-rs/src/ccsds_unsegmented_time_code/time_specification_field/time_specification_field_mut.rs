use crate::ccsds_unsegmented_time_code::time_specification_field::BASIC_TIME_UNIT_LENGTH_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_specification_field::BASIC_TIME_UNIT_LENGTH_MINIMUM;
use crate::ccsds_unsegmented_time_code::time_specification_field::FRACTIONAL_TIME_UNIT_LENGTH_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_specification_field::FRACTIONAL_TIME_UNIT_LENGTH_MINIMUM;

pub use crate::ccsds_unsegmented_time_code::time_specification_field::TimeSpecificationFieldError;

/// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
pub struct TimeSpecificationFieldMut<'a> {
    buffer: &'a mut [u8],
    basic_time_unit_length: usize,
}

impl<'a> TimeSpecificationFieldMut<'a> {
    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn new(buffer: &'a mut [u8], basic_time_unit_length: usize, fractional_time_unit_length: usize) -> Result<Self, TimeSpecificationFieldError> {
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
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_basic_time_unit(&mut self, basic_time_unit: u64) -> Result<(), TimeSpecificationFieldError> {
        let basic_time_unit_bits = 8 * self.basic_time_unit_length as u32;

        if basic_time_unit.checked_shr(basic_time_unit_bits).unwrap_or(0) != 0 {
            return Err(TimeSpecificationFieldError::InvalidBasicTimeUnit);
        }

        let basic_time_unit_start = 0usize;
        let basic_time_unit_end = basic_time_unit_start + self.basic_time_unit_length;

        let mut remaining_basic_time_unit = basic_time_unit;

        for octet in self.buffer[basic_time_unit_start..basic_time_unit_end].iter_mut().rev() {
            *octet = remaining_basic_time_unit as u8;
            remaining_basic_time_unit >>= 8;
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn set_fractional_time_unit(&mut self, fractional_time_unit: u128) -> Result<(), TimeSpecificationFieldError> {
        let fractional_time_unit_start = self.basic_time_unit_length;
        let fractional_time_unit_end = self.buffer.len();
        let fractional_time_unit_bits = 8 * (fractional_time_unit_end - fractional_time_unit_start) as u32;

        if fractional_time_unit.checked_shr(fractional_time_unit_bits).unwrap_or(0) != 0 {
            return Err(TimeSpecificationFieldError::InvalidFractionalTimeUnit);
        }

        let mut remaining_fractional_time_unit = fractional_time_unit;

        for octet in self.buffer[fractional_time_unit_start..fractional_time_unit_end].iter_mut().rev() {
            *octet = remaining_fractional_time_unit as u8;
            remaining_fractional_time_unit >>= 8;
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.2.1 T-Field Description
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_unsegmented_time_code::time_specification_field::TimeSpecificationFieldError;
    use crate::ccsds_unsegmented_time_code::time_specification_field::time_specification_field_mut::TimeSpecificationFieldMut;

    #[test]
    fn writes_basic_and_fractional_time_units_in_place() {
        let mut buffer = [0u8; 5];

        match TimeSpecificationFieldMut::new(&mut buffer, 3, 2) {
            Ok(mut time_specification_field) => {
                assert_eq!(time_specification_field.set_basic_time_unit(0x010203), Ok(()));
                assert_eq!(time_specification_field.set_fractional_time_unit(0xABCD), Ok(()));
                assert_eq!(time_specification_field.basic_time_unit(), 0x010203);
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }

        assert_eq!(buffer, [0x01, 0x02, 0x03, 0xAB, 0xCD]);
    }

    #[test]
    fn rejects_values_exceeding_length() {
        let mut buffer = [0u8; 2];

        match TimeSpecificationFieldMut::new(&mut buffer, 1, 1) {
            Ok(mut time_specification_field) => {
                assert_eq!(time_specification_field.set_basic_time_unit(0x100), Err(TimeSpecificationFieldError::InvalidBasicTimeUnit));
                assert_eq!(time_specification_field.set_fractional_time_unit(0x100), Err(TimeSpecificationFieldError::InvalidFractionalTimeUnit));
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }

        let mut buffer = [0u8; 1];

        match TimeSpecificationFieldMut::new(&mut buffer, 1, 0) {
            Ok(mut time_specification_field) => assert_eq!(time_specification_field.set_fractional_time_unit(1), Err(TimeSpecificationFieldError::InvalidFractionalTimeUnit)),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 6];

        let mut time_specification_field = match TimeSpecificationFieldMut::new(&mut buffer, 4, 2) {
            Ok(time_specification_field) => time_specification_field,
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        assert_eq!(time_specification_field.buffer(), &[0u8; 6]);

        time_specification_field.buffer_mut().fill(0xFF);

        assert_eq!(time_specification_field.buffer(), &[0xFF; 6]);
        assert_eq!(buffer, [0xFF; 6]);
    }

    #[test]
    fn into_buffer_mut_outlives_time_specification_field_mut() {
        let mut buffer = [0u8; 6];

        let octets = match TimeSpecificationFieldMut::new(&mut buffer, 4, 2) {
            Ok(time_specification_field) => time_specification_field.into_buffer_mut(),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        octets.copy_from_slice(&[0xFFu8; 6]);

        assert_eq!(buffer, [0xFFu8; 6]);
    }
}
