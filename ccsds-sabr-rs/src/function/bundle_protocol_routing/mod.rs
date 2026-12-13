pub mod bundle_protocol_routing;

use crate::function::ContactGraphRoutingError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BundleProtocolRoutingError {
    InvalidDestination,
    ReservedPriority,
    ContactGraphRoutingError(ContactGraphRoutingError),
}
