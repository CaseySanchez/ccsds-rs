use core::unreachable;

use crate::time_code_field::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_OCTET_LENGTH;

pub use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldError;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
pub struct TimeCodePreambleField<'a> {
    buffer: &'a [u8],
}

impl<'a> TimeCodePreambleField<'a> {
    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    pub fn new(buffer: &'a [u8]) -> Result<Self, TimeCodePreambleFieldError> {
        if buffer.len() != TIME_CODE_PREAMBLE_FIELD_OCTET_LENGTH {
            return Err(TimeCodePreambleFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    pub fn time_code_preamble_field_extension(&self) -> TimeCodePreambleFieldExtension {
        let mut time_code_preamble_field_extension = 0u8;

        time_code_preamble_field_extension |= (self.buffer[0] & 0b10000000) >> 7;

        match TimeCodePreambleFieldExtension::try_from(time_code_preamble_field_extension) {
            Ok(time_code_preamble_field_extension) => time_code_preamble_field_extension,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    pub fn time_code_identification(&self) -> TimeCodeIdentification {
        let mut time_code_identification = 0u8;

        time_code_identification |= (self.buffer[0] & 0b01110000) >> 4;

        TimeCodeIdentification::from(time_code_identification)
    }

    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    pub fn detail_bits(&self) -> u8 {
        let mut detail_bits = 0u8;

        detail_bits |= self.buffer[0] & 0b00001111;

        detail_bits
    }

    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::time_code_field::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_OCTET_LENGTH;
    use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldError;
    use crate::time_code_field::time_code_preamble_field::time_code_preamble_field::TimeCodeIdentification;
    use crate::time_code_field::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
    use crate::time_code_field::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

    #[test]
    fn reads_each_field() {
        let buffer = [0b1100_1010];

        match TimeCodePreambleField::new(&buffer) {
            Ok(time_code_preamble_field) => {
                assert_eq!(time_code_preamble_field.time_code_preamble_field_extension(), TimeCodePreambleFieldExtension::Extended);
                assert_eq!(time_code_preamble_field.time_code_identification(), TimeCodeIdentification::CcsdsDaySegmentedTimeCode);
                assert_eq!(time_code_preamble_field.detail_bits(), 0b1010);
            },
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        }
    }

    #[test]
    fn reads_reserved_time_code_identifications() {
        for time_code_identification in [0b000u8, 0b011, 0b111] {
            let buffer = [time_code_identification << 4];

            match TimeCodePreambleField::new(&buffer) {
                Ok(time_code_preamble_field) => assert_eq!(time_code_preamble_field.time_code_identification(), TimeCodeIdentification::Reserved(time_code_identification)),
                Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
            }
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(TimeCodePreambleField::new(&[]).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleField::new(&[0, 0]).err(), Some(TimeCodePreambleFieldError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; TIME_CODE_PREAMBLE_FIELD_OCTET_LENGTH];

        let octets = match TimeCodePreambleField::new(&buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field.buffer(),
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_time_code_preamble_field() {
        let buffer = [0xFFu8; TIME_CODE_PREAMBLE_FIELD_OCTET_LENGTH];

        let octets = match TimeCodePreambleField::new(&buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field.into_buffer(),
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        };

        assert_eq!(octets, &buffer);
    }
}
