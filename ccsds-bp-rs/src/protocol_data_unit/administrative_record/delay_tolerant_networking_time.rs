use crate::protocol_data_unit::administrative_record::AdministrativeRecordError;
use crate::protocol_data_unit::administrative_record::NANOSECONDS_PER_SECOND;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5050 - 6.1 Administrative Records
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DelayTolerantNetworkingTime {
    pub seconds: u64,
    pub nanoseconds: u64,
}

impl DelayTolerantNetworkingTime {
    /// RFC 5050 - 6.1 Administrative Records
    pub fn new(seconds: u64, nanoseconds: u64) -> Result<Self, AdministrativeRecordError> {
        let delay_tolerant_networking_time = Self { seconds, nanoseconds };

        match delay_tolerant_networking_time.validate() {
            Ok(()) => Ok(delay_tolerant_networking_time),
            Err(error) => Err(error),
        }
    }

    /// RFC 5050 - 6.1 Administrative Records
    pub fn decode(buffer: &[u8]) -> Result<(Self, usize), AdministrativeRecordError> {
        let seconds_start = 0;

        let (seconds, seconds_length) = match SelfDelimitingNumericValue::decode(&buffer[seconds_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(AdministrativeRecordError::SelfDelimitingNumericValueError(error)),
        };

        let seconds_end = seconds_start + seconds_length;

        let nanoseconds_start = seconds_end;

        let (nanoseconds, nanoseconds_length) = match SelfDelimitingNumericValue::decode(&buffer[nanoseconds_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(AdministrativeRecordError::SelfDelimitingNumericValueError(error)),
        };

        let nanoseconds_end = nanoseconds_start + nanoseconds_length;

        Ok((
            Self {
                seconds: seconds.value,
                nanoseconds: nanoseconds.value,
            },
            nanoseconds_end,
        ))
    }

    /// RFC 5050 - 6.1 Administrative Records
    pub fn validate(&self) -> Result<(), AdministrativeRecordError> {
        if self.nanoseconds >= NANOSECONDS_PER_SECOND {
            return Err(AdministrativeRecordError::InvalidNanoseconds);
        }

        Ok(())
    }

    /// RFC 5050 - 6.1 Administrative Records
    pub fn encoded_length(&self) -> usize {
        SelfDelimitingNumericValue::new(self.seconds).encoded_length() + SelfDelimitingNumericValue::new(self.nanoseconds).encoded_length()
    }

    /// RFC 5050 - 6.1 Administrative Records
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, AdministrativeRecordError> {
        if buffer.len() < self.encoded_length() {
            return Err(AdministrativeRecordError::InvalidLength);
        }

        let seconds_start = 0;

        let seconds_end = match SelfDelimitingNumericValue::new(self.seconds).encode(&mut buffer[seconds_start..]) {
            Ok(seconds_length) => seconds_start + seconds_length,
            Err(error) => return Err(AdministrativeRecordError::SelfDelimitingNumericValueError(error)),
        };

        let nanoseconds_start = seconds_end;

        match SelfDelimitingNumericValue::new(self.nanoseconds).encode(&mut buffer[nanoseconds_start..]) {
            Ok(nanoseconds_length) => Ok(nanoseconds_start + nanoseconds_length),
            Err(error) => Err(AdministrativeRecordError::SelfDelimitingNumericValueError(error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::administrative_record::AdministrativeRecordError;
    use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;

    #[test]
    fn encodes_and_decodes_a_delay_tolerant_networking_time() {
        let delay_tolerant_networking_time = DelayTolerantNetworkingTime::new(0x80, 999_999_999).unwrap();
        let mut buffer = [0u8; 8];
        let encoded_length = delay_tolerant_networking_time.encoded_length();

        assert_eq!(delay_tolerant_networking_time.encode(&mut buffer), Ok(encoded_length));
        assert_eq!(&buffer[..2], &[0x81, 0x00]);
        assert_eq!(DelayTolerantNetworkingTime::decode(&buffer[..encoded_length]), Ok((delay_tolerant_networking_time, encoded_length)));
    }

    #[test]
    fn rejects_a_whole_second_of_nanoseconds() {
        assert_eq!(DelayTolerantNetworkingTime::new(0, 1_000_000_000), Err(AdministrativeRecordError::InvalidNanoseconds));
    }
}
