use crate::function::ContactGraphRoutingError;
use crate::function::PRIORITY_LEVELS;
use crate::function::contact_graph_routing::CandidateRoute;
use crate::function::contact_graph_routing::RoutingBundle;
use crate::function::contact_graph_routing_state::contact_graph_routing_state::ContactGraphRoutingState;
use crate::function::route_computation::RouteState;
use crate::function::route_computation::route_computation::RouteComputationProcedure;

/// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
fn divide_rounding_up(volume: u64, data_transmission_rate: u64) -> Option<u64> {
    if data_transmission_rate == 0 {
        return None;
    }

    Some(volume.div_ceil(data_transmission_rate))
}

/// CCSDS 734.3-B-1 - 3.2 Contact Graph Routing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContactGraphRoutingProcedure {
    pub route_computation_procedure: RouteComputationProcedure,
}

impl ContactGraphRoutingProcedure {
    /// CCSDS 734.3-B-1 - 3.2 Contact Graph Routing
    pub fn new(route_computation_procedure: RouteComputationProcedure) -> Self {
        Self { route_computation_procedure }
    }

    /// CCSDS 734.3-B-1 - 3.2.5 CGR Preparation
    fn is_excluded(&self, state: &ContactGraphRoutingState<'_>, local_node: u64, bundle: &RoutingBundle, neighbor_node: u64, now: u64) -> bool {
        let is_backward_propagation_authorized = !bundle.is_critical && bundle.is_reforwarded_due_to_custody_refusal;

        if !is_backward_propagation_authorized && bundle.previous_node == Some(neighbor_node) {
            return true;
        }

        match state.excluded_neighbor(bundle.destination_node, neighbor_node) {
            Some(excluded_neighbor) => !self.serves_as_probe(state, local_node, bundle, neighbor_node, excluded_neighbor.last_probe_time, now),
            None => false,
        }
    }

    /// CCSDS 734.3-B-1 - 2.4.4 Excluded Neighbors
    fn serves_as_probe(&self, state: &ContactGraphRoutingState<'_>, local_node: u64, bundle: &RoutingBundle, neighbor_node: u64, last_probe_time: Option<u64>, now: u64) -> bool {
        if !bundle.is_custodial {
            return false;
        }

        let last_probe_time = match last_probe_time {
            Some(last_probe_time) => last_probe_time,
            None => return true,
        };
        let range = match state.contact_plan.range(local_node, neighbor_node, now) {
            Some(range) => range,
            None => return false,
        };
        let one_way_light_time = range.saturating_add(self.route_computation_procedure.one_way_light_time_margin.margin(range));
        let round_trip_time = one_way_light_time.saturating_mul(2);

        now >= last_probe_time.saturating_add(round_trip_time)
    }

    /// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
    fn earliest_transmission_opportunity(&self, state: &ContactGraphRoutingState<'_>, bundle: &RoutingBundle, initial_contact_index: usize, now: u64) -> Option<u64> {
        let initial_contact = match state.contact_plan.contact(initial_contact_index) {
            Some(initial_contact) => initial_contact,
            None => return None,
        };
        let adjusted_start_time = initial_contact.start_time.max(now);
        let applicable_backlog = state.applicable_backlog(initial_contact.receiving_node, bundle.priority);
        let mut applicable_backlog_relief = 0u64;

        for contact in state.contact_plan.contacts.iter().flatten() {
            if contact.end_time > now
                && contact.sending_node == initial_contact.sending_node
                && contact.receiving_node == initial_contact.receiving_node
                && contact.start_time < initial_contact.start_time
            {
                let applicable_duration = contact.end_time.saturating_sub(contact.start_time.max(now));
                let applicable_prior_contact_volume = contact.data_transmission_rate.saturating_mul(applicable_duration);

                applicable_backlog_relief = applicable_backlog_relief.saturating_add(applicable_prior_contact_volume);
            }
        }

        let residual_backlog = applicable_backlog.saturating_sub(applicable_backlog_relief);
        let backlog_lien = match divide_rounding_up(residual_backlog, initial_contact.data_transmission_rate) {
            Some(backlog_lien) => backlog_lien,
            None => return None,
        };

        Some(adjusted_start_time.saturating_add(backlog_lien))
    }

    /// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
    fn evaluate(&self, state: &ContactGraphRoutingState<'_>, local_node: u64, bundle: &RoutingBundle, route_index: usize, now: u64) -> Option<CandidateRoute> {
        let route = &state.route_list.routes[route_index];
        let contact_indices = route.contact_indices();
        let route_times = match self.route_computation_procedure.evaluate(&state.contact_plan, local_node, contact_indices, now) {
            Some(route_times) => route_times,
            None => return None,
        };

        if route_times.best_case_delivery_time > bundle.expiration_time {
            return None;
        }

        if self.is_excluded(state, local_node, bundle, route_times.entry_node, now) {
            return None;
        }

        for contact_index in contact_indices {
            if bundle.destination_node != local_node && state.contact_plan.contact(*contact_index).is_none_or(|contact| contact.receiving_node == local_node) {
                return None;
            }
        }

        let initial_contact_index = match contact_indices.first() {
            Some(initial_contact_index) => *initial_contact_index,
            None => return None,
        };
        let earliest_transmission_opportunity = match self.earliest_transmission_opportunity(state, bundle, initial_contact_index, now) {
            Some(earliest_transmission_opportunity) => earliest_transmission_opportunity,
            None => return None,
        };

        if state.contact_plan.contact(initial_contact_index).is_none_or(|contact| earliest_transmission_opportunity > contact.end_time) {
            return None;
        }

        let mut first_byte_transmission_time = earliest_transmission_opportunity;
        let mut last_byte_arrival_time = earliest_transmission_opportunity;
        let mut route_volume_limit = u64::MAX;

        for (index, contact_index) in contact_indices.iter().enumerate() {
            let contact = match state.contact_plan.contact(*contact_index) {
                Some(contact) => contact,
                None => return None,
            };

            if index > 0 {
                first_byte_transmission_time = contact.start_time.max(last_byte_arrival_time);
            }

            let applicable_radiation_latency = match divide_rounding_up(bundle.estimated_volume_consumption, contact.data_transmission_rate) {
                Some(applicable_radiation_latency) => applicable_radiation_latency,
                None => return None,
            };
            let last_byte_transmission_time = first_byte_transmission_time.saturating_add(applicable_radiation_latency);
            let range = match state.contact_plan.range(contact.sending_node, contact.receiving_node, first_byte_transmission_time) {
                Some(range) => range,
                None => return None,
            };
            let one_way_light_time = range.saturating_add(self.route_computation_procedure.one_way_light_time_margin.margin(range));
            let mut effective_stop_time = contact.end_time;

            last_byte_arrival_time = last_byte_transmission_time.saturating_add(one_way_light_time);

            for successor_contact_index in &contact_indices[index + 1..] {
                let successor_contact = match state.contact_plan.contact(*successor_contact_index) {
                    Some(successor_contact) => successor_contact,
                    None => return None,
                };

                effective_stop_time = effective_stop_time.min(successor_contact.end_time);
            }

            let effective_duration = effective_stop_time.saturating_sub(first_byte_transmission_time);
            let effective_volume_limit = contact.maximum_transmission_volumes[bundle.priority].min(contact.data_transmission_rate.saturating_mul(effective_duration));

            route_volume_limit = route_volume_limit.min(effective_volume_limit);
        }

        let projected_bundle_arrival_time = last_byte_arrival_time;

        if projected_bundle_arrival_time > bundle.expiration_time {
            return None;
        }

        if route_volume_limit == 0 {
            return None;
        }

        if !bundle.is_fragmentation_permitted && route_volume_limit < bundle.estimated_volume_consumption {
            return None;
        }

        Some(CandidateRoute {
            route_index,
            entry_node: route_times.entry_node,
            projected_bundle_arrival_time,
            contact_count: contact_indices.len(),
            termination_time: route_times.termination_time,
            route_volume_limit,
        })
    }

    /// CCSDS 734.3-B-1 - 3.2.8 CGR Forwarding
    fn note_candidate_route(candidate_routes: &mut [CandidateRoute], candidate_route_count: usize, candidate_route: CandidateRoute) -> Result<usize, ContactGraphRoutingError> {
        for best_candidate_route in candidate_routes[..candidate_route_count].iter_mut() {
            if best_candidate_route.entry_node == candidate_route.entry_node {
                if candidate_route.is_better_than(best_candidate_route) {
                    *best_candidate_route = candidate_route;
                }

                return Ok(candidate_route_count);
            }
        }

        match candidate_routes.get_mut(candidate_route_count) {
            Some(slot) => {
                *slot = candidate_route;

                Ok(candidate_route_count + 1)
            },
            None => Err(ContactGraphRoutingError::NeighborBufferTooSmall),
        }
    }

    /// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
    fn requires_another_route(state: &ContactGraphRoutingState<'_>, local_node: u64, bundle: &RoutingBundle, candidate_routes: &[CandidateRoute], now: u64) -> bool {
        if candidate_routes.is_empty() {
            return true;
        }

        if !bundle.is_critical {
            return false;
        }

        state
            .contact_plan
            .contacts
            .iter()
            .flatten()
            .filter(|contact| contact.sending_node == local_node && !contact.is_terminated(now))
            .any(|contact| !candidate_routes.iter().any(|candidate_route| candidate_route.entry_node == contact.receiving_node))
    }

    /// CCSDS 734.3-B-1 - 3.2 Contact Graph Routing
    ///
    /// Writes the best candidate route for each neighbor to which the bundle is forwarded into `candidate_routes` and returns their number,
    /// which is zero when the CGR procedures are not used to forward the bundle.
    pub fn route(
        &self,
        state: &mut ContactGraphRoutingState<'_>,
        local_node: u64,
        bundle: &RoutingBundle,
        now: u64,
        candidate_routes: &mut [CandidateRoute],
    ) -> Result<usize, ContactGraphRoutingError> {
        if bundle.priority >= PRIORITY_LEVELS {
            return Err(ContactGraphRoutingError::InvalidPriority);
        }

        if !state.contact_plan.identifies_transmission_to(bundle.destination_node) {
            return Ok(0);
        }

        state.contact_plan.prune(now);
        state.route_list.prune(&state.contact_plan, now);

        let mut candidate_route_count = 0;
        let mut route_index = 0;

        while route_index < state.route_list.routes.len() {
            let route = &state.route_list.routes[route_index];
            let is_computed_route = route.state == RouteState::Computed && route.destination_node == bundle.destination_node;

            if is_computed_route && let Some(candidate_route) = self.evaluate(state, local_node, bundle, route_index, now) {
                candidate_route_count = match Self::note_candidate_route(candidate_routes, candidate_route_count, candidate_route) {
                    Ok(candidate_route_count) => candidate_route_count,
                    Err(error) => return Err(error),
                };
            }

            route_index += 1;
        }

        while Self::requires_another_route(state, local_node, bundle, &candidate_routes[..candidate_route_count], now) {
            let route_index = match self.route_computation_procedure.compute_next_route(
                &state.contact_plan,
                &mut state.route_list,
                &mut state.workspace,
                local_node,
                bundle.destination_node,
                now,
            ) {
                Ok(Some(route_index)) => route_index,
                Ok(None) => break,
                Err(ContactGraphRoutingError::RoutePoolFull) => break,
                Err(error) => return Err(error),
            };

            if let Some(candidate_route) = self.evaluate(state, local_node, bundle, route_index, now) {
                candidate_route_count = match Self::note_candidate_route(candidate_routes, candidate_route_count, candidate_route) {
                    Ok(candidate_route_count) => candidate_route_count,
                    Err(error) => return Err(error),
                };
            }
        }

        if candidate_route_count == 0 {
            return Ok(0);
        }

        if !bundle.is_critical {
            let mut best_index = 0;

            for index in 1..candidate_route_count {
                if candidate_routes[index].is_better_than(&candidate_routes[best_index]) {
                    best_index = index;
                }
            }

            candidate_routes.swap(0, best_index);
            candidate_route_count = 1;
        }

        let new_neighbor_count = candidate_routes[..candidate_route_count].iter().filter(|candidate_route| !state.is_queued(candidate_route.entry_node)).count();

        if new_neighbor_count > state.free_queued_volume_count() {
            return Err(ContactGraphRoutingError::BacklogPoolFull);
        }

        for candidate_route in candidate_routes[..candidate_route_count].iter() {
            let route = &state.route_list.routes[candidate_route.route_index];

            for contact_index in route.contact_indices() {
                if let Some(Some(contact)) = state.contact_plan.contacts.get_mut(*contact_index) {
                    for maximum_transmission_volume in contact.maximum_transmission_volumes[..=bundle.priority].iter_mut() {
                        *maximum_transmission_volume = maximum_transmission_volume.saturating_sub(bundle.estimated_volume_consumption);
                    }
                }
            }

            if let Err(error) = state.enqueued(candidate_route.entry_node, bundle.priority, bundle.estimated_volume_consumption) {
                return Err(error);
            }

            state.probed(bundle.destination_node, candidate_route.entry_node, now);
        }

        Ok(candidate_route_count)
    }
}

#[cfg(test)]
mod test {
    use crate::function::ContactGraphRoutingError;
    use crate::function::contact_graph_routing::CandidateRoute;
    use crate::function::contact_graph_routing::RoutingBundle;
    use crate::function::contact_graph_routing::contact_graph_routing::ContactGraphRoutingProcedure;
    use crate::function::contact_graph_routing_state::contact_graph_routing_state::test::contact_graph_routing_state;
    use crate::function::contact_plan::OneWayLightTimeMargin;
    use crate::function::route_computation::route_computation::RouteComputationProcedure;
    use crate::function::route_computation::test::A;
    use crate::function::route_computation::test::B;
    use crate::function::route_computation::test::C;
    use crate::function::route_computation::test::D;

    fn procedure() -> ContactGraphRoutingProcedure {
        ContactGraphRoutingProcedure::new(RouteComputationProcedure::new(OneWayLightTimeMargin::default()))
    }

    fn bundle() -> RoutingBundle {
        RoutingBundle {
            destination_node: D,
            expiration_time: 5000,
            estimated_volume_consumption: 1000,
            priority: 1,
            is_critical: false,
            is_fragmentation_permitted: true,
            is_custodial: false,
            previous_node: None,
            is_reforwarded_due_to_custody_refusal: false,
        }
    }

    #[test]
    fn forwards_on_the_best_candidate_route() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];

        assert_eq!(procedure().route(&mut state, A, &bundle(), 1000, &mut candidate_routes), Ok(1));
        assert_eq!(candidate_routes[0].entry_node, B);
        assert_eq!(candidate_routes[0].projected_bundle_arrival_time, 1103);
        assert_eq!(candidate_routes[0].contact_count, 2);
        assert_eq!(candidate_routes[0].termination_time, 1100);
        assert_eq!(candidate_routes[0].route_volume_limit, 100_000);
        assert_eq!(state.route_list.routes[candidate_routes[0].route_index].contact_indices(), &[0, 2]);
        assert_eq!(state.contact_plan.contact(0).unwrap().maximum_transmission_volumes, [99_000, 99_000, 100_000]);
        assert_eq!(state.contact_plan.contact(2).unwrap().maximum_transmission_volumes, [99_000, 99_000, 100_000]);
        assert_eq!(state.applicable_backlog(B, 1), 1000);
        assert_eq!(state.applicable_backlog(B, 2), 0);
    }

    #[test]
    fn delays_the_earliest_transmission_opportunity_by_the_backlog_lien() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];

        state.enqueued(B, 2, 50_000).unwrap();

        assert_eq!(procedure().route(&mut state, A, &bundle(), 1000, &mut candidate_routes), Ok(1));
        assert_eq!(candidate_routes[0].projected_bundle_arrival_time, 1103);
        assert_eq!(candidate_routes[0].route_volume_limit, 50_000);
    }

    #[test]
    fn relieves_the_backlog_by_applicable_prior_contacts() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];

        state.enqueued(B, 1, 150_000).unwrap();

        assert_eq!(procedure().route(&mut state, A, &bundle(), 1000, &mut candidate_routes), Ok(1));
        assert_eq!(state.route_list.routes[candidate_routes[0].route_index].contact_indices(), &[6, 8]);
        assert_eq!(candidate_routes[0].projected_bundle_arrival_time, 1522);
    }

    #[test]
    fn ignores_lower_priority_backlog() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];

        state.enqueued(B, 0, 150_000).unwrap();

        assert_eq!(procedure().route(&mut state, A, &bundle(), 1000, &mut candidate_routes), Ok(1));
        assert_eq!(state.route_list.routes[candidate_routes[0].route_index].contact_indices(), &[0, 2]);
    }

    #[test]
    fn ignores_routes_arriving_after_expiration() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];
        let bundle = RoutingBundle { expiration_time: 1102, ..bundle() };

        assert_eq!(procedure().route(&mut state, A, &bundle, 1000, &mut candidate_routes), Ok(0));
        assert_eq!(state.applicable_backlog(B, 0), 0);
    }

    #[test]
    fn excludes_the_previous_node_unless_backward_propagation_is_authorized() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];
        let bundle = RoutingBundle { previous_node: Some(B), ..bundle() };

        assert_eq!(procedure().route(&mut state, A, &bundle, 1000, &mut candidate_routes), Ok(1));
        assert_eq!(candidate_routes[0].entry_node, C);
        assert_eq!(candidate_routes[0].projected_bundle_arrival_time, 1592);

        let bundle = RoutingBundle {
            is_reforwarded_due_to_custody_refusal: true,
            ..bundle
        };

        assert_eq!(procedure().route(&mut state, A, &bundle, 1000, &mut candidate_routes), Ok(1));
        assert_eq!(candidate_routes[0].entry_node, B);

        let bundle = RoutingBundle { is_critical: true, ..bundle };

        assert_eq!(procedure().route(&mut state, A, &bundle, 1000, &mut candidate_routes), Ok(1));
        assert_eq!(candidate_routes[0].entry_node, C);
    }

    #[test]
    fn excludes_excluded_neighbors_except_for_probe_bundles() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];
        let custodial_bundle = RoutingBundle { is_custodial: true, ..bundle() };

        state.exclude(D, B).unwrap();

        assert_eq!(procedure().route(&mut state, A, &bundle(), 1000, &mut candidate_routes), Ok(1));
        assert_eq!(candidate_routes[0].entry_node, C);
        assert_eq!(procedure().route(&mut state, A, &custodial_bundle, 1000, &mut candidate_routes), Ok(1));
        assert_eq!(candidate_routes[0].entry_node, B);
        assert_eq!(state.excluded_neighbor(D, B).unwrap().last_probe_time, Some(1000));
        assert_eq!(procedure().route(&mut state, A, &custodial_bundle, 1003, &mut candidate_routes), Ok(1));
        assert_eq!(candidate_routes[0].entry_node, C);
        assert_eq!(procedure().route(&mut state, A, &custodial_bundle, 1004, &mut candidate_routes), Ok(1));
        assert_eq!(candidate_routes[0].entry_node, B);
    }

    #[test]
    fn ignores_depleted_routes() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];
        let bundle = RoutingBundle {
            estimated_volume_consumption: 60_000,
            priority: 0,
            ..bundle()
        };

        assert_eq!(procedure().route(&mut state, A, &bundle, 1000, &mut candidate_routes), Ok(1));
        assert_eq!(state.route_list.routes[candidate_routes[0].route_index].contact_indices(), &[0, 2]);
        assert_eq!(procedure().route(&mut state, A, &bundle, 1000, &mut candidate_routes), Ok(1));
        assert_eq!(state.route_list.routes[candidate_routes[0].route_index].contact_indices(), &[0, 2]);
        assert_eq!(candidate_routes[0].route_volume_limit, 40_000);
        assert_eq!(procedure().route(&mut state, A, &bundle, 1000, &mut candidate_routes), Ok(1));
        assert_eq!(state.route_list.routes[candidate_routes[0].route_index].contact_indices(), &[6, 8]);

        let bundle = RoutingBundle { priority: 2, ..bundle };

        assert_eq!(procedure().route(&mut state, A, &bundle, 1000, &mut candidate_routes), Ok(1));
        assert_eq!(state.route_list.routes[candidate_routes[0].route_index].contact_indices(), &[0, 2]);
    }

    #[test]
    fn ignores_routes_too_small_for_an_unfragmentable_bundle() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];
        let bundle = RoutingBundle {
            estimated_volume_consumption: 150_000,
            ..bundle()
        };

        assert_eq!(procedure().route(&mut state, A, &bundle, 1000, &mut candidate_routes), Ok(1));
        assert_eq!(candidate_routes[0].projected_bundle_arrival_time, 1304);
        assert_eq!(candidate_routes[0].route_volume_limit, 48_000);

        contact_graph_routing_state!(state);

        let bundle = RoutingBundle {
            is_fragmentation_permitted: false,
            ..bundle
        };

        assert_eq!(procedure().route(&mut state, A, &bundle, 1000, &mut candidate_routes), Ok(0));
    }

    #[test]
    fn forwards_a_critical_bundle_to_every_neighbor() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];
        let bundle = RoutingBundle { is_critical: true, ..bundle() };

        assert_eq!(procedure().route(&mut state, A, &bundle, 1000, &mut candidate_routes), Ok(2));
        assert_eq!(candidate_routes[0].entry_node, B);
        assert_eq!(candidate_routes[0].projected_bundle_arrival_time, 1103);
        assert_eq!(candidate_routes[1].entry_node, C);
        assert_eq!(candidate_routes[1].projected_bundle_arrival_time, 1592);
        assert_eq!(state.applicable_backlog(B, 1), 1000);
        assert_eq!(state.applicable_backlog(C, 1), 1000);

        contact_graph_routing_state!(state);

        assert_eq!(
            procedure().route(&mut state, A, &bundle, 1000, &mut candidate_routes[..1]),
            Err(ContactGraphRoutingError::NeighborBufferTooSmall)
        );
    }

    #[test]
    fn forwards_a_loopback_bundle() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];
        let bundle = RoutingBundle { destination_node: A, ..bundle() };

        assert_eq!(procedure().route(&mut state, A, &bundle, 1000, &mut candidate_routes), Ok(1));
        assert_eq!(candidate_routes[0].entry_node, B);
        assert_eq!(state.route_list.routes[candidate_routes[0].route_index].contact_indices(), &[0, 1]);
    }

    #[test]
    fn does_not_route_without_contacts_to_the_destination() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];
        let bundle = RoutingBundle { destination_node: 9, ..bundle() };

        assert_eq!(procedure().route(&mut state, A, &bundle, 1000, &mut candidate_routes), Ok(0));
    }

    #[test]
    fn rejects_an_invalid_priority_and_a_full_backlog_pool() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];
        let invalid_bundle = RoutingBundle { priority: 3, ..bundle() };

        assert_eq!(procedure().route(&mut state, A, &invalid_bundle, 1000, &mut candidate_routes), Err(ContactGraphRoutingError::InvalidPriority));

        state.enqueued(C, 0, 1).unwrap();
        state.enqueued(D, 0, 1).unwrap();

        assert_eq!(procedure().route(&mut state, A, &bundle(), 1000, &mut candidate_routes), Err(ContactGraphRoutingError::BacklogPoolFull));
        assert_eq!(state.contact_plan.contact(0).unwrap().maximum_transmission_volumes, [100_000; 3]);
    }
}
