use crate::function::ContactGraphRoutingError;
use crate::function::contact_plan::OneWayLightTimeMargin;
use crate::function::contact_plan::contact_plan::ContactPlan;
use crate::function::route_computation::NO_PREDECESSOR;
use crate::function::route_computation::RouteComputationWorkspace;
use crate::function::route_computation::RouteList;
use crate::function::route_computation::RouteState;
use crate::function::route_computation::RouteTimes;

/// CCSDS 734.3-B-1 - 3.2.4 Route Computation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteComputationProcedure {
    pub one_way_light_time_margin: OneWayLightTimeMargin,
}

impl RouteComputationProcedure {
    /// CCSDS 734.3-B-1 - 3.2.4 Route Computation
    pub fn new(one_way_light_time_margin: OneWayLightTimeMargin) -> Self {
        Self { one_way_light_time_margin }
    }

    /// CCSDS 734.3-B-1 - 3.2.4 Route Computation
    fn earliest_arrival_time(&self, contact_plan: &ContactPlan<'_>, contact_index: usize, preceding_earliest_arrival_time: u64) -> Option<u64> {
        let contact = match contact_plan.contact(contact_index) {
            Some(contact) => contact,
            None => return None,
        };

        let earliest_transmission_time = contact.start_time.max(preceding_earliest_arrival_time);

        if contact.end_time < earliest_transmission_time {
            return None;
        }

        contact_plan
            .range(contact.sending_node, contact.receiving_node, earliest_transmission_time)
            .map(|range| earliest_transmission_time.saturating_add(range).saturating_add(self.one_way_light_time_margin.margin(range)))
    }

    /// CCSDS 734.3-B-1 - 3.2.4 Route Computation
    pub fn evaluate(&self, contact_plan: &ContactPlan<'_>, local_node: u64, contact_indices: &[usize], now: u64) -> Option<RouteTimes> {
        let mut earliest_arrival_time = now;
        let mut termination_time = u64::MAX;
        let mut sending_node = local_node;

        if contact_indices.is_empty() {
            return None;
        }

        for contact_index in contact_indices {
            let contact = match contact_plan.contact(*contact_index) {
                Some(contact) => contact,
                None => return None,
            };

            if contact.sending_node != sending_node {
                return None;
            }

            earliest_arrival_time = match self.earliest_arrival_time(contact_plan, *contact_index, earliest_arrival_time) {
                Some(earliest_arrival_time) => earliest_arrival_time,
                None => return None,
            };

            termination_time = termination_time.min(contact.end_time);
            sending_node = contact.receiving_node;
        }

        let entry_node = match contact_plan.contact(contact_indices[0]) {
            Some(contact) => contact.receiving_node,
            None => return None,
        };

        Some(RouteTimes {
            entry_node,
            best_case_delivery_time: earliest_arrival_time,
            termination_time,
        })
    }

    /// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
    fn shortest_path(&self, contact_plan: &ContactPlan<'_>, workspace: &mut RouteComputationWorkspace<'_>, spur_node: u64, spur_time: u64, destination_node: u64) -> Option<usize> {
        let contact_count = contact_plan.contacts.len();

        for index in 0..contact_count {
            workspace.earliest_arrival_times[index] = u64::MAX;
            workspace.predecessors[index] = NO_PREDECESSOR;
            workspace.visited[index] = false;

            if workspace.suppressed[index] || workspace.excluded_spur_contacts[index] {
                continue;
            }

            if let Some(contact) = contact_plan.contact(index)
                && contact.sending_node == spur_node
                && let Some(earliest_arrival_time) = self.earliest_arrival_time(contact_plan, index, spur_time)
            {
                workspace.earliest_arrival_times[index] = earliest_arrival_time;
            }
        }

        loop {
            let mut current = None;

            for index in 0..contact_count {
                if workspace.visited[index] || workspace.suppressed[index] || workspace.earliest_arrival_times[index] == u64::MAX {
                    continue;
                }

                if current.is_none_or(|current_index: usize| workspace.earliest_arrival_times[index] < workspace.earliest_arrival_times[current_index]) {
                    current = Some(index);
                }
            }

            let current_index = match current {
                Some(current_index) => current_index,
                None => return None,
            };

            let current_contact = match contact_plan.contact(current_index) {
                Some(contact) => contact,
                None => return None,
            };

            workspace.visited[current_index] = true;

            if current_contact.receiving_node == destination_node {
                return Some(current_index);
            }

            for index in 0..contact_count {
                if workspace.visited[index] || workspace.suppressed[index] {
                    continue;
                }

                if let Some(contact) = contact_plan.contact(index)
                    && contact.sending_node == current_contact.receiving_node
                    && let Some(earliest_arrival_time) = self.earliest_arrival_time(contact_plan, index, workspace.earliest_arrival_times[current_index])
                    && earliest_arrival_time < workspace.earliest_arrival_times[index]
                {
                    workspace.earliest_arrival_times[index] = earliest_arrival_time;
                    workspace.predecessors[index] = current_index;
                }
            }
        }
    }

    /// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
    fn spur(
        &self,
        contact_plan: &ContactPlan<'_>,
        workspace: &mut RouteComputationWorkspace<'_>,
        local_node: u64,
        prefix: &[usize],
        destination_node: u64,
        now: u64,
    ) -> Option<usize> {
        let (spur_node, spur_time) = match prefix.last() {
            Some(last_contact_index) => {
                let spur_node = match contact_plan.contact(*last_contact_index) {
                    Some(contact) => contact.receiving_node,
                    None => return None,
                };

                match self.evaluate(contact_plan, local_node, prefix, now) {
                    Some(route_times) => (spur_node, route_times.best_case_delivery_time),
                    None => return None,
                }
            },
            None => (local_node, now),
        };

        let terminal_index = match self.shortest_path(contact_plan, workspace, spur_node, spur_time, destination_node) {
            Some(terminal_index) => terminal_index,
            None => return None,
        };

        let mut spur_length = 0;
        let mut contact_index = terminal_index;

        while contact_index != NO_PREDECESSOR {
            spur_length += 1;
            contact_index = workspace.predecessors[contact_index];
        }

        let path_length = prefix.len() + spur_length;

        if path_length > workspace.path.len() {
            return None;
        }

        workspace.path[..prefix.len()].copy_from_slice(prefix);

        let mut position = path_length;
        let mut contact_index = terminal_index;

        while contact_index != NO_PREDECESSOR {
            position -= 1;
            workspace.path[position] = contact_index;
            contact_index = workspace.predecessors[contact_index];
        }

        Some(path_length)
    }

    /// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
    pub fn compute_next_route(
        &self,
        contact_plan: &ContactPlan<'_>,
        route_list: &mut RouteList<'_>,
        workspace: &mut RouteComputationWorkspace<'_>,
        local_node: u64,
        destination_node: u64,
        now: u64,
    ) -> Result<Option<usize>, ContactGraphRoutingError> {
        let contact_count = contact_plan.contacts.len();

        if workspace.earliest_arrival_times.len() < contact_count
            || workspace.predecessors.len() < contact_count
            || workspace.visited.len() < contact_count
            || workspace.suppressed.len() < contact_count
            || workspace.excluded_spur_contacts.len() < contact_count
        {
            return Err(ContactGraphRoutingError::WorkspaceTooSmall);
        }

        let last_route_index = route_list
            .routes
            .iter()
            .enumerate()
            .filter(|(_, route)| route.state == RouteState::Computed && route.destination_node == destination_node)
            .max_by_key(|(_, route)| route.sequence_number)
            .map(|(index, _)| index);

        match last_route_index {
            Some(last_route_index) => {
                let last_route_length = route_list.routes[last_route_index].length;

                for spur_position in 0..last_route_length {
                    workspace.suppressed[..contact_count].fill(false);
                    workspace.excluded_spur_contacts[..contact_count].fill(false);

                    let last_route = &route_list.routes[last_route_index];

                    for contact_index in &last_route.contacts[..spur_position] {
                        workspace.suppressed[*contact_index] = true;
                    }

                    for route in route_list.routes.iter() {
                        if route.state == RouteState::Computed && route.destination_node == destination_node && route.length > spur_position && route.contacts[..spur_position] == last_route.contacts[..spur_position] {
                            workspace.excluded_spur_contacts[route.contacts[spur_position]] = true;
                        }
                    }

                    let path_length = match self.spur(contact_plan, workspace, local_node, &last_route.contacts[..spur_position], destination_node, now) {
                        Some(path_length) => path_length,
                        None => continue,
                    };

                    if let Err(error) = Self::insert_candidate(route_list, &workspace.path[..path_length], destination_node) {
                        return Err(error);
                    }
                }
            },
            None => {
                workspace.suppressed[..contact_count].fill(false);
                workspace.excluded_spur_contacts[..contact_count].fill(false);

                if let Some(path_length) = self.spur(contact_plan, workspace, local_node, &[], destination_node, now)
                    && let Err(error) = Self::insert_candidate(route_list, &workspace.path[..path_length], destination_node)
                {
                    return Err(error);
                }
            },
        }

        let mut best = None;

        for (index, route) in route_list.routes.iter_mut().enumerate() {
            if route.state != RouteState::Candidate || route.destination_node != destination_node {
                continue;
            }

            match self.evaluate(contact_plan, local_node, &route.contacts[..route.length], now) {
                Some(route_times) => {
                    if best.is_none_or(|(_, best_delivery_time)| route_times.best_case_delivery_time < best_delivery_time) {
                        best = Some((index, route_times.best_case_delivery_time));
                    }
                },
                None => route.state = RouteState::Free,
            }
        }

        match best {
            Some((index, _)) => {
                let route = &mut route_list.routes[index];

                route.state = RouteState::Computed;
                route.sequence_number = route_list.next_sequence_number;
                route_list.next_sequence_number = route_list.next_sequence_number.wrapping_add(1);

                Ok(Some(index))
            },
            None => Ok(None),
        }
    }

    /// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
    fn insert_candidate(route_list: &mut RouteList<'_>, path: &[usize], destination_node: u64) -> Result<(), ContactGraphRoutingError> {
        if route_list.routes.iter().any(|route| route.state != RouteState::Free && route.destination_node == destination_node && route.contact_indices() == path) {
            return Ok(());
        }

        let route = match route_list.routes.iter_mut().find(|route| route.state == RouteState::Free) {
            Some(route) => route,
            None => return Err(ContactGraphRoutingError::RoutePoolFull),
        };

        if path.len() > route.contacts.len() {
            return Err(ContactGraphRoutingError::RouteBufferTooSmall);
        }

        route.contacts[..path.len()].copy_from_slice(path);
        route.length = path.len();
        route.destination_node = destination_node;
        route.state = RouteState::Candidate;

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::ContactGraphRoutingError;
    use crate::function::contact_plan::OneWayLightTimeMargin;
    use crate::function::contact_plan::contact_plan::ContactPlan;
    use crate::function::route_computation::Route;
    use crate::function::route_computation::RouteComputationWorkspace;
    use crate::function::route_computation::RouteList;
    use crate::function::route_computation::RouteState;
    use crate::function::route_computation::route_computation::RouteComputationProcedure;
    use crate::function::route_computation::test::A;
    use crate::function::route_computation::test::B;
    use crate::function::route_computation::test::D;
    use crate::function::route_computation::test::contacts;
    use crate::function::route_computation::test::range_intervals;

    macro_rules! workspace {
        ($workspace:ident) => {
            let mut earliest_arrival_times = [0u64; 16];
            let mut predecessors = [0usize; 16];
            let mut visited = [false; 16];
            let mut suppressed = [false; 16];
            let mut excluded_spur_contacts = [false; 16];
            let mut path = [0usize; 8];
            let mut $workspace = RouteComputationWorkspace {
                earliest_arrival_times: &mut earliest_arrival_times,
                predecessors: &mut predecessors,
                visited: &mut visited,
                suppressed: &mut suppressed,
                excluded_spur_contacts: &mut excluded_spur_contacts,
                path: &mut path,
            };
        };
    }

    macro_rules! route_list {
        ($route_list:ident, $capacity:literal) => {
            let mut route_contacts = [[0usize; 8]; $capacity];
            let mut routes: [Route<'_>; $capacity] = route_contacts.each_mut().map(|contacts| Route::new(contacts));
            let mut $route_list = RouteList::new(&mut routes);
        };
    }

    fn procedure() -> RouteComputationProcedure {
        RouteComputationProcedure::new(OneWayLightTimeMargin::default())
    }

    #[test]
    fn evaluates_a_route() {
        let mut contacts = contacts();
        let mut range_intervals = range_intervals();
        let contact_plan = ContactPlan::new(&mut contacts, &mut range_intervals);
        let route_times = procedure().evaluate(&contact_plan, A, &[0, 2], 1000).unwrap();

        assert_eq!(route_times.entry_node, B);
        assert_eq!(route_times.best_case_delivery_time, 1102);
        assert_eq!(route_times.termination_time, 1100);
        assert_eq!(procedure().evaluate(&contact_plan, A, &[2, 0], 1000), None);
        assert_eq!(procedure().evaluate(&contact_plan, A, &[0, 2], 1101), None);
        assert_eq!(procedure().evaluate(&contact_plan, A, &[], 1000), None);
    }

    #[test]
    fn computes_routes_in_order_of_best_case_delivery_time() {
        let mut contacts = contacts();
        let mut range_intervals = range_intervals();
        let contact_plan = ContactPlan::new(&mut contacts, &mut range_intervals);
        let procedure = procedure();

        workspace!(workspace);
        route_list!(route_list, 16);

        let first = procedure.compute_next_route(&contact_plan, &mut route_list, &mut workspace, A, D, 1000).unwrap().unwrap();

        assert_eq!(route_list.routes[first].contact_indices(), &[0, 2]);

        let second = procedure.compute_next_route(&contact_plan, &mut route_list, &mut workspace, A, D, 1000).unwrap().unwrap();

        assert_eq!(route_list.routes[second].contact_indices(), &[6, 8]);

        let third = procedure.compute_next_route(&contact_plan, &mut route_list, &mut workspace, A, D, 1000).unwrap().unwrap();

        assert_eq!(route_list.routes[third].contact_indices(), &[0, 8]);

        let mut previous_delivery_time = 1521;

        while let Some(index) = procedure.compute_next_route(&contact_plan, &mut route_list, &mut workspace, A, D, 1000).unwrap() {
            let route_times = procedure.evaluate(&contact_plan, A, route_list.routes[index].contact_indices(), 1000).unwrap();

            assert!(route_times.best_case_delivery_time >= previous_delivery_time);

            previous_delivery_time = route_times.best_case_delivery_time;
        }

        let computed: usize = route_list.computed_route_indices(D).count();

        assert!(computed > 3);

        for first_index in route_list.computed_route_indices(D) {
            for second_index in route_list.computed_route_indices(D) {
                if first_index != second_index {
                    assert_ne!(route_list.routes[first_index].contact_indices(), route_list.routes[second_index].contact_indices());
                }
            }
        }

        assert!(route_list.routes.iter().all(|route| route.state != RouteState::Candidate));
    }

    #[test]
    fn computes_a_loopback_route() {
        let mut contacts = contacts();
        let mut range_intervals = range_intervals();
        let contact_plan = ContactPlan::new(&mut contacts, &mut range_intervals);

        workspace!(workspace);
        route_list!(route_list, 4);

        let index = procedure().compute_next_route(&contact_plan, &mut route_list, &mut workspace, D, D, 1000).unwrap().unwrap();

        assert_eq!(route_list.routes[index].contact_indices(), &[3, 2]);

        while procedure().compute_next_route(&contact_plan, &mut route_list, &mut workspace, D, D, 1000).unwrap().is_some() {}

        assert!(route_list.computed_route_indices(D).any(|index| route_list.routes[index].contact_indices() == [11]));
    }

    #[test]
    fn finds_no_route_to_an_unreachable_destination() {
        let mut contacts = contacts();
        let mut range_intervals = range_intervals();
        let contact_plan = ContactPlan::new(&mut contacts, &mut range_intervals);

        workspace!(workspace);
        route_list!(route_list, 4);

        assert_eq!(procedure().compute_next_route(&contact_plan, &mut route_list, &mut workspace, A, 9, 1000), Ok(None));
        assert_eq!(procedure().compute_next_route(&contact_plan, &mut route_list, &mut workspace, A, D, 1600), Ok(None));
    }

    #[test]
    fn rejects_a_small_workspace_and_a_full_route_pool() {
        let mut contacts = contacts();
        let mut range_intervals = range_intervals();
        let contact_plan = ContactPlan::new(&mut contacts, &mut range_intervals);
        let mut earliest_arrival_times = [0u64; 4];
        let mut predecessors = [0usize; 16];
        let mut visited = [false; 16];
        let mut suppressed = [false; 16];
        let mut excluded_spur_contacts = [false; 16];
        let mut path = [0usize; 8];
        let mut small_workspace = RouteComputationWorkspace {
            earliest_arrival_times: &mut earliest_arrival_times,
            predecessors: &mut predecessors,
            visited: &mut visited,
            suppressed: &mut suppressed,
            excluded_spur_contacts: &mut excluded_spur_contacts,
            path: &mut path,
        };

        route_list!(route_list, 1);

        assert_eq!(procedure().compute_next_route(&contact_plan, &mut route_list, &mut small_workspace, A, D, 1000), Err(ContactGraphRoutingError::WorkspaceTooSmall));

        workspace!(workspace);

        procedure().compute_next_route(&contact_plan, &mut route_list, &mut workspace, A, D, 1000).unwrap();

        assert_eq!(procedure().compute_next_route(&contact_plan, &mut route_list, &mut workspace, A, D, 1000), Err(ContactGraphRoutingError::RoutePoolFull));
    }
}
