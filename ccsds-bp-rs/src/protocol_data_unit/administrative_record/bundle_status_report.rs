use crate::protocol_data_unit::administrative_record::AdministrativeRecordError;
use crate::protocol_data_unit::administrative_record::REASON_CODE_LENGTH;
use crate::protocol_data_unit::administrative_record::STATUS_FLAGS_LENGTH;
use crate::protocol_data_unit::administrative_record::STATUS_FLAG_REPORTING_NODE_ACCEPTED_CUSTODY_OF_BUNDLE;
use crate::protocol_data_unit::administrative_record::STATUS_FLAG_REPORTING_NODE_DELETED_THE_BUNDLE;
use crate::protocol_data_unit::administrative_record::STATUS_FLAG_REPORTING_NODE_DELIVERED_THE_BUNDLE;
use crate::protocol_data_unit::administrative_record::STATUS_FLAG_REPORTING_NODE_FORWARDED_THE_BUNDLE;
use crate::protocol_data_unit::administrative_record::STATUS_FLAG_REPORTING_NODE_RECEIVED_BUNDLE;
use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5050 - 6.1.1 Bundle Status Reports
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BundleStatusReport<'a> {
    pub reason_code: StatusReportReasonCode,
    pub fragment_offset: Option<u64>,
    pub fragment_length: Option<u64>,
    pub time_of_receipt: Option<DelayTolerantNetworkingTime>,
    pub time_of_custody_acceptance: Option<DelayTolerantNetworkingTime>,
    pub time_of_forwarding: Option<DelayTolerantNetworkingTime>,
    pub time_of_delivery: Option<DelayTolerantNetworkingTime>,
    pub time_of_deletion: Option<DelayTolerantNetworkingTime>,
    pub creation_timestamp: CreationTimestamp,
    pub source_endpoint_identifier: EndpointIdentifier<'a>,
}

impl<'a> BundleStatusReport<'a> {
    /// RFC 5050 - 6.1.1 Bundle Status Reports
    pub fn new(reason_code: StatusReportReasonCode, creation_timestamp: CreationTimestamp, source_endpoint_identifier: EndpointIdentifier<'a>) -> Self {
        Self {
            reason_code,
            fragment_offset: None,
            fragment_length: None,
            time_of_receipt: None,
            time_of_custody_acceptance: None,
            time_of_forwarding: None,
            time_of_delivery: None,
            time_of_deletion: None,
            creation_timestamp,
            source_endpoint_identifier,
        }
    }

    /// RFC 5050 - 6.1.1 Bundle Status Reports
    pub fn status_flags(&self) -> u8 {
        let mut status_flags = 0u8;
        let flags = [
            (self.time_of_receipt, STATUS_FLAG_REPORTING_NODE_RECEIVED_BUNDLE),
            (self.time_of_custody_acceptance, STATUS_FLAG_REPORTING_NODE_ACCEPTED_CUSTODY_OF_BUNDLE),
            (self.time_of_forwarding, STATUS_FLAG_REPORTING_NODE_FORWARDED_THE_BUNDLE),
            (self.time_of_delivery, STATUS_FLAG_REPORTING_NODE_DELIVERED_THE_BUNDLE),
            (self.time_of_deletion, STATUS_FLAG_REPORTING_NODE_DELETED_THE_BUNDLE),
        ];

        for (time, flag) in flags {
            if time.is_some() {
                status_flags |= flag;
            }
        }

        status_flags
    }

    /// RFC 5050 - 6.1.1 Bundle Status Reports
    pub fn decode(record_is_for_a_fragment: bool, buffer: &'a [u8]) -> Result<Self, AdministrativeRecordError> {
        if buffer.len() < STATUS_FLAGS_LENGTH + REASON_CODE_LENGTH {
            return Err(AdministrativeRecordError::InvalidLength);
        }

        let status_flags = buffer[0];
        let reason_code = buffer[STATUS_FLAGS_LENGTH];
        let mut position = STATUS_FLAGS_LENGTH + REASON_CODE_LENGTH;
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

        let mut times = [None; 5];
        let flags = [
            STATUS_FLAG_REPORTING_NODE_RECEIVED_BUNDLE,
            STATUS_FLAG_REPORTING_NODE_ACCEPTED_CUSTODY_OF_BUNDLE,
            STATUS_FLAG_REPORTING_NODE_FORWARDED_THE_BUNDLE,
            STATUS_FLAG_REPORTING_NODE_DELIVERED_THE_BUNDLE,
            STATUS_FLAG_REPORTING_NODE_DELETED_THE_BUNDLE,
        ];

        for (time, flag) in times.iter_mut().zip(flags) {
            if status_flags & flag != 0 {
                let time_start = position;

                match DelayTolerantNetworkingTime::decode(&buffer[time_start..]) {
                    Ok((decoded, time_length)) => {
                        *time = Some(decoded);
                        position = time_start + time_length;
                    },
                    Err(error) => return Err(error),
                }
            }
        }

        let creation_timestamp_start = position;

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
            reason_code: StatusReportReasonCode::from(reason_code),
            fragment_offset,
            fragment_length,
            time_of_receipt: times[0],
            time_of_custody_acceptance: times[1],
            time_of_forwarding: times[2],
            time_of_delivery: times[3],
            time_of_deletion: times[4],
            creation_timestamp,
            source_endpoint_identifier,
        })
    }

    /// RFC 5050 - 6.1.1 Bundle Status Reports
    pub fn validate(&self) -> Result<(), AdministrativeRecordError> {
        if self.fragment_offset.is_some() != self.fragment_length.is_some() {
            return Err(AdministrativeRecordError::InconsistentFragmentFields);
        }

        for time in self.times().iter().flatten() {
            if let Err(error) = time.validate() {
                return Err(error);
            }
        }

        Ok(())
    }

    /// RFC 5050 - 6.1.1 Bundle Status Reports
    pub fn encoded_length(&self) -> usize {
        let mut encoded_length = STATUS_FLAGS_LENGTH
            + REASON_CODE_LENGTH
            + self.creation_timestamp.encoded_length()
            + SelfDelimitingNumericValue::new(self.source_endpoint_identifier.encoded_length() as u64).encoded_length()
            + self.source_endpoint_identifier.encoded_length();

        for field in [self.fragment_offset, self.fragment_length].into_iter().flatten() {
            encoded_length += SelfDelimitingNumericValue::new(field).encoded_length();
        }

        for time in self.times().iter().flatten() {
            encoded_length += time.encoded_length();
        }

        encoded_length
    }

    /// RFC 5050 - 6.1.1 Bundle Status Reports
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, AdministrativeRecordError> {
        if let Err(error) = self.validate() {
            return Err(error);
        }

        if buffer.len() < self.encoded_length() {
            return Err(AdministrativeRecordError::InvalidLength);
        }

        buffer[0] = self.status_flags();
        buffer[STATUS_FLAGS_LENGTH] = u8::from(self.reason_code);

        let mut position = STATUS_FLAGS_LENGTH + REASON_CODE_LENGTH;

        for field in [self.fragment_offset, self.fragment_length].into_iter().flatten() {
            position = match encode_value(field, buffer, position) {
                Ok(field_end) => field_end,
                Err(error) => return Err(error),
            };
        }

        for time in self.times().iter().flatten() {
            let time_start = position;

            position = match time.encode(&mut buffer[time_start..]) {
                Ok(time_length) => time_start + time_length,
                Err(error) => return Err(error),
            };
        }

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

    fn times(&self) -> [Option<DelayTolerantNetworkingTime>; 5] {
        [self.time_of_receipt, self.time_of_custody_acceptance, self.time_of_forwarding, self.time_of_delivery, self.time_of_deletion]
    }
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
    use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
    use crate::protocol_data_unit::administrative_record::bundle_status_report::BundleStatusReport;
    use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;

    #[test]
    fn encodes_and_decodes_a_bundle_status_report() {
        let mut bundle_status_report = BundleStatusReport::new(StatusReportReasonCode::LifetimeExpired, CreationTimestamp::new(100, 2), EndpointIdentifier::new(b"ipn", b"2.1").unwrap());
        let mut buffer = [0u8; 32];

        bundle_status_report.time_of_receipt = Some(DelayTolerantNetworkingTime::new(5, 6).unwrap());
        bundle_status_report.time_of_deletion = Some(DelayTolerantNetworkingTime::new(7, 8).unwrap());

        let encoded_length = bundle_status_report.encoded_length();

        assert_eq!(bundle_status_report.status_flags(), 0b0001_0001);
        assert_eq!(bundle_status_report.encode(&mut buffer), Ok(encoded_length));
        assert_eq!(&buffer[..encoded_length], b"\x11\x01\x05\x06\x07\x08\x64\x02\x07ipn:2.1");
        assert_eq!(BundleStatusReport::decode(false, &buffer[..encoded_length]), Ok(bundle_status_report));
    }

    #[test]
    fn encodes_and_decodes_the_fragment_fields() {
        let mut bundle_status_report = BundleStatusReport::new(StatusReportReasonCode::Reserved(0x09), CreationTimestamp::new(100, 2), EndpointIdentifier::null());
        let mut buffer = [0u8; 32];

        bundle_status_report.fragment_offset = Some(10);
        bundle_status_report.fragment_length = Some(20);
        bundle_status_report.time_of_delivery = Some(DelayTolerantNetworkingTime::new(5, 6).unwrap());

        let encoded_length = bundle_status_report.encode(&mut buffer).unwrap();

        assert_eq!(&buffer[..6], &[0x08, 0x09, 0x0A, 0x14, 0x05, 0x06]);
        assert_eq!(BundleStatusReport::decode(true, &buffer[..encoded_length]), Ok(bundle_status_report));
    }

    #[test]
    fn rejects_inconsistent_fragment_fields() {
        let mut bundle_status_report = BundleStatusReport::new(StatusReportReasonCode::NoAdditionalInformation, CreationTimestamp::new(0, 0), EndpointIdentifier::null());

        bundle_status_report.fragment_offset = Some(10);
        assert_eq!(bundle_status_report.validate(), Err(AdministrativeRecordError::InconsistentFragmentFields));
    }

    #[test]
    fn rejects_a_mismatched_source_endpoint_identifier_length() {
        assert_eq!(BundleStatusReport::decode(false, b"\x00\x00\x00\x00\x09dtn:none"), Err(AdministrativeRecordError::InvalidLength));
        assert_eq!(BundleStatusReport::decode(false, b"\x00\x00\x00\x00\x07dtn:none"), Err(AdministrativeRecordError::InvalidLength));
        assert!(BundleStatusReport::decode(false, b"\x00\x00\x00\x00\x08dtn:none").is_ok());
        assert_eq!(BundleStatusReport::decode(false, b"\x00"), Err(AdministrativeRecordError::InvalidLength));
    }
}
