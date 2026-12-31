use crate::service::cfdp_service::CfdpServiceError;

pub mod directory_operation;
pub mod proxy_operation;
pub mod remote_resume_operation;
pub mod remote_status_report_operation;
pub mod remote_suspend_operation;
pub mod suspension_order_queue;
pub mod user_operation_message;
pub mod user_operation_storage;
#[cfg(test)]
pub(crate) mod test_support;

/// The reasons a user operation cannot be performed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserOperationError {
    BufferTooSmall,
    MessageTooLong,
    MessageToUserPoolFull,
    FilestoreRequestPoolFull,
    FaultHandlerOverridePoolFull,
    ProxyTransactionPoolFull,
    SuspensionOrderPoolFull,
    CfdpServiceError(CfdpServiceError),
}
