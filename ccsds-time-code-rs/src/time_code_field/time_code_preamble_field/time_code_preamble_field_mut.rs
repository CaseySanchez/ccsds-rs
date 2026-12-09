use crate::time_code_field::time_code_preamble_field::DETAIL_BITS_MAXIMUM;
use crate::time_code_field::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_OCTET_LENGTH;

pub use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldError;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;
pub use crate::time_code_field::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;

/// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
pub struct TimeCodePreambleFieldMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> TimeCodePreambleFieldMut<'a> {
    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TimeCodePreambleFieldError> {
        if buffer.len() != TIME_CODE_PREAMBLE_FIELD_OCTET_LENGTH {
            return Err(TimeCodePreambleFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    pub fn time_code_preamble_field(&self) -> TimeCodePreambleField<'_> {
        TimeCodePreambleField { buffer: self.buffer }
    }

    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    pub fn set_time_code_preamble_field_extension(&mut self, time_code_preamble_field_extension: TimeCodePreambleFieldExtension) {
        let time_code_preamble_field_extension = u8::from(time_code_preamble_field_extension);

        self.buffer[0] &= !0b10000000;
        self.buffer[0] |= (time_code_preamble_field_extension << 7) & 0b10000000;
    }

    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    pub fn set_time_code_identification(&mut self, time_code_identification: TimeCodeIdentification) {
        let time_code_identification = u8::from(time_code_identification);

        self.buffer[0] &= !0b01110000;
        self.buffer[0] |= (time_code_identification << 4) & 0b01110000;
    }

    /// CCSDS 301.0-B-4 - 3.1.1 Preamble Field (P-Field)
    pub fn set_detail_bits(&mut self, detail_bits: u8) -> Result<(), TimeCodePreambleFieldError> {
        if detail_bits > DETAIL_BITS_MAXIMUM {
            return Err(TimeCodePreambleFieldError::InvalidDetailBits);
        }

        self.buffer[0] &= !0b00001111;
        self.buffer[0] |= detail_bits & 0b00001111;

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldError;
    use crate::time_code_field::time_code_preamble_field::time_code_preamble_field_mut::TimeCodeIdentification;
    use crate::time_code_field::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldExtension;
    use crate::time_code_field::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;

    #[test]
    fn writes_each_field_in_place() {
        let mut buffer = [0u8];

        match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(mut time_code_preamble_field) => {
                time_code_preamble_field.set_time_code_preamble_field_extension(TimeCodePreambleFieldExtension::Extended);
                time_code_preamble_field.set_time_code_identification(TimeCodeIdentification::CcsdsCalendarSegmentedTimeCode);
                assert_eq!(time_code_preamble_field.set_detail_bits(0b0110), Ok(()));
                assert_eq!(time_code_preamble_field.set_detail_bits(0b10000), Err(TimeCodePreambleFieldError::InvalidDetailBits));
                assert_eq!(time_code_preamble_field.time_code_preamble_field().time_code_identification(), TimeCodeIdentification::CcsdsCalendarSegmentedTimeCode);
            },
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        }

        assert_eq!(buffer, [0b1101_0110]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(TimeCodePreambleFieldMut::new(&mut []).err(), Some(TimeCodePreambleFieldError::InvalidLength));
    }
}
