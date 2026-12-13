pub mod contact_graph_routing_state;

use crate::function::PRIORITY_LEVELS;

/// CCSDS 734.3-B-1 - 2.4.4 Excluded Neighbors
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExcludedNeighbor {
    pub destination_node: u64,
    pub neighbor_node: u64,
    pub last_probe_time: Option<u64>,
}

/// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueuedVolume {
    pub neighbor_node: u64,
    pub estimated_volume_consumptions: [u64; PRIORITY_LEVELS],
}
