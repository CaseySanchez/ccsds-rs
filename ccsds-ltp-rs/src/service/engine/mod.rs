use core::convert::Infallible;
use core::time::Duration;

use crate::function::ProcedureError;
use crate::function::licklider_transmission_protocol_authentication::LickliderTransmissionProtocolAuthenticationError;
use crate::function::service_data_aggregation::ServiceDataAggregationError;

pub mod engine;

/// RFC 5326 - 6.2 Start Checkpoint Timer
pub trait Clock {
    /// RFC 5326 - 6.2 Start Checkpoint Timer
    fn now(&self) -> Duration;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineError<UserError = Infallible, LowerLayerError = Infallible, CryptographyError = Infallible> {
    ProcedureError(ProcedureError),
    LickliderTransmissionProtocolAuthenticationError(LickliderTransmissionProtocolAuthenticationError<CryptographyError>),
    ServiceDataAggregationError(ServiceDataAggregationError),
    UserError(UserError),
    LowerLayerError(LowerLayerError),
}
