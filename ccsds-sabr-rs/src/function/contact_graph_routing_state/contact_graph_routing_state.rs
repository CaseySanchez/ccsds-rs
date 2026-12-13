use crate::function::ContactGraphRoutingError;
use crate::function::PRIORITY_LEVELS;
use crate::function::contact_graph_routing_state::ExcludedNeighbor;
use crate::function::contact_graph_routing_state::QueuedVolume;
use crate::function::contact_plan::contact_plan::ContactPlan;
use crate::function::route_computation::RouteComputationWorkspace;
use crate::function::route_computation::RouteList;

/// CCSDS 734.3-B-1 - 3.2 Contact Graph Routing
#[derive(Debug, PartialEq, Eq)]
pub struct ContactGraphRoutingState<'a> {
    pub contact_plan: ContactPlan<'a>,
    pub route_list: RouteList<'a>,
    pub workspace: RouteComputationWorkspace<'a>,
    pub queued_volumes: &'a mut [Option<QueuedVolume>],
    pub excluded_neighbors: &'a mut [Option<ExcludedNeighbor>],
}

impl<'a> ContactGraphRoutingState<'a> {
    /// CCSDS 734.3-B-1 - 3.2 Contact Graph Routing
    pub fn new(
        contact_plan: ContactPlan<'a>,
        route_list: RouteList<'a>,
        workspace: RouteComputationWorkspace<'a>,
        queued_volumes: &'a mut [Option<QueuedVolume>],
        excluded_neighbors: &'a mut [Option<ExcludedNeighbor>],
    ) -> Self {
        Self {
            contact_plan,
            route_list,
            workspace,
            queued_volumes,
            excluded_neighbors,
        }
    }

    /// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
    pub fn applicable_backlog(&self, neighbor_node: u64, priority: usize) -> u64 {
        match self.queued_volumes.iter().flatten().find(|queued_volume| queued_volume.neighbor_node == neighbor_node) {
            Some(queued_volume) => queued_volume.estimated_volume_consumptions.iter().skip(priority).fold(0u64, |sum, volume| sum.saturating_add(*volume)),
            None => 0,
        }
    }

    /// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
    pub fn is_queued(&self, neighbor_node: u64) -> bool {
        self.queued_volumes.iter().flatten().any(|queued_volume| queued_volume.neighbor_node == neighbor_node)
    }

    /// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
    pub fn free_queued_volume_count(&self) -> usize {
        self.queued_volumes.iter().filter(|slot| slot.is_none()).count()
    }

    /// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
    pub fn enqueued(&mut self, neighbor_node: u64, priority: usize, estimated_volume_consumption: u64) -> Result<(), ContactGraphRoutingError> {
        if priority >= PRIORITY_LEVELS {
            return Err(ContactGraphRoutingError::InvalidPriority);
        }

        if let Some(queued_volume) = self.queued_volumes.iter_mut().flatten().find(|queued_volume| queued_volume.neighbor_node == neighbor_node) {
            queued_volume.estimated_volume_consumptions[priority] = queued_volume.estimated_volume_consumptions[priority].saturating_add(estimated_volume_consumption);

            return Ok(());
        }

        match self.queued_volumes.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => {
                let mut estimated_volume_consumptions = [0; PRIORITY_LEVELS];

                estimated_volume_consumptions[priority] = estimated_volume_consumption;
                *slot = Some(QueuedVolume {
                    neighbor_node,
                    estimated_volume_consumptions,
                });

                Ok(())
            },
            None => Err(ContactGraphRoutingError::BacklogPoolFull),
        }
    }

    /// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
    pub fn transmitted(&mut self, neighbor_node: u64, priority: usize, estimated_volume_consumption: u64) {
        for slot in self.queued_volumes.iter_mut() {
            if let Some(queued_volume) = slot
                && queued_volume.neighbor_node == neighbor_node
                && priority < PRIORITY_LEVELS
            {
                queued_volume.estimated_volume_consumptions[priority] = queued_volume.estimated_volume_consumptions[priority].saturating_sub(estimated_volume_consumption);

                if queued_volume.estimated_volume_consumptions.iter().all(|volume| *volume == 0) {
                    *slot = None;
                }
            }
        }
    }

    /// CCSDS 734.3-B-1 - 2.4.4 Excluded Neighbors
    pub fn exclude(&mut self, destination_node: u64, neighbor_node: u64) -> Result<(), ContactGraphRoutingError> {
        if self.excluded_neighbor(destination_node, neighbor_node).is_some() {
            return Ok(());
        }

        match self.excluded_neighbors.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => {
                *slot = Some(ExcludedNeighbor {
                    destination_node,
                    neighbor_node,
                    last_probe_time: None,
                });

                Ok(())
            },
            None => Err(ContactGraphRoutingError::ExcludedNeighborPoolFull),
        }
    }

    /// CCSDS 734.3-B-1 - 2.4.4 Excluded Neighbors
    pub fn include(&mut self, destination_node: u64, neighbor_node: u64) {
        for slot in self.excluded_neighbors.iter_mut() {
            if slot.is_some_and(|excluded_neighbor| excluded_neighbor.destination_node == destination_node && excluded_neighbor.neighbor_node == neighbor_node) {
                *slot = None;
            }
        }
    }

    /// CCSDS 734.3-B-1 - 2.4.4 Excluded Neighbors
    pub fn probed(&mut self, destination_node: u64, neighbor_node: u64, now: u64) {
        for excluded_neighbor in self.excluded_neighbors.iter_mut().flatten() {
            if excluded_neighbor.destination_node == destination_node && excluded_neighbor.neighbor_node == neighbor_node {
                excluded_neighbor.last_probe_time = Some(now);
            }
        }
    }

    /// CCSDS 734.3-B-1 - 2.4.4 Excluded Neighbors
    pub fn excluded_neighbor(&self, destination_node: u64, neighbor_node: u64) -> Option<ExcludedNeighbor> {
        self.excluded_neighbors
            .iter()
            .flatten()
            .find(|excluded_neighbor| excluded_neighbor.destination_node == destination_node && excluded_neighbor.neighbor_node == neighbor_node)
            .copied()
    }
}

#[cfg(test)]
pub(crate) mod test {
    use crate::function::ContactGraphRoutingError;
    use crate::function::contact_graph_routing_state::ExcludedNeighbor;
    use crate::function::route_computation::test::B;
    use crate::function::route_computation::test::C;
    use crate::function::route_computation::test::D;

    macro_rules! contact_graph_routing_state {
        ($state:ident) => {
            let mut contacts = crate::function::route_computation::test::contacts();
            let mut range_intervals = crate::function::route_computation::test::range_intervals();
            let mut earliest_arrival_times = [0u64; 16];
            let mut predecessors = [0usize; 16];
            let mut visited = [false; 16];
            let mut suppressed = [false; 16];
            let mut excluded_spur_contacts = [false; 16];
            let mut path = [0usize; 8];
            let mut route_contacts = [[0usize; 8]; 16];
            let mut routes: [crate::function::route_computation::Route<'_>; 16] = route_contacts.each_mut().map(|contacts| crate::function::route_computation::Route::new(contacts));
            let mut queued_volumes = [None; 2];
            let mut excluded_neighbors = [None; 2];
            #[allow(unused_mut)]
            let mut $state = crate::function::contact_graph_routing_state::contact_graph_routing_state::ContactGraphRoutingState::new(
                crate::function::contact_plan::contact_plan::ContactPlan::new(&mut contacts, &mut range_intervals),
                crate::function::route_computation::RouteList::new(&mut routes),
                crate::function::route_computation::RouteComputationWorkspace {
                    earliest_arrival_times: &mut earliest_arrival_times,
                    predecessors: &mut predecessors,
                    visited: &mut visited,
                    suppressed: &mut suppressed,
                    excluded_spur_contacts: &mut excluded_spur_contacts,
                    path: &mut path,
                },
                &mut queued_volumes,
                &mut excluded_neighbors,
            );
        };
    }

    pub(crate) use contact_graph_routing_state;

    #[test]
    fn accounts_for_the_applicable_backlog() {
        contact_graph_routing_state!(state);

        state.enqueued(B, 0, 100).unwrap();
        state.enqueued(B, 1, 200).unwrap();
        state.enqueued(B, 2, 400).unwrap();
        state.enqueued(C, 2, 800).unwrap();

        assert_eq!(state.enqueued(D, 0, 1), Err(ContactGraphRoutingError::BacklogPoolFull));
        assert_eq!(state.enqueued(B, 3, 1), Err(ContactGraphRoutingError::InvalidPriority));
        assert_eq!(state.applicable_backlog(B, 0), 700);
        assert_eq!(state.applicable_backlog(B, 1), 600);
        assert_eq!(state.applicable_backlog(B, 2), 400);
        assert_eq!(state.applicable_backlog(D, 0), 0);

        assert!(state.is_queued(B));
        assert!(!state.is_queued(D));
        assert_eq!(state.free_queued_volume_count(), 0);

        state.transmitted(C, 2, 800);

        assert_eq!(state.free_queued_volume_count(), 1);

        assert_eq!(state.applicable_backlog(C, 0), 0);
        assert_eq!(state.enqueued(D, 0, 1), Ok(()));
    }

    #[test]
    fn excludes_and_includes_neighbors() {
        contact_graph_routing_state!(state);

        assert_eq!(state.exclude(D, B), Ok(()));
        assert_eq!(state.exclude(D, B), Ok(()));
        assert_eq!(state.exclude(D, C), Ok(()));
        assert_eq!(state.exclude(B, C), Err(ContactGraphRoutingError::ExcludedNeighborPoolFull));
        assert_eq!(
            state.excluded_neighbor(D, B),
            Some(ExcludedNeighbor {
                destination_node: D,
                neighbor_node: B,
                last_probe_time: None,
            })
        );

        state.probed(D, B, 1000);

        assert_eq!(state.excluded_neighbor(D, B).unwrap().last_probe_time, Some(1000));

        state.include(D, B);

        assert_eq!(state.excluded_neighbor(D, B), None);
    }
}
