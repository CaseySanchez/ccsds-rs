use crate::function::user_operation::UserOperationError;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportCode;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::TraceControlFlag;
use crate::service::cfdp_service::CfdpServiceError;
use crate::service::cfdp_service::put_request::PutRequest;

pub mod relaying_procedure;
pub mod reporting_procedure;
pub mod transmission_initiation_procedure;

/// CCSDS 727.0-B-5 - B2.4.1 General
pub const INTERMEDIATE_DESTINATION_FILE_NAME_EXTENSION: &[u8] = b".sfo";

/// The reasons an SFO procedure cannot be applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreAndForwardOverlayError {
    NoRoute,
    LocalDestination,
    InvalidRequestLabel,
    MissingTransmissionMode,
    FileNameTooLong,
    UserOperationError(UserOperationError),
    CfdpServiceError(CfdpServiceError),
}

/// CCSDS 727.0-B-5 - B2.5 Relaying an SFO Transmission File Data Unit
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relaying<'a> {
    LocalDestination,
    Relay(PutRequest<'a>),
    FinalDelivery(PutRequest<'a>),
    Report(ReportCode),
}

/// CCSDS 727.0-B-5 - B2.6 SFO Reporting
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportDestinations {
    pub source: bool,
    pub destination: bool,
}

impl ReportDestinations {
    /// CCSDS 727.0-B-5 - B2.5 Relaying an SFO Transmission File Data Unit
    pub fn new(report_code: ReportCode, trace_control_flag: TraceControlFlag) -> Self {
        match report_code {
            ReportCode::RelayTransactionFailed => Self { source: true, destination: true },
            ReportCode::RelayTransactionSucceeded => Self {
                source: matches!(trace_control_flag, TraceControlFlag::TraceTowardSourceOnly | TraceControlFlag::TraceInBothDirections),
                destination: matches!(trace_control_flag, TraceControlFlag::TraceTowardDestinationOnly | TraceControlFlag::TraceInBothDirections),
            },
            _ => Self { source: true, destination: false },
        }
    }
}

/// CCSDS 727.0-B-5 - B2.6.2 SFO Report
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FinalDeliveryResult {
    pub condition_code: ConditionCode,
    pub delivery_code: DeliveryCode,
    pub file_status: FileStatus,
}

#[cfg(test)]
mod test {
    use crate::function::store_and_forward_overlay::ReportDestinations;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportCode;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::TraceControlFlag;

    #[test]
    fn traces_relay_success_only_when_requested() {
        for (trace_control_flag, source, destination) in [
            (TraceControlFlag::NoTraceRequested, false, false),
            (TraceControlFlag::TraceTowardSourceOnly, true, false),
            (TraceControlFlag::TraceTowardDestinationOnly, false, true),
            (TraceControlFlag::TraceInBothDirections, true, true),
        ] {
            assert_eq!(ReportDestinations::new(ReportCode::RelayTransactionSucceeded, trace_control_flag), ReportDestinations { source, destination });
            assert_eq!(ReportDestinations::new(ReportCode::RelayTransactionFailed, trace_control_flag), ReportDestinations { source: true, destination: true });
            assert_eq!(ReportDestinations::new(ReportCode::RoutingFailed, trace_control_flag), ReportDestinations { source: true, destination: false });
            assert_eq!(ReportDestinations::new(ReportCode::FinalFileDeliveryTransactionCompleted, trace_control_flag), ReportDestinations { source: true, destination: false });
        }
    }
}
