#[cfg(feature = "async")]
use core::convert::Infallible;

#[cfg(feature = "async")]
use ccsds_io_rs::provider_error::UnhandledError;

use crate::function::ProcedureError;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::service::bundle_protocol_service::bundle_delivery_indication::BundleDeliveryIndication;
#[cfg(feature = "async")]
use crate::service::bundle_protocol_service::cancel_request::CancelRequest;
#[cfg(feature = "async")]
use crate::service::bundle_protocol_service::change_registration_state_request::ChangeRegistrationStateRequest;
#[cfg(feature = "async")]
use crate::service::bundle_protocol_service::deregister_request::DeregisterRequest;
#[cfg(feature = "async")]
use crate::service::bundle_protocol_service::poll_request::PollRequest;
#[cfg(feature = "async")]
use crate::service::bundle_protocol_service::register_request::RegisterRequest;
#[cfg(feature = "async")]
use crate::service::bundle_protocol_service::send_request::SendRequest;

pub mod bundle_protocol_agent;
#[cfg(feature = "async")]
pub mod async_bundle_protocol_agent;

/// CCSDS 734.2-B-1 - 3.4 Use of Time in Section 6.1 of RFC 5050
pub trait Clock {
    /// CCSDS 734.2-B-1 - 3.4 Use of Time in Section 6.1 of RFC 5050
    fn now(&self) -> DelayTolerantNetworkingTime;
}

/// RFC 5050 - 7.2 Summary of Convergence Layer Services
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConvergenceLayerRequest<'a, Neighbor> {
    pub neighbor: Neighbor,
    pub bundle: &'a [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BundleProtocolAgentError {
    ProcedureError(ProcedureError),
}

/// RFC 5050 - 5 Bundle Processing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BundleProtocolAgentOutput<'a, Neighbor> {
    ConvergenceLayerRequest(ConvergenceLayerRequest<'a, Neighbor>),
    BundleDeliveryIndication(BundleDeliveryIndication<'a, &'a [u8]>),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncBundleProtocolAgentError<LowerError = Infallible, UserError = Infallible, InputError = Infallible> {
    BundleProtocolAgentError(BundleProtocolAgentError),
    LowerError(LowerError),
    UserError(UserError),
    InputError(InputError),
}

#[cfg(feature = "async")]
impl<LowerError, UserError, InputError> From<UnhandledError<BundleProtocolAgentError, UserError>> for AsyncBundleProtocolAgentError<LowerError, UserError, InputError> {
    fn from(unhandled_error: UnhandledError<BundleProtocolAgentError, UserError>) -> Self {
        match unhandled_error {
            UnhandledError::ProviderError(bundle_protocol_agent_error) => AsyncBundleProtocolAgentError::BundleProtocolAgentError(bundle_protocol_agent_error),
            UnhandledError::UserError(user_error) => AsyncBundleProtocolAgentError::UserError(user_error),
        }
    }
}

/// RFC 5050 - 5 Bundle Processing
#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BundleProtocolAgentInput<'a, ApplicationDataUnit> {
    RegisterRequest(RegisterRequest),
    DeregisterRequest(DeregisterRequest),
    ChangeRegistrationStateRequest(ChangeRegistrationStateRequest),
    SendRequest(SendRequest<'a, ApplicationDataUnit>),
    CancelRequest(CancelRequest),
    PollRequest(PollRequest),
}
