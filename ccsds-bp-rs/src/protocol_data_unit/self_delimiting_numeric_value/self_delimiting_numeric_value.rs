use crate::protocol_data_unit::self_delimiting_numeric_value::SELF_DELIMITING_NUMERIC_VALUE_MINIMUM_LENGTH;
use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

/// RFC 5050 - 4.1 Self-Delimiting Numeric Values (SDNVs)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelfDelimitingNumericValue {
    pub value: u64,
}

impl SelfDelimitingNumericValue {
    /// RFC 5050 - 4.1 Self-Delimiting Numeric Values (SDNVs)
    pub fn new(value: u64) -> Self {
        Self { value }
    }

    /// RFC 5050 - 4.1 Self-Delimiting Numeric Values (SDNVs)
    pub fn decode(buffer: &[u8]) -> Result<(Self, usize), SelfDelimitingNumericValueError> {
        let mut value = 0u64;

        for (index, octet) in buffer.iter().enumerate() {
            if value > (u64::MAX >> 7) {
                return Err(SelfDelimitingNumericValueError::ValueOverflow);
            }

            let mut continuation_flag = 0u8;
            let mut septet = 0u64;

            continuation_flag |= (octet & 0b1000_0000) >> 7;
            septet |= (octet & 0b0111_1111) as u64;

            value = (value << 7) | septet;

            if continuation_flag == 0 {
                return Ok((Self { value }, index + 1));
            }
        }

        Err(SelfDelimitingNumericValueError::InvalidLength)
    }

    /// RFC 5050 - 4.1 Self-Delimiting Numeric Values (SDNVs)
    pub fn encoded_length(&self) -> usize {
        let significant_bits = (u64::BITS - self.value.leading_zeros()) as usize;

        if significant_bits == 0 {
            return SELF_DELIMITING_NUMERIC_VALUE_MINIMUM_LENGTH;
        }

        significant_bits.div_ceil(7)
    }

    /// RFC 5050 - 4.1 Self-Delimiting Numeric Values (SDNVs)
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, SelfDelimitingNumericValueError> {
        let encoded_length = self.encoded_length();

        if buffer.len() < encoded_length {
            return Err(SelfDelimitingNumericValueError::InvalidLength);
        }

        for (index, octet) in buffer[..encoded_length].iter_mut().enumerate() {
            let shift = 7 * (encoded_length - 1 - index);
            let septet = ((self.value >> shift) & 0b0111_1111) as u8;

            if index + 1 < encoded_length {
                *octet = septet | 0b1000_0000;
            } else {
                *octet = septet;
            }
        }

        Ok(encoded_length)
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::self_delimiting_numeric_value::SELF_DELIMITING_NUMERIC_VALUE_MAXIMUM_LENGTH;
    use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;
    use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

    #[test]
    fn encodes_the_examples() {
        let examples: [(u64, &[u8]); 4] = [
            (0xABC, &[0b1001_0101, 0b0011_1100]),
            (0x1234, &[0b1010_0100, 0b0011_0100]),
            (0x4234, &[0b1000_0001, 0b1000_0100, 0b0011_0100]),
            (0x7F, &[0b0111_1111]),
        ];

        for (value, encoding) in examples {
            let mut buffer = [0u8; SELF_DELIMITING_NUMERIC_VALUE_MAXIMUM_LENGTH];
            let self_delimiting_numeric_value = SelfDelimitingNumericValue::new(value);

            assert_eq!(self_delimiting_numeric_value.encoded_length(), encoding.len());
            assert_eq!(self_delimiting_numeric_value.encode(&mut buffer), Ok(encoding.len()));
            assert_eq!(&buffer[..encoding.len()], encoding);
            assert_eq!(SelfDelimitingNumericValue::decode(encoding), Ok((self_delimiting_numeric_value, encoding.len())));
        }
    }

    #[test]
    fn encodes_zero_and_the_maximum_value() {
        let mut buffer = [0u8; SELF_DELIMITING_NUMERIC_VALUE_MAXIMUM_LENGTH];

        assert_eq!(SelfDelimitingNumericValue::new(0).encode(&mut buffer), Ok(1));
        assert_eq!(buffer[0], 0);
        assert_eq!(SelfDelimitingNumericValue::new(u64::MAX).encode(&mut buffer), Ok(SELF_DELIMITING_NUMERIC_VALUE_MAXIMUM_LENGTH));
        assert_eq!(SelfDelimitingNumericValue::decode(&buffer), Ok((SelfDelimitingNumericValue::new(u64::MAX), SELF_DELIMITING_NUMERIC_VALUE_MAXIMUM_LENGTH)));
    }

    #[test]
    fn decodes_only_the_first_value() {
        assert_eq!(SelfDelimitingNumericValue::decode(&[0x81, 0x00, 0x05]), Ok((SelfDelimitingNumericValue::new(0x80), 2)));
    }

    #[test]
    fn rejects_an_unterminated_value() {
        assert_eq!(SelfDelimitingNumericValue::decode(&[0x81, 0x80]), Err(SelfDelimitingNumericValueError::InvalidLength));
        assert_eq!(SelfDelimitingNumericValue::decode(&[]), Err(SelfDelimitingNumericValueError::InvalidLength));
    }

    #[test]
    fn rejects_a_value_wider_than_64_bits() {
        assert_eq!(SelfDelimitingNumericValue::decode(&[0x82, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F]), Err(SelfDelimitingNumericValueError::ValueOverflow));
    }

    #[test]
    fn rejects_a_short_buffer() {
        let mut buffer = [0u8; 1];

        assert_eq!(SelfDelimitingNumericValue::new(0x80).encode(&mut buffer), Err(SelfDelimitingNumericValueError::InvalidLength));
    }
}
