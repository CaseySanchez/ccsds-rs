pub mod remote_ams_gateway;

use core::convert::Infallible;

use crate::function::RemoteAmsProcedureError;
use crate::function::remote_ams_gateway_state::RemoteAmsGatewayStateError;
use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteAmsGatewayError<ManagementInformationBaseError, LocalModuleError = Infallible> {
    RemoteAmsProcedureError(RemoteAmsProcedureError<ManagementInformationBaseError>),
    RemoteAmsGatewayStateError(RemoteAmsGatewayStateError),
    AsynchronousMessageServiceError(AsynchronousMessageServiceError),
    TransmissionFailed,
    LocalModuleError(LocalModuleError),
}
