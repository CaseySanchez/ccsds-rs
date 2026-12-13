use core::convert::Infallible;

use crate::function::ProcedureError;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;

pub mod bundle_protocol_agent;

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
pub enum BundleProtocolAgentError<UserError = Infallible, ConvergenceLayerError = Infallible> {
    ProcedureError(ProcedureError),
    UserError(UserError),
    ConvergenceLayerError(ConvergenceLayerError),
}
