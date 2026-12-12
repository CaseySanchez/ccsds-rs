pub mod module;

use core::convert::Infallible;
use core::time::Duration;

use crate::function::MetaAmsProcedureError;
use crate::function::message_transmission_procedure::MessageTransmissionProcedureError;
use crate::function::module_state::ModuleStateError;
use crate::function::receive_procedure::ReceiveProcedureError;
use crate::function::remote_ams_private_message_transmission_procedure::RemoteAmsPrivateMessageTransmissionProcedureError;
use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;

/// CCSDS 735.1-B-1 - 4.3.5 Query
pub trait Clock {
    fn now(&self) -> Duration;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleError<ManagementInformationBaseError, UserError = Infallible> {
    ModuleStateError(ModuleStateError),
    AsynchronousMessageServiceError(AsynchronousMessageServiceError),
    MessageTransmissionProcedureError(MessageTransmissionProcedureError<ManagementInformationBaseError>),
    RemoteAmsPrivateMessageTransmissionProcedureError(RemoteAmsPrivateMessageTransmissionProcedureError<ManagementInformationBaseError>),
    ReceiveProcedureError(ReceiveProcedureError<ManagementInformationBaseError>),
    MetaAmsProcedureError(MetaAmsProcedureError<ManagementInformationBaseError>),
    UserError(UserError),
}
