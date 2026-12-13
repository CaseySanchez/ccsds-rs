use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
use crate::service::bundle_protocol_service::DeliveryFailureAction;
use crate::service::bundle_protocol_service::LocalBundleIdentifier;
use crate::service::bundle_protocol_service::RegistrationState;

pub mod bundle_protocol_agent_state;

/// RFC 5050 - 3.1 Definitions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetentionConstraints {
    pub dispatch_pending: bool,
    pub forward_pending: bool,
    pub custody_accepted: bool,
    pub reassembly_pending: bool,
}

impl RetentionConstraints {
    /// RFC 5050 - 5.14 Discarding a Bundle
    pub fn is_empty(&self) -> bool {
        !self.dispatch_pending && !self.forward_pending && !self.custody_accepted && !self.reassembly_pending
    }
}

/// RFC 5050 - 5.4 Bundle Forwarding
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forwarding<Neighbor> {
    Idle,
    Pending,
    Contraindicated,
    Queued { neighbor: Neighbor, unidirectional: bool },
}

/// RFC 5050 - 5.7 Local Bundle Delivery
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Idle,
    Pending,
    Deferred,
    Delivered,
    Abandoned,
}

/// RFC 5050 - 3.1 Definitions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BundleState<Neighbor> {
    pub local_bundle_identifier: Option<LocalBundleIdentifier>,
    pub reception_number: u64,
    pub retention_constraints: RetentionConstraints,
    pub forwarding: Forwarding<Neighbor>,
    pub delivery: Delivery,
    pub custody_transfer_timer: Option<u64>,
    pub custody_identifier: Option<u64>,
}

impl<Neighbor> BundleState<Neighbor> {
    /// RFC 5050 - 3.1 Definitions
    pub fn new(local_bundle_identifier: Option<LocalBundleIdentifier>, reception_number: u64) -> Self {
        Self {
            local_bundle_identifier,
            reception_number,
            retention_constraints: RetentionConstraints::default(),
            forwarding: Forwarding::Idle,
            delivery: Delivery::Idle,
            custody_transfer_timer: None,
            custody_identifier: None,
        }
    }

    /// RFC 5050 - 5.14 Discarding a Bundle
    pub fn is_discardable(&self) -> bool {
        self.retention_constraints.is_empty() && self.delivery != Delivery::Pending && self.delivery != Delivery::Deferred
    }
}

/// CCSDS 734.2-B-1 - 5.1 Reliable Storage Requirements
#[derive(Debug, PartialEq, Eq)]
pub struct StoredBundle<'s, Neighbor> {
    pub buffer: &'s mut [u8],
    pub length: usize,
    pub state: Option<BundleState<Neighbor>>,
}

impl<'s, Neighbor> StoredBundle<'s, Neighbor> {
    /// CCSDS 734.2-B-1 - 5.1 Reliable Storage Requirements
    pub fn new(buffer: &'s mut [u8]) -> Self {
        Self { buffer, length: 0, state: None }
    }

    /// CCSDS 734.2-B-1 - 5.1 Reliable Storage Requirements
    pub fn bytes(&self) -> &[u8] {
        &self.buffer[..self.length]
    }
}

/// RFC 5050 - 3.1 Definitions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Registration {
    pub endpoint_identifier: InterplanetaryNetworkEndpointIdentifier,
    pub registration_state: RegistrationState,
    pub delivery_failure_action: DeliveryFailureAction,
}
