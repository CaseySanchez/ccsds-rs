pub mod bundle_protocol_routing;
pub mod contact_graph_routing;
pub mod contact_graph_routing_state;
pub mod contact_plan;
pub mod route_computation;

/// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
pub const PRIORITY_LEVELS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContactGraphRoutingError {
    ContactPoolFull,
    RangeIntervalPoolFull,
    RoutePoolFull,
    RouteBufferTooSmall,
    WorkspaceTooSmall,
    BacklogPoolFull,
    ExcludedNeighborPoolFull,
    NeighborBufferTooSmall,
    InvalidPriority,
}
