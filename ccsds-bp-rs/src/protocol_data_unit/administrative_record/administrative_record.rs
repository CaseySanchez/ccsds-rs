use crate::protocol_data_unit::administrative_record::ADMINISTRATIVE_RECORD_FLAGS_MASK;
use crate::protocol_data_unit::administrative_record::ADMINISTRATIVE_RECORD_FLAG_RECORD_IS_FOR_A_FRAGMENT;
use crate::protocol_data_unit::administrative_record::AdministrativeRecordError;
use crate::protocol_data_unit::administrative_record::RECORD_TYPE_CODE_AND_FLAGS_LENGTH;
use crate::protocol_data_unit::administrative_record::RECORD_TYPE_CODE_MASK;
use crate::protocol_data_unit::administrative_record::RECORD_TYPE_CODE_SHIFT;
use crate::protocol_data_unit::administrative_record::RecordTypeCode;
use crate::protocol_data_unit::administrative_record::aggregate_custody_signal::AggregateCustodySignal;
use crate::protocol_data_unit::administrative_record::bundle_status_report::BundleStatusReport;
use crate::protocol_data_unit::administrative_record::custody_signal::CustodySignal;

/// RFC 5050 - 6.1 Administrative Records
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdministrativeRecord<'a> {
    BundleStatusReport(BundleStatusReport<'a>),
    CustodySignal(CustodySignal<'a>),
    AggregateCustodySignal(AggregateCustodySignal<'a>),
}

impl<'a> AdministrativeRecord<'a> {
    /// RFC 5050 - 6.1 Administrative Records
    pub fn decode(buffer: &'a [u8]) -> Result<Self, AdministrativeRecordError> {
        if buffer.len() < RECORD_TYPE_CODE_AND_FLAGS_LENGTH {
            return Err(AdministrativeRecordError::InvalidLength);
        }

        let mut record_type_code = 0u8;
        let mut administrative_record_flags = 0u8;

        record_type_code |= (buffer[0] & RECORD_TYPE_CODE_MASK) >> RECORD_TYPE_CODE_SHIFT;
        administrative_record_flags |= buffer[0] & ADMINISTRATIVE_RECORD_FLAGS_MASK;

        let record_is_for_a_fragment = administrative_record_flags & ADMINISTRATIVE_RECORD_FLAG_RECORD_IS_FOR_A_FRAGMENT != 0;
        let record_content_start = RECORD_TYPE_CODE_AND_FLAGS_LENGTH;
        let record_content = &buffer[record_content_start..];

        let record_type_code = match RecordTypeCode::try_from(record_type_code) {
            Ok(record_type_code) => record_type_code,
            Err(_) => unreachable!(),
        };

        match record_type_code {
            RecordTypeCode::BundleStatusReport => match BundleStatusReport::decode(record_is_for_a_fragment, record_content) {
                Ok(bundle_status_report) => Ok(AdministrativeRecord::BundleStatusReport(bundle_status_report)),
                Err(error) => Err(error),
            },
            RecordTypeCode::CustodySignal => match CustodySignal::decode(record_is_for_a_fragment, record_content) {
                Ok(custody_signal) => Ok(AdministrativeRecord::CustodySignal(custody_signal)),
                Err(error) => Err(error),
            },
            RecordTypeCode::AggregateCustodySignal => {
                if record_is_for_a_fragment {
                    return Err(AdministrativeRecordError::AggregateCustodySignalIsForAFragment);
                }

                match AggregateCustodySignal::decode(record_content) {
                    Ok(aggregate_custody_signal) => Ok(AdministrativeRecord::AggregateCustodySignal(aggregate_custody_signal)),
                    Err(error) => Err(error),
                }
            },
            RecordTypeCode::Reserved(_) => Err(AdministrativeRecordError::ReservedRecordTypeCode),
        }
    }

    /// RFC 5050 - 6.1 Administrative Records
    pub fn record_type_code(&self) -> RecordTypeCode {
        match self {
            AdministrativeRecord::BundleStatusReport(_) => RecordTypeCode::BundleStatusReport,
            AdministrativeRecord::CustodySignal(_) => RecordTypeCode::CustodySignal,
            AdministrativeRecord::AggregateCustodySignal(_) => RecordTypeCode::AggregateCustodySignal,
        }
    }

    /// RFC 5050 - 6.1 Administrative Records
    pub fn record_is_for_a_fragment(&self) -> bool {
        match self {
            AdministrativeRecord::BundleStatusReport(bundle_status_report) => bundle_status_report.fragment_offset.is_some(),
            AdministrativeRecord::CustodySignal(custody_signal) => custody_signal.fragment_offset.is_some(),
            AdministrativeRecord::AggregateCustodySignal(_) => false,
        }
    }

    /// RFC 5050 - 6.1 Administrative Records
    pub fn validate(&self) -> Result<(), AdministrativeRecordError> {
        match self {
            AdministrativeRecord::BundleStatusReport(bundle_status_report) => bundle_status_report.validate(),
            AdministrativeRecord::CustodySignal(custody_signal) => custody_signal.validate(),
            AdministrativeRecord::AggregateCustodySignal(aggregate_custody_signal) => aggregate_custody_signal.validate(),
        }
    }

    /// RFC 5050 - 6.1 Administrative Records
    pub fn encoded_length(&self) -> usize {
        let record_content_length = match self {
            AdministrativeRecord::BundleStatusReport(bundle_status_report) => bundle_status_report.encoded_length(),
            AdministrativeRecord::CustodySignal(custody_signal) => custody_signal.encoded_length(),
            AdministrativeRecord::AggregateCustodySignal(aggregate_custody_signal) => aggregate_custody_signal.encoded_length(),
        };

        RECORD_TYPE_CODE_AND_FLAGS_LENGTH + record_content_length
    }

    /// RFC 5050 - 6.1 Administrative Records
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, AdministrativeRecordError> {
        if buffer.len() < RECORD_TYPE_CODE_AND_FLAGS_LENGTH {
            return Err(AdministrativeRecordError::InvalidLength);
        }

        let record_type_code = u8::from(self.record_type_code());
        let mut administrative_record_flags = 0u8;

        if self.record_is_for_a_fragment() {
            administrative_record_flags |= ADMINISTRATIVE_RECORD_FLAG_RECORD_IS_FOR_A_FRAGMENT;
        }

        buffer[0] = (record_type_code << RECORD_TYPE_CODE_SHIFT) | administrative_record_flags;

        let record_content_start = RECORD_TYPE_CODE_AND_FLAGS_LENGTH;

        let record_content_length = match self {
            AdministrativeRecord::BundleStatusReport(bundle_status_report) => bundle_status_report.encode(&mut buffer[record_content_start..]),
            AdministrativeRecord::CustodySignal(custody_signal) => custody_signal.encode(&mut buffer[record_content_start..]),
            AdministrativeRecord::AggregateCustodySignal(aggregate_custody_signal) => aggregate_custody_signal.encode(&mut buffer[record_content_start..]),
        };

        match record_content_length {
            Ok(record_content_length) => Ok(record_content_start + record_content_length),
            Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::administrative_record::AdministrativeRecordError;
    use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
    use crate::protocol_data_unit::administrative_record::RecordTypeCode;
    use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
    use crate::protocol_data_unit::administrative_record::administrative_record::AdministrativeRecord;
    use crate::protocol_data_unit::administrative_record::aggregate_custody_signal::AggregateCustodySignal;
    use crate::protocol_data_unit::administrative_record::bundle_status_report::BundleStatusReport;
    use crate::protocol_data_unit::administrative_record::custody_signal::CustodySignal;
    use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
    use crate::protocol_data_unit::administrative_record::fill::Fill;
    use crate::protocol_data_unit::administrative_record::fills::Fills;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;

    #[test]
    fn encodes_and_decodes_each_record_type() {
        let mut bundle_status_report = BundleStatusReport::new(StatusReportReasonCode::NoAdditionalInformation, CreationTimestamp::new(1, 2), EndpointIdentifier::null());

        bundle_status_report.fragment_offset = Some(1);
        bundle_status_report.fragment_length = Some(2);

        let custody_signal = CustodySignal::new(true, CustodySignalReasonCode::NoAdditionalInformation, DelayTolerantNetworkingTime::new(1, 0).unwrap(), CreationTimestamp::new(1, 2), EndpointIdentifier::null());
        let fills = [Fill::new(1, 1)];
        let aggregate_custody_signal = AggregateCustodySignal::new(true, CustodySignalReasonCode::NoAdditionalInformation, Fills::Decoded(&fills));
        let cases = [
            (AdministrativeRecord::BundleStatusReport(bundle_status_report), 0x11, RecordTypeCode::BundleStatusReport),
            (AdministrativeRecord::CustodySignal(custody_signal), 0x20, RecordTypeCode::CustodySignal),
            (AdministrativeRecord::AggregateCustodySignal(aggregate_custody_signal), 0x40, RecordTypeCode::AggregateCustodySignal),
        ];

        for (administrative_record, header, record_type_code) in cases {
            let mut buffer = [0u8; 32];
            let encoded_length = administrative_record.encoded_length();

            assert_eq!(administrative_record.record_type_code(), record_type_code);
            assert_eq!(administrative_record.encode(&mut buffer), Ok(encoded_length));
            assert_eq!(buffer[0], header);
            assert_eq!(AdministrativeRecord::decode(&buffer[..encoded_length]), Ok(administrative_record));
            assert_eq!(administrative_record.validate(), Ok(()));
        }
    }

    #[test]
    fn rejects_reserved_record_types() {
        assert_eq!(AdministrativeRecord::decode(&[0x30]), Err(AdministrativeRecordError::ReservedRecordTypeCode));
        assert_eq!(AdministrativeRecord::decode(&[]), Err(AdministrativeRecordError::InvalidLength));
        assert_eq!(RecordTypeCode::try_from(0x10), Err(AdministrativeRecordError::InvalidRecordTypeCode));
    }

    #[test]
    fn rejects_an_aggregate_custody_signal_for_a_fragment() {
        assert_eq!(AdministrativeRecord::decode(&[0x41, 0x80, 0x01, 0x01]), Err(AdministrativeRecordError::AggregateCustodySignalIsForAFragment));
    }
}
