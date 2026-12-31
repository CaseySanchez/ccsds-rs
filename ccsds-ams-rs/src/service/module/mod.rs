pub mod module;
#[cfg(feature = "async")]
pub mod async_module;

#[cfg(feature = "async")]
use core::convert::Infallible;
use core::time::Duration;

#[cfg(feature = "async")]
use ccsds_io_rs::provider_error::UnhandledError;

use crate::function::MetaAmsProcedureError;
use crate::function::message_transmission_procedure::MessageTransmissionProcedureError;
use crate::function::module_state::ModuleStateError;
use crate::function::receive_procedure::ReceiveProcedureError;
use crate::function::remote_ams_private_message_transmission_procedure::RemoteAmsPrivateMessageTransmissionProcedureError;
use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::announce_request::AnnounceRequest;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::assert_invitation_request::AssertInvitationRequest;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::assert_subscription_request::AssertSubscriptionRequest;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::cancel_invitation_request::CancelInvitationRequest;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::cancel_subscription_request::CancelSubscriptionRequest;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::publish_request::PublishRequest;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::query_request::QueryRequest;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::register_request::RegisterRequest;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::reply_request::ReplyRequest;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::send_request::SendRequest;
#[cfg(feature = "async")]
use crate::service::asynchronous_message_service::unregister_request::UnregisterRequest;

/// CCSDS 735.1-B-1 - 4.3.5 Query
pub trait Clock {
    /// CCSDS 735.1-B-1 - 4.3.5 Query
    fn now(&self) -> Duration;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleError<ManagementInformationBaseError> {
    ModuleStateError(ModuleStateError),
    AsynchronousMessageServiceError(AsynchronousMessageServiceError),
    MessageTransmissionProcedureError(MessageTransmissionProcedureError<ManagementInformationBaseError>),
    RemoteAmsPrivateMessageTransmissionProcedureError(RemoteAmsPrivateMessageTransmissionProcedureError<ManagementInformationBaseError>),
    ReceiveProcedureError(ReceiveProcedureError<ManagementInformationBaseError>),
    MetaAmsProcedureError(MetaAmsProcedureError<ManagementInformationBaseError>),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncModuleError<ManagementInformationBaseError, LowerError = Infallible, MetaAmsLowerError = Infallible, UserError = Infallible, InputError = Infallible> {
    ModuleError(ModuleError<ManagementInformationBaseError>),
    LowerError(LowerError),
    MetaAmsLowerError(MetaAmsLowerError),
    UserError(UserError),
    InputError(InputError),
}

#[cfg(feature = "async")]
impl<ManagementInformationBaseError, LowerError, MetaAmsLowerError, UserError, InputError> From<UnhandledError<ModuleError<ManagementInformationBaseError>, UserError>> for AsyncModuleError<ManagementInformationBaseError, LowerError, MetaAmsLowerError, UserError, InputError> {
    fn from(unhandled_error: UnhandledError<ModuleError<ManagementInformationBaseError>, UserError>) -> Self {
        match unhandled_error {
            UnhandledError::ProviderError(module_error) => AsyncModuleError::ModuleError(module_error),
            UnhandledError::UserError(user_error) => AsyncModuleError::UserError(user_error),
        }
    }
}

/// CCSDS 735.1-B-1 - 3.1.1 Summary of Primitives
#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleInput<'a, ApplicationData> {
    RegisterRequest(RegisterRequest<'a>),
    UnregisterRequest(UnregisterRequest),
    AssertInvitationRequest(AssertInvitationRequest),
    CancelInvitationRequest(CancelInvitationRequest),
    AssertSubscriptionRequest(AssertSubscriptionRequest),
    CancelSubscriptionRequest(CancelSubscriptionRequest),
    PublishRequest(PublishRequest<ApplicationData>),
    SendRequest(SendRequest<ApplicationData>),
    QueryRequest(QueryRequest<ApplicationData>),
    ReplyRequest(ReplyRequest<ApplicationData>),
    AnnounceRequest(AnnounceRequest<ApplicationData>),
}
