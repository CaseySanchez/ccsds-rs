pub mod remote_ams_gateway;
#[cfg(feature = "async")]
pub mod async_remote_ams_gateway;

#[cfg(feature = "async")]
use core::convert::Infallible;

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
