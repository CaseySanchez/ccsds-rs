use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5050 - 4.5.1 Primary Bundle Block
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CreationTimestamp {
    pub time: u64,
    pub sequence_number: u64,
}

impl CreationTimestamp {
    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn new(time: u64, sequence_number: u64) -> Self {
        Self { time, sequence_number }
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn decode(buffer: &[u8]) -> Result<(Self, usize), SelfDelimitingNumericValueError> {
        let time_start = 0;

        let (time, time_length) = match SelfDelimitingNumericValue::decode(&buffer[time_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(error),
        };

        let time_end = time_start + time_length;

        let sequence_number_start = time_end;

        let (sequence_number, sequence_number_length) = match SelfDelimitingNumericValue::decode(&buffer[sequence_number_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(error),
        };

        let sequence_number_end = sequence_number_start + sequence_number_length;

        Ok((Self::new(time.value, sequence_number.value), sequence_number_end))
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn encoded_length(&self) -> usize {
        SelfDelimitingNumericValue::new(self.time).encoded_length() + SelfDelimitingNumericValue::new(self.sequence_number).encoded_length()
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, SelfDelimitingNumericValueError> {
        let time_start = 0;

        let time_end = match SelfDelimitingNumericValue::new(self.time).encode(&mut buffer[time_start..]) {
            Ok(time_length) => time_start + time_length,
            Err(error) => return Err(error),
        };

        let sequence_number_start = time_end;

        match SelfDelimitingNumericValue::new(self.sequence_number).encode(&mut buffer[sequence_number_start..]) {
            Ok(sequence_number_length) => Ok(sequence_number_start + sequence_number_length),
            Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
    use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

    #[test]
    fn encodes_and_decodes_a_creation_timestamp() {
        let creation_timestamp = CreationTimestamp::new(0x80, 1);
        let mut buffer = [0u8; 4];

        assert_eq!(creation_timestamp.encoded_length(), 3);
        assert_eq!(creation_timestamp.encode(&mut buffer), Ok(3));
        assert_eq!(&buffer[..3], &[0x81, 0x00, 0x01]);
        assert_eq!(CreationTimestamp::decode(&buffer[..3]), Ok((creation_timestamp, 3)));
    }

    #[test]
    fn orders_by_time_then_sequence_number() {
        assert!(CreationTimestamp::new(1, 9) < CreationTimestamp::new(2, 0));
        assert!(CreationTimestamp::new(2, 0) < CreationTimestamp::new(2, 1));
    }

    #[test]
    fn rejects_a_truncated_creation_timestamp() {
        assert_eq!(CreationTimestamp::decode(&[0x01]), Err(SelfDelimitingNumericValueError::InvalidLength));
    }
}
