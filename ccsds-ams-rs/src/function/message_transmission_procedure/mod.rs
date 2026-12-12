pub mod message_transmission_procedure;

use crate::function::ApplicationAmsMessageConstructionError;
use crate::service::asynchronous_message_service::FaultExpression;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageTransmissionProcedureError<ManagementInformationBaseError> {
    Fault(FaultExpression),
    UnknownNotedModule,
    ApplicationAmsMessageConstructionError(ApplicationAmsMessageConstructionError<ManagementInformationBaseError>),
}
