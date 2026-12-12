use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

pub mod administrative_record;
pub mod aggregate_custody_signal;
pub mod bundle_status_report;
pub mod custody_signal;
pub mod delay_tolerant_networking_time;
pub mod fill;
pub mod fills;

/// RFC 5050 - 6.1 Administrative Records
pub const RECORD_TYPE_CODE_AND_FLAGS_LENGTH: usize = 1;

/// RFC 5050 - 6.1 Administrative Records
pub const RECORD_TYPE_CODE_SHIFT: u8 = 4;

/// RFC 5050 - 6.1 Administrative Records
pub const RECORD_TYPE_CODE_MASK: u8 = 0b1111_0000;

/// RFC 5050 - 6.1 Administrative Records
pub const RECORD_TYPE_CODE_MAXIMUM: u8 = 0b1111;

/// RFC 5050 - 6.1 Administrative Records
pub const ADMINISTRATIVE_RECORD_FLAGS_MASK: u8 = 0b0000_1111;

/// RFC 5050 - 6.1 Administrative Records
pub const RECORD_TYPE_CODE_BUNDLE_STATUS_REPORT: u8 = 0b0001;

/// RFC 5050 - 6.1 Administrative Records
pub const RECORD_TYPE_CODE_CUSTODY_SIGNAL: u8 = 0b0010;

/// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
pub const RECORD_TYPE_CODE_AGGREGATE_CUSTODY_SIGNAL: u8 = 0b0100;

/// RFC 5050 - 6.1 Administrative Records
pub const ADMINISTRATIVE_RECORD_FLAG_RECORD_IS_FOR_A_FRAGMENT: u8 = 0b0001;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_FLAGS_LENGTH: usize = 1;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const REASON_CODE_LENGTH: usize = 1;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_FLAG_REPORTING_NODE_RECEIVED_BUNDLE: u8 = 0b0000_0001;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_FLAG_REPORTING_NODE_ACCEPTED_CUSTODY_OF_BUNDLE: u8 = 0b0000_0010;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_FLAG_REPORTING_NODE_FORWARDED_THE_BUNDLE: u8 = 0b0000_0100;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_FLAG_REPORTING_NODE_DELIVERED_THE_BUNDLE: u8 = 0b0000_1000;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_FLAG_REPORTING_NODE_DELETED_THE_BUNDLE: u8 = 0b0001_0000;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_REPORT_REASON_CODE_NO_ADDITIONAL_INFORMATION: u8 = 0x00;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_REPORT_REASON_CODE_LIFETIME_EXPIRED: u8 = 0x01;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_REPORT_REASON_CODE_FORWARDED_OVER_UNIDIRECTIONAL_LINK: u8 = 0x02;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_REPORT_REASON_CODE_TRANSMISSION_CANCELED: u8 = 0x03;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_REPORT_REASON_CODE_DEPLETED_STORAGE: u8 = 0x04;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_REPORT_REASON_CODE_DESTINATION_ENDPOINT_IDENTIFIER_UNINTELLIGIBLE: u8 = 0x05;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_REPORT_REASON_CODE_NO_KNOWN_ROUTE_TO_DESTINATION_FROM_HERE: u8 = 0x06;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_REPORT_REASON_CODE_NO_TIMELY_CONTACT_WITH_NEXT_NODE_ON_ROUTE: u8 = 0x07;

/// RFC 5050 - 6.1.1 Bundle Status Reports
pub const STATUS_REPORT_REASON_CODE_BLOCK_UNINTELLIGIBLE: u8 = 0x08;

/// RFC 5050 - 6.1.2 Custody Signals
pub const STATUS_LENGTH: usize = 1;

/// RFC 5050 - 6.1.2 Custody Signals
pub const STATUS_CUSTODY_TRANSFER_SUCCEEDED_MASK: u8 = 0b1000_0000;

/// RFC 5050 - 6.1.2 Custody Signals
pub const STATUS_REASON_CODE_MASK: u8 = 0b0111_1111;

/// RFC 5050 - 6.1.2 Custody Signals
pub const CUSTODY_SIGNAL_REASON_CODE_NO_ADDITIONAL_INFORMATION: u8 = 0x00;

/// RFC 5050 - 6.1.2 Custody Signals
pub const CUSTODY_SIGNAL_REASON_CODE_REDUNDANT_RECEPTION: u8 = 0x03;

/// RFC 5050 - 6.1.2 Custody Signals
pub const CUSTODY_SIGNAL_REASON_CODE_DEPLETED_STORAGE: u8 = 0x04;

/// RFC 5050 - 6.1.2 Custody Signals
pub const CUSTODY_SIGNAL_REASON_CODE_DESTINATION_ENDPOINT_IDENTIFIER_UNINTELLIGIBLE: u8 = 0x05;

/// RFC 5050 - 6.1.2 Custody Signals
pub const CUSTODY_SIGNAL_REASON_CODE_NO_KNOWN_ROUTE_TO_DESTINATION_FROM_HERE: u8 = 0x06;

/// RFC 5050 - 6.1.2 Custody Signals
pub const CUSTODY_SIGNAL_REASON_CODE_NO_TIMELY_CONTACT_WITH_NEXT_NODE_ON_ROUTE: u8 = 0x07;

/// RFC 5050 - 6.1.2 Custody Signals
pub const CUSTODY_SIGNAL_REASON_CODE_BLOCK_UNINTELLIGIBLE: u8 = 0x08;

/// RFC 5050 - 6.1 Administrative Records
pub const NANOSECONDS_PER_SECOND: u64 = 1_000_000_000;

/// RFC 5050 - 6.1 Administrative Records
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordTypeCode {
    BundleStatusReport,
    CustodySignal,
    AggregateCustodySignal,
    Reserved(u8),
}

impl TryFrom<u8> for RecordTypeCode {
    type Error = AdministrativeRecordError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            RECORD_TYPE_CODE_BUNDLE_STATUS_REPORT => Ok(RecordTypeCode::BundleStatusReport),
            RECORD_TYPE_CODE_CUSTODY_SIGNAL => Ok(RecordTypeCode::CustodySignal),
            RECORD_TYPE_CODE_AGGREGATE_CUSTODY_SIGNAL => Ok(RecordTypeCode::AggregateCustodySignal),
            _ if value <= RECORD_TYPE_CODE_MAXIMUM => Ok(RecordTypeCode::Reserved(value)),
            _ => Err(AdministrativeRecordError::InvalidRecordTypeCode),
        }
    }
}

impl From<RecordTypeCode> for u8 {
    fn from(record_type_code: RecordTypeCode) -> Self {
        match record_type_code {
            RecordTypeCode::BundleStatusReport => RECORD_TYPE_CODE_BUNDLE_STATUS_REPORT,
            RecordTypeCode::CustodySignal => RECORD_TYPE_CODE_CUSTODY_SIGNAL,
            RecordTypeCode::AggregateCustodySignal => RECORD_TYPE_CODE_AGGREGATE_CUSTODY_SIGNAL,
            RecordTypeCode::Reserved(value) => value,
        }
    }
}

/// RFC 5050 - 6.1.1 Bundle Status Reports
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusReportReasonCode {
    NoAdditionalInformation,
    LifetimeExpired,
    ForwardedOverUnidirectionalLink,
    TransmissionCanceled,
    DepletedStorage,
    DestinationEndpointIdentifierUnintelligible,
    NoKnownRouteToDestinationFromHere,
    NoTimelyContactWithNextNodeOnRoute,
    BlockUnintelligible,
    Reserved(u8),
}

impl From<u8> for StatusReportReasonCode {
    fn from(value: u8) -> Self {
        match value {
            STATUS_REPORT_REASON_CODE_NO_ADDITIONAL_INFORMATION => StatusReportReasonCode::NoAdditionalInformation,
            STATUS_REPORT_REASON_CODE_LIFETIME_EXPIRED => StatusReportReasonCode::LifetimeExpired,
            STATUS_REPORT_REASON_CODE_FORWARDED_OVER_UNIDIRECTIONAL_LINK => StatusReportReasonCode::ForwardedOverUnidirectionalLink,
            STATUS_REPORT_REASON_CODE_TRANSMISSION_CANCELED => StatusReportReasonCode::TransmissionCanceled,
            STATUS_REPORT_REASON_CODE_DEPLETED_STORAGE => StatusReportReasonCode::DepletedStorage,
            STATUS_REPORT_REASON_CODE_DESTINATION_ENDPOINT_IDENTIFIER_UNINTELLIGIBLE => StatusReportReasonCode::DestinationEndpointIdentifierUnintelligible,
            STATUS_REPORT_REASON_CODE_NO_KNOWN_ROUTE_TO_DESTINATION_FROM_HERE => StatusReportReasonCode::NoKnownRouteToDestinationFromHere,
            STATUS_REPORT_REASON_CODE_NO_TIMELY_CONTACT_WITH_NEXT_NODE_ON_ROUTE => StatusReportReasonCode::NoTimelyContactWithNextNodeOnRoute,
            STATUS_REPORT_REASON_CODE_BLOCK_UNINTELLIGIBLE => StatusReportReasonCode::BlockUnintelligible,
            _ => StatusReportReasonCode::Reserved(value),
        }
    }
}

impl From<StatusReportReasonCode> for u8 {
    fn from(status_report_reason_code: StatusReportReasonCode) -> Self {
        match status_report_reason_code {
            StatusReportReasonCode::NoAdditionalInformation => STATUS_REPORT_REASON_CODE_NO_ADDITIONAL_INFORMATION,
            StatusReportReasonCode::LifetimeExpired => STATUS_REPORT_REASON_CODE_LIFETIME_EXPIRED,
            StatusReportReasonCode::ForwardedOverUnidirectionalLink => STATUS_REPORT_REASON_CODE_FORWARDED_OVER_UNIDIRECTIONAL_LINK,
            StatusReportReasonCode::TransmissionCanceled => STATUS_REPORT_REASON_CODE_TRANSMISSION_CANCELED,
            StatusReportReasonCode::DepletedStorage => STATUS_REPORT_REASON_CODE_DEPLETED_STORAGE,
            StatusReportReasonCode::DestinationEndpointIdentifierUnintelligible => STATUS_REPORT_REASON_CODE_DESTINATION_ENDPOINT_IDENTIFIER_UNINTELLIGIBLE,
            StatusReportReasonCode::NoKnownRouteToDestinationFromHere => STATUS_REPORT_REASON_CODE_NO_KNOWN_ROUTE_TO_DESTINATION_FROM_HERE,
            StatusReportReasonCode::NoTimelyContactWithNextNodeOnRoute => STATUS_REPORT_REASON_CODE_NO_TIMELY_CONTACT_WITH_NEXT_NODE_ON_ROUTE,
            StatusReportReasonCode::BlockUnintelligible => STATUS_REPORT_REASON_CODE_BLOCK_UNINTELLIGIBLE,
            StatusReportReasonCode::Reserved(value) => value,
        }
    }
}

/// RFC 5050 - 6.1.2 Custody Signals
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustodySignalReasonCode {
    NoAdditionalInformation,
    RedundantReception,
    DepletedStorage,
    DestinationEndpointIdentifierUnintelligible,
    NoKnownRouteToDestinationFromHere,
    NoTimelyContactWithNextNodeOnRoute,
    BlockUnintelligible,
    Reserved(u8),
}

impl TryFrom<u8> for CustodySignalReasonCode {
    type Error = AdministrativeRecordError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            CUSTODY_SIGNAL_REASON_CODE_NO_ADDITIONAL_INFORMATION => Ok(CustodySignalReasonCode::NoAdditionalInformation),
            CUSTODY_SIGNAL_REASON_CODE_REDUNDANT_RECEPTION => Ok(CustodySignalReasonCode::RedundantReception),
            CUSTODY_SIGNAL_REASON_CODE_DEPLETED_STORAGE => Ok(CustodySignalReasonCode::DepletedStorage),
            CUSTODY_SIGNAL_REASON_CODE_DESTINATION_ENDPOINT_IDENTIFIER_UNINTELLIGIBLE => Ok(CustodySignalReasonCode::DestinationEndpointIdentifierUnintelligible),
            CUSTODY_SIGNAL_REASON_CODE_NO_KNOWN_ROUTE_TO_DESTINATION_FROM_HERE => Ok(CustodySignalReasonCode::NoKnownRouteToDestinationFromHere),
            CUSTODY_SIGNAL_REASON_CODE_NO_TIMELY_CONTACT_WITH_NEXT_NODE_ON_ROUTE => Ok(CustodySignalReasonCode::NoTimelyContactWithNextNodeOnRoute),
            CUSTODY_SIGNAL_REASON_CODE_BLOCK_UNINTELLIGIBLE => Ok(CustodySignalReasonCode::BlockUnintelligible),
            _ if value <= STATUS_REASON_CODE_MASK => Ok(CustodySignalReasonCode::Reserved(value)),
            _ => Err(AdministrativeRecordError::InvalidReasonCode),
        }
    }
}

impl From<CustodySignalReasonCode> for u8 {
    fn from(custody_signal_reason_code: CustodySignalReasonCode) -> Self {
        match custody_signal_reason_code {
            CustodySignalReasonCode::NoAdditionalInformation => CUSTODY_SIGNAL_REASON_CODE_NO_ADDITIONAL_INFORMATION,
            CustodySignalReasonCode::RedundantReception => CUSTODY_SIGNAL_REASON_CODE_REDUNDANT_RECEPTION,
            CustodySignalReasonCode::DepletedStorage => CUSTODY_SIGNAL_REASON_CODE_DEPLETED_STORAGE,
            CustodySignalReasonCode::DestinationEndpointIdentifierUnintelligible => CUSTODY_SIGNAL_REASON_CODE_DESTINATION_ENDPOINT_IDENTIFIER_UNINTELLIGIBLE,
            CustodySignalReasonCode::NoKnownRouteToDestinationFromHere => CUSTODY_SIGNAL_REASON_CODE_NO_KNOWN_ROUTE_TO_DESTINATION_FROM_HERE,
            CustodySignalReasonCode::NoTimelyContactWithNextNodeOnRoute => CUSTODY_SIGNAL_REASON_CODE_NO_TIMELY_CONTACT_WITH_NEXT_NODE_ON_ROUTE,
            CustodySignalReasonCode::BlockUnintelligible => CUSTODY_SIGNAL_REASON_CODE_BLOCK_UNINTELLIGIBLE,
            CustodySignalReasonCode::Reserved(value) => value,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdministrativeRecordError {
    InvalidLength,
    InvalidRecordTypeCode,
    ReservedRecordTypeCode,
    InvalidReasonCode,
    InvalidNanoseconds,
    InconsistentFragmentFields,
    AggregateCustodySignalIsForAFragment,
    InvalidFill,
    MissingFill,
    EndpointIdentifierError(EndpointIdentifierError),
    SelfDelimitingNumericValueError(SelfDelimitingNumericValueError),
}
