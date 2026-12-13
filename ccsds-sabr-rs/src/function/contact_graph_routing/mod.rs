pub mod contact_graph_routing;

/// CCSDS 734.3-B-1 - 1.4 Definitions
pub const MINIMUM_ESTIMATED_CONVERGENCE_LAYER_OVERHEAD: u64 = 100;

/// CCSDS 734.3-B-1 - 1.4 Definitions
pub const ESTIMATED_CONVERGENCE_LAYER_OVERHEAD_PERCENT: u64 = 3;

/// CCSDS 734.3-B-1 - 1.4 Definitions
pub fn estimated_volume_consumption(header_length: u64, payload_length: u64) -> u64 {
    let bundle_length = header_length.saturating_add(payload_length);
    let estimated_convergence_layer_overhead = bundle_length
        .saturating_mul(ESTIMATED_CONVERGENCE_LAYER_OVERHEAD_PERCENT)
        .div_ceil(100)
        .max(MINIMUM_ESTIMATED_CONVERGENCE_LAYER_OVERHEAD);

    bundle_length.saturating_add(estimated_convergence_layer_overhead)
}

/// CCSDS 734.3-B-1 - 3.2 Contact Graph Routing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoutingBundle {
    pub destination_node: u64,
    pub expiration_time: u64,
    pub estimated_volume_consumption: u64,
    pub priority: usize,
    pub is_critical: bool,
    pub is_fragmentation_permitted: bool,
    pub is_custodial: bool,
    pub previous_node: Option<u64>,
    pub is_reforwarded_due_to_custody_refusal: bool,
}

/// CCSDS 734.3-B-1 - 3.2.8 CGR Forwarding
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CandidateRoute {
    pub route_index: usize,
    pub entry_node: u64,
    pub projected_bundle_arrival_time: u64,
    pub contact_count: usize,
    pub termination_time: u64,
    pub route_volume_limit: u64,
}

impl CandidateRoute {
    /// CCSDS 734.3-B-1 - 3.2.8 CGR Forwarding
    pub fn is_better_than(&self, other: &CandidateRoute) -> bool {
        if self.projected_bundle_arrival_time != other.projected_bundle_arrival_time {
            return self.projected_bundle_arrival_time < other.projected_bundle_arrival_time;
        }

        if self.contact_count != other.contact_count {
            return self.contact_count < other.contact_count;
        }

        if self.termination_time != other.termination_time {
            return self.termination_time > other.termination_time;
        }

        self.entry_node < other.entry_node
    }
}

#[cfg(test)]
mod test {
    use crate::function::contact_graph_routing::CandidateRoute;
    use crate::function::contact_graph_routing::estimated_volume_consumption;

    #[test]
    fn estimates_volume_consumption() {
        assert_eq!(estimated_volume_consumption(20, 80), 200);
        assert_eq!(estimated_volume_consumption(1000, 9000), 10300);
        assert_eq!(estimated_volume_consumption(1000, 9001), 10302);
    }

    #[test]
    fn selects_the_best_candidate_route() {
        let route = CandidateRoute {
            route_index: 0,
            entry_node: 2,
            projected_bundle_arrival_time: 100,
            contact_count: 2,
            termination_time: 50,
            route_volume_limit: 1,
        };

        assert!(CandidateRoute { projected_bundle_arrival_time: 99, ..route }.is_better_than(&route));
        assert!(CandidateRoute { contact_count: 1, ..route }.is_better_than(&route));
        assert!(CandidateRoute { termination_time: 51, ..route }.is_better_than(&route));
        assert!(CandidateRoute { entry_node: 1, ..route }.is_better_than(&route));
        assert!(!route.is_better_than(&route));
    }
}
