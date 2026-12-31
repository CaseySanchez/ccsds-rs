use core::convert::Infallible;
use core::time::Duration;

#[cfg(feature = "async")]
use ccsds_io_rs::provider_error::UnhandledError;

use crate::function::ProcedureError;
use crate::function::licklider_transmission_protocol_authentication::LickliderTransmissionProtocolAuthenticationError;
use crate::function::service_data_aggregation::ServiceDataAggregationError;
use crate::service::licklider_transmission_protocol_service::Indication;
use crate::service::service_data_aggregation_service::service_data_aggregation_indication::ServiceDataAggregationIndication;
use crate::service::underlying_communication_protocol_service::segment_request::SegmentRequest;
#[cfg(feature = "async")]
use crate::service::licklider_transmission_protocol_service::cancel_reception_request::CancelReceptionRequest;
#[cfg(feature = "async")]
use crate::service::licklider_transmission_protocol_service::cancel_transmission_request::CancelTransmissionRequest;
#[cfg(feature = "async")]
use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;
#[cfg(feature = "async")]
use crate::service::service_data_aggregation_service::service_data_aggregation_transmission_request::ServiceDataAggregationTransmissionRequest;

pub mod engine;
#[cfg(feature = "async")]
pub mod async_engine;

/// RFC 5326 - 6.2 Start Checkpoint Timer
pub trait Clock {
    /// RFC 5326 - 6.2 Start Checkpoint Timer
    fn now(&self) -> Duration;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineError<CryptographyError = Infallible> {
    ProcedureError(ProcedureError),
    LickliderTransmissionProtocolAuthenticationError(LickliderTransmissionProtocolAuthenticationError<CryptographyError>),
    ServiceDataAggregationError(ServiceDataAggregationError),
}

/// RFC 5326 - 6 Internal Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineOutput<'a, Address> {
    SegmentRequest(SegmentRequest<'a, Address>),
    Indication(Indication<'a>),
    ServiceDataAggregationIndication(ServiceDataAggregationIndication<Indication<'a>>),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncEngineError<CryptographyError = Infallible, LowerError = Infallible, UserError = Infallible, InputError = Infallible> {
    EngineError(EngineError<CryptographyError>),
    LowerError(LowerError),
    UserError(UserError),
    InputError(InputError),
}

#[cfg(feature = "async")]
impl<CryptographyError, LowerError, UserError, InputError> From<UnhandledError<EngineError<CryptographyError>, UserError>> for AsyncEngineError<CryptographyError, LowerError, UserError, InputError> {
    fn from(unhandled_error: UnhandledError<EngineError<CryptographyError>, UserError>) -> Self {
        match unhandled_error {
            UnhandledError::ProviderError(engine_error) => AsyncEngineError::EngineError(engine_error),
            UnhandledError::UserError(user_error) => AsyncEngineError::UserError(user_error),
        }
    }
}

/// RFC 5326 - 6 Internal Procedures
#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineInput<ClientServiceData> {
    TransmissionRequest(TransmissionRequest<ClientServiceData>),
    ServiceDataAggregationTransmissionRequest(ServiceDataAggregationTransmissionRequest<ClientServiceData>),
    CancelTransmissionRequest(CancelTransmissionRequest),
    CancelReceptionRequest(CancelReceptionRequest),
    StartTransmission(u64),
    StopTransmission(u64),
    StartReception(u64),
    StopReception(u64),
}
