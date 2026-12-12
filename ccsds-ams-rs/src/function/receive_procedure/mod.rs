pub mod receive_procedure;

use crate::protocol_data_unit::application_ams_message::ApplicationAmsMessageError;
use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
use crate::service::asynchronous_message_service::FaultExpression;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiveProcedureError<ManagementInformationBaseError> {
    Fault(FaultExpression),
    InvalidApplicationDataLength,
    ApplicationAmsMessageError(ApplicationAmsMessageError),
    AsynchronousMessageServiceError(AsynchronousMessageServiceError),
    ManagementInformationBaseError(ManagementInformationBaseError),
}
