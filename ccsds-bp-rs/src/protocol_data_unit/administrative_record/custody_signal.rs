use crate::protocol_data_unit::administrative_record::AdministrativeRecordError;
use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
use crate::protocol_data_unit::administrative_record::STATUS_CUSTODY_TRANSFER_SUCCEEDED_MASK;
use crate::protocol_data_unit::administrative_record::STATUS_LENGTH;
use crate::protocol_data_unit::administrative_record::STATUS_REASON_CODE_MASK;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5050 - 6.1.2 Custody Signals
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustodySignal<'a> {
    pub custody_transfer_succeeded: bool,
    pub reason_code: CustodySignalReasonCode,
    pub fragment_offset: Option<u64>,
    pub fragment_length: Option<u64>,
    pub time_of_signal: DelayTolerantNetworkingTime,
    pub creation_timestamp: CreationTimestamp,
    pub source_endpoint_identifier: EndpointIdentifier<'a>,
}

impl<'a> CustodySignal<'a> {
    /// RFC 5050 - 6.1.2 Custody Signals
    pub fn new(
        custody_transfer_succeeded: bool,
        reason_code: CustodySignalReasonCode,
        time_of_signal: DelayTolerantNetworkingTime,
        creation_timestamp: CreationTimestamp,
        source_endpoint_identifier: EndpointIdentifier<'a>,
    ) -> Self {
        Self {
            custody_transfer_succeeded,
            reason_code,
            fragment_offset: None,
            fragment_length: None,
            time_of_signal,
            creation_timestamp,
            source_endpoint_identifier,
        }
    }

    /// RFC 5050 - 6.1.2 Custody Signals
    pub fn decode(record_is_for_a_fragment: bool, buffer: &'a [u8]) -> Result<Self, AdministrativeRecordError> {
        if buffer.len() < STATUS_LENGTH {
            return Err(AdministrativeRecordError::InvalidLength);
        }

        let mut custody_transfer_succeeded = 0u8;
        let mut reason_code = 0u8;

        custody_transfer_succeeded |= buffer[0] & STATUS_CUSTODY_TRANSFER_SUCCEEDED_MASK;
        reason_code |= buffer[0] & STATUS_REASON_CODE_MASK;

        let reason_code = match CustodySignalReasonCode::try_from(reason_code) {
            Ok(reason_code) => reason_code,
            Err(_) => unreachable!(),
        };

        let mut position = STATUS_LENGTH;
        let mut fragment_offset = None;
        let mut fragment_length = None;

        if record_is_for_a_fragment {
            let fragment_offset_start = position;

            let (decoded_fragment_offset, fragment_offset_end) = match decode_value(buffer, fragment_offset_start) {
                Ok(decoded) => decoded,
                Err(error) => return Err(error),
            };

            let fragment_length_start = fragment_offset_end;

            let (decoded_fragment_length, fragment_length_end) = match decode_value(buffer, fragment_length_start) {
                Ok(decoded) => decoded,
                Err(error) => return Err(error),
            };

            fragment_offset = Some(decoded_fragment_offset);
            fragment_length = Some(decoded_fragment_length);
            position = fragment_length_end;
        }

        let time_of_signal_start = position;

        let (time_of_signal, time_of_signal_length) = match DelayTolerantNetworkingTime::decode(&buffer[time_of_signal_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(error),
        };

        let time_of_signal_end = time_of_signal_start + time_of_signal_length;

        let creation_timestamp_start = time_of_signal_end;

        let (creation_timestamp, creation_timestamp_length) = match CreationTimestamp::decode(&buffer[creation_timestamp_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(AdministrativeRecordError::SelfDelimitingNumericValueError(error)),
        };

        let creation_timestamp_end = creation_timestamp_start + creation_timestamp_length;

        let source_endpoint_identifier_length_start = creation_timestamp_end;

        let (source_endpoint_identifier_length, source_endpoint_identifier_length_end) = match decode_value(buffer, source_endpoint_identifier_length_start) {
            Ok(decoded) => decoded,
            Err(error) => return Err(error),
        };

        let source_endpoint_identifier_start = source_endpoint_identifier_length_end;

        let source_endpoint_identifier_end = match usize::try_from(source_endpoint_identifier_length) {
            Ok(source_endpoint_identifier_length) => match source_endpoint_identifier_start.checked_add(source_endpoint_identifier_length) {
                Some(source_endpoint_identifier_end) if source_endpoint_identifier_end == buffer.len() => source_endpoint_identifier_end,
                _ => return Err(AdministrativeRecordError::InvalidLength),
            },
            Err(_) => return Err(AdministrativeRecordError::InvalidLength),
        };

        let source_endpoint_identifier = match EndpointIdentifier::decode(&buffer[source_endpoint_identifier_start..source_endpoint_identifier_end]) {
            Ok(source_endpoint_identifier) => source_endpoint_identifier,
            Err(error) => return Err(AdministrativeRecordError::EndpointIdentifierError(error)),
        };

        Ok(Self {
            custody_transfer_succeeded: custody_transfer_succeeded != 0,
            reason_code,
            fragment_offset,
            fragment_length,
            time_of_signal,
            creation_timestamp,
            source_endpoint_identifier,
        })
    }

    /// RFC 5050 - 6.1.2 Custody Signals
    pub fn status(&self) -> Result<u8, AdministrativeRecordError> {
        status(self.custody_transfer_succeeded, self.reason_code)
    }

    /// RFC 5050 - 6.1.2 Custody Signals
    pub fn validate(&self) -> Result<(), AdministrativeRecordError> {
        if self.fragment_offset.is_some() != self.fragment_length.is_some() {
            return Err(AdministrativeRecordError::InconsistentFragmentFields);
        }

        if let Err(error) = self.status() {
            return Err(error);
        }

        self.time_of_signal.validate()
    }

    /// RFC 5050 - 6.1.2 Custody Signals
    pub fn encoded_length(&self) -> usize {
        let mut encoded_length = STATUS_LENGTH
            + self.time_of_signal.encoded_length()
            + self.creation_timestamp.encoded_length()
            + SelfDelimitingNumericValue::new(self.source_endpoint_identifier.encoded_length() as u64).encoded_length()
            + self.source_endpoint_identifier.encoded_length();

        for field in [self.fragment_offset, self.fragment_length].into_iter().flatten() {
            encoded_length += SelfDelimitingNumericValue::new(field).encoded_length();
        }

        encoded_length
    }

    /// RFC 5050 - 6.1.2 Custody Signals
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, AdministrativeRecordError> {
        if let Err(error) = self.validate() {
            return Err(error);
        }

        if buffer.len() < self.encoded_length() {
            return Err(AdministrativeRecordError::InvalidLength);
        }

        buffer[0] = match self.status() {
            Ok(status) => status,
            Err(error) => return Err(error),
        };

        let mut position = STATUS_LENGTH;

        for field in [self.fragment_offset, self.fragment_length].into_iter().flatten() {
            position = match encode_value(field, buffer, position) {
                Ok(field_end) => field_end,
                Err(error) => return Err(error),
            };
        }

        let time_of_signal_start = position;

        position = match self.time_of_signal.encode(&mut buffer[time_of_signal_start..]) {
            Ok(time_of_signal_length) => time_of_signal_start + time_of_signal_length,
            Err(error) => return Err(error),
        };

        let creation_timestamp_start = position;

        position = match self.creation_timestamp.encode(&mut buffer[creation_timestamp_start..]) {
            Ok(creation_timestamp_length) => creation_timestamp_start + creation_timestamp_length,
            Err(error) => return Err(AdministrativeRecordError::SelfDelimitingNumericValueError(error)),
        };

        position = match encode_value(self.source_endpoint_identifier.encoded_length() as u64, buffer, position) {
            Ok(source_endpoint_identifier_length_end) => source_endpoint_identifier_length_end,
            Err(error) => return Err(error),
        };

        let source_endpoint_identifier_start = position;

        match self.source_endpoint_identifier.encode(&mut buffer[source_endpoint_identifier_start..]) {
            Ok(source_endpoint_identifier_length) => Ok(source_endpoint_identifier_start + source_endpoint_identifier_length),
            Err(error) => Err(AdministrativeRecordError::EndpointIdentifierError(error)),
        }
    }
}

/// RFC 5050 - 6.1.2 Custody Signals
pub fn status(custody_transfer_succeeded: bool, reason_code: CustodySignalReasonCode) -> Result<u8, AdministrativeRecordError> {
    let reason_code = u8::from(reason_code);

    if reason_code > STATUS_REASON_CODE_MASK {
        return Err(AdministrativeRecordError::InvalidReasonCode);
    }

    if custody_transfer_succeeded {
        return Ok(STATUS_CUSTODY_TRANSFER_SUCCEEDED_MASK | reason_code);
    }

    Ok(reason_code)
}

fn decode_value(buffer: &[u8], value_start: usize) -> Result<(u64, usize), AdministrativeRecordError> {
    match SelfDelimitingNumericValue::decode(&buffer[value_start..]) {
        Ok((value, value_length)) => Ok((value.value, value_start + value_length)),
        Err(error) => Err(AdministrativeRecordError::SelfDelimitingNumericValueError(error)),
    }
}

fn encode_value(value: u64, buffer: &mut [u8], value_start: usize) -> Result<usize, AdministrativeRecordError> {
    match SelfDelimitingNumericValue::new(value).encode(&mut buffer[value_start..]) {
        Ok(value_length) => Ok(value_start + value_length),
        Err(error) => Err(AdministrativeRecordError::SelfDelimitingNumericValueError(error)),
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::administrative_record::AdministrativeRecordError;
    use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
    use crate::protocol_data_unit::administrative_record::custody_signal::CustodySignal;
    use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;

    #[test]
    fn encodes_and_decodes_a_custody_signal() {
        let custody_signal = CustodySignal::new(
            true,
            CustodySignalReasonCode::RedundantReception,
            DelayTolerantNetworkingTime::new(5, 6).unwrap(),
            CreationTimestamp::new(100, 2),
            EndpointIdentifier::new(b"ipn", b"2.1").unwrap(),
        );
        let mut buffer = [0u8; 32];
        let encoded_length = custody_signal.encoded_length();

        assert_eq!(custody_signal.encode(&mut buffer), Ok(encoded_length));
        assert_eq!(&buffer[..encoded_length], b"\x83\x05\x06\x64\x02\x07ipn:2.1");
        assert_eq!(CustodySignal::decode(false, &buffer[..encoded_length]), Ok(custody_signal));
    }

    #[test]
    fn encodes_and_decodes_the_fragment_fields() {
        let mut custody_signal = CustodySignal::new(
            false,
            CustodySignalReasonCode::Reserved(0x01),
            DelayTolerantNetworkingTime::new(5, 6).unwrap(),
            CreationTimestamp::new(100, 2),
            EndpointIdentifier::null(),
        );
        let mut buffer = [0u8; 32];

        custody_signal.fragment_offset = Some(10);
        custody_signal.fragment_length = Some(20);

        let encoded_length = custody_signal.encode(&mut buffer).unwrap();

        assert_eq!(&buffer[..3], &[0x01, 0x0A, 0x14]);
        assert_eq!(CustodySignal::decode(true, &buffer[..encoded_length]), Ok(custody_signal));
    }

    #[test]
    fn rejects_a_reason_code_wider_than_seven_bits() {
        let custody_signal = CustodySignal::new(
            false,
            CustodySignalReasonCode::Reserved(0x80),
            DelayTolerantNetworkingTime::new(5, 6).unwrap(),
            CreationTimestamp::new(100, 2),
            EndpointIdentifier::null(),
        );

        assert_eq!(custody_signal.validate(), Err(AdministrativeRecordError::InvalidReasonCode));
        assert_eq!(CustodySignalReasonCode::try_from(0x80), Err(AdministrativeRecordError::InvalidReasonCode));
    }

    #[test]
    fn rejects_truncated_custody_signals() {
        assert_eq!(CustodySignal::decode(false, &[]), Err(AdministrativeRecordError::InvalidLength));
        assert_eq!(CustodySignal::decode(false, b"\x00\x00\x00\x00\x00\x09dtn:none"), Err(AdministrativeRecordError::InvalidLength));
    }
}
