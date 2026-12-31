#[cfg(feature = "async")]
use core::convert::Infallible;

#[cfg(feature = "async")]
use ccsds_io_rs::provider_error::UnhandledError;

use crate::service::bundle_protocol_service::BundleProtocolServiceError;
use crate::service::bundle_protocol_service::ClassOfService;
use crate::service::bundle_protocol_service::send_request::SendRequest;
use crate::service::delay_tolerant_payload_conditioning_service::UserApplicationIndication;
use crate::service::delay_tolerant_payload_conditioning_service::fault_indication::FaultIndication;
use crate::service::delay_tolerant_payload_conditioning_service::item_indication::ItemIndication;
#[cfg(feature = "async")]
use crate::service::delay_tolerant_payload_conditioning_service::register_request::RegisterRequest;
#[cfg(feature = "async")]
use crate::service::delay_tolerant_payload_conditioning_service::send_request;
#[cfg(feature = "async")]
use crate::service::delay_tolerant_payload_conditioning_service::unregister_request::UnregisterRequest;

pub mod delay_tolerant_payload_conditioning_entity;
#[cfg(feature = "async")]
pub mod async_delay_tolerant_payload_conditioning_entity;

/// CCSDS 734.2-B-1 - E3.10.2 Acknowledgment
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcknowledgmentTransmissionParameters {
    pub lifetime: u64,
    pub class_of_service: ClassOfService,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DelayTolerantPayloadConditioningEntityError {
    BundleProtocolServiceError(BundleProtocolServiceError),
}

/// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DelayTolerantPayloadConditioningEntityOutput<'a> {
    SendRequest(SendRequest<'a, &'a [u8]>),
    ItemIndication(UserApplicationIndication<ItemIndication<'a, &'a [u8]>>),
    FaultIndication(FaultIndication),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncDelayTolerantPayloadConditioningEntityError<LowerError = Infallible, UserError = Infallible, InputError = Infallible> {
    DelayTolerantPayloadConditioningEntityError(DelayTolerantPayloadConditioningEntityError),
    LowerError(LowerError),
    UserError(UserError),
    InputError(InputError),
}

#[cfg(feature = "async")]
impl<LowerError, UserError, InputError> From<UnhandledError<DelayTolerantPayloadConditioningEntityError, UserError>> for AsyncDelayTolerantPayloadConditioningEntityError<LowerError, UserError, InputError> {
    fn from(unhandled_error: UnhandledError<DelayTolerantPayloadConditioningEntityError, UserError>) -> Self {
        match unhandled_error {
            UnhandledError::ProviderError(delay_tolerant_payload_conditioning_entity_error) => AsyncDelayTolerantPayloadConditioningEntityError::DelayTolerantPayloadConditioningEntityError(delay_tolerant_payload_conditioning_entity_error),
            UnhandledError::UserError(user_error) => AsyncDelayTolerantPayloadConditioningEntityError::UserError(user_error),
        }
    }
}

/// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DelayTolerantPayloadConditioningEntityInput<'a, ApplicationDataItem> {
    RegisterRequest(RegisterRequest),
    UnregisterRequest(UnregisterRequest),
    SendRequest(send_request::SendRequest<'a, ApplicationDataItem>),
}
