use crate::function::transaction::TransactionError;
use crate::protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnitError;

pub mod checksum_procedure;
pub mod cyclic_redundancy_check_procedure;
pub mod fault_handling_procedure;
pub mod filestore_procedure;
pub mod inactivity_monitor_procedure;
pub mod keep_alive_procedure;
pub mod link_state_change_procedure;
pub mod lost_segment_detection_procedure;
pub mod management_information_base;
pub mod notice_of_cancellation_procedure;
pub mod notice_of_completion_procedure;
pub mod notice_of_suspension_procedure;
pub mod positive_acknowledgment_procedure;
pub mod protocol_data_unit_forwarding_procedure;
pub mod protocol_data_unit_generation_procedure;
pub mod report_procedure;
pub mod resume_procedure;
pub mod store_and_forward_overlay;
pub mod transaction;
pub mod transaction_start_notification_procedure;
pub mod user_operation;
pub mod virtual_filestore;
#[cfg(test)]
pub(crate) mod test_support;

/// The reasons a procedure cannot be applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcedureError {
    SendingTransactionPoolFull,
    ReceivingTransactionPoolFull,
    RemoteEntityPoolFull,
    TransactionError(TransactionError),
    CfdpProtocolDataUnitError(CfdpProtocolDataUnitError),
    TransmissionBufferTooSmall,
    UnknownTransaction,
    UnknownRemoteEntity,
    UnsupportedProtocolVersion,
    InvalidTransactionParameter,
    InvalidIdentifierLength,
    UnexpectedVirtualFilestoreResult,
    FilestoreResponseTooLong,
    InvalidStatusCode,
}
