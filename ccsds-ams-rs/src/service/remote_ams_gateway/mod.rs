pub mod remote_ams_gateway;
#[cfg(feature = "async")]
pub mod async_remote_ams_gateway;

#[cfg(feature = "async")]
use core::convert::Infallible;

#[cfg(feature = "async")]
use ccsds_io_rs::provider_error::UnhandledError;

use crate::function::RemoteAmsProcedureError;
#[cfg(feature = "async")]
use crate::function::remote_ams_gateway_state::KnownNeighbor;
use crate::function::remote_ams_gateway_state::RemoteAmsGatewayStateError;
use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::assert_invitation_indication::AssertInvitationIndication;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::assert_subscription_indication::AssertSubscriptionIndication;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::cancel_invitation_indication::CancelInvitationIndication;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::cancel_subscription_indication::CancelSubscriptionIndication;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::message_indication::MessageIndication;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::register_indication::RegisterIndication;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::unregister_indication::UnregisterIndication;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteAmsGatewayError<ManagementInformationBaseError> {
    RemoteAmsProcedureError(RemoteAmsProcedureError<ManagementInformationBaseError>),
    RemoteAmsGatewayStateError(RemoteAmsGatewayStateError),
    AsynchronousMessageServiceError(AsynchronousMessageServiceError),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncRemoteAmsGatewayError<ManagementInformationBaseError, LowerError = Infallible, ModuleError = Infallible, InputError = Infallible> {
    RemoteAmsGatewayError(RemoteAmsGatewayError<ManagementInformationBaseError>),
    LowerError(LowerError),
    ModuleError(ModuleError),
    InputError(InputError),
}

#[cfg(feature = "async")]
impl<ManagementInformationBaseError, LowerError, ModuleError, InputError> From<UnhandledError<RemoteAmsGatewayError<ManagementInformationBaseError>, ModuleError>> for AsyncRemoteAmsGatewayError<ManagementInformationBaseError, LowerError, ModuleError, InputError> {
    fn from(unhandled_error: UnhandledError<RemoteAmsGatewayError<ManagementInformationBaseError>, ModuleError>) -> Self {
        match unhandled_error {
            UnhandledError::ProviderError(remote_ams_gateway_error) => AsyncRemoteAmsGatewayError::RemoteAmsGatewayError(remote_ams_gateway_error),
            UnhandledError::UserError(module_error) => AsyncRemoteAmsGatewayError::ModuleError(module_error),
        }
    }
}

/// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
#[cfg(feature = "async")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteAmsGatewayInput<Neighbor, ApplicationData> {
    Declare,
    InsertNeighbor(KnownNeighbor<Neighbor>),
    RemoveNeighbor(Neighbor),
    Terminate,
    MessageIndication(MessageIndication<ApplicationData>),
    AssertSubscriptionIndication(AssertSubscriptionIndication),
    CancelSubscriptionIndication(CancelSubscriptionIndication),
    RegisterIndication(RegisterIndication),
    UnregisterIndication(UnregisterIndication),
    AssertInvitationIndication(AssertInvitationIndication),
    CancelInvitationIndication(CancelInvitationIndication),
}
