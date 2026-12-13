pub mod route_computation;

use crate::function::contact_plan::contact_plan::ContactPlan;

/// CCSDS 734.3-B-1 - 3.2.4 Route Computation
pub const NO_PREDECESSOR: usize = usize::MAX;

/// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteState {
    Free,
    Candidate,
    Computed,
}

/// CCSDS 734.3-B-1 - 1.4.1 Bundle Protocol Terms
#[derive(Debug, PartialEq, Eq)]
pub struct Route<'a> {
    pub contacts: &'a mut [usize],
    pub length: usize,
    pub destination_node: u64,
    pub state: RouteState,
    pub sequence_number: u64,
}

impl<'a> Route<'a> {
    /// CCSDS 734.3-B-1 - 1.4.1 Bundle Protocol Terms
    pub fn new(contacts: &'a mut [usize]) -> Self {
        Self {
            contacts,
            length: 0,
            destination_node: 0,
            state: RouteState::Free,
            sequence_number: 0,
        }
    }

    /// CCSDS 734.3-B-1 - 1.4.1 Bundle Protocol Terms
    pub fn contact_indices(&self) -> &[usize] {
        &self.contacts[..self.length]
    }

    /// CCSDS 734.3-B-1 - 2.3.2 Routing Lists
    pub fn termination_time(&self, contact_plan: &ContactPlan<'_>) -> Option<u64> {
        let mut termination_time = u64::MAX;

        for contact_index in self.contact_indices() {
            match contact_plan.contact(*contact_index) {
                Some(contact) => termination_time = termination_time.min(contact.end_time),
                None => return None,
            }
        }

        Some(termination_time)
    }
}

/// CCSDS 734.3-B-1 - 3.2.4 Route Computation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteTimes {
    pub entry_node: u64,
    pub best_case_delivery_time: u64,
    pub termination_time: u64,
}

/// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
#[derive(Debug, PartialEq, Eq)]
pub struct RouteComputationWorkspace<'a> {
    pub earliest_arrival_times: &'a mut [u64],
    pub predecessors: &'a mut [usize],
    pub visited: &'a mut [bool],
    pub suppressed: &'a mut [bool],
    pub excluded_spur_contacts: &'a mut [bool],
    pub path: &'a mut [usize],
}

/// CCSDS 734.3-B-1 - 2.3.2 Routing Lists
#[derive(Debug, PartialEq, Eq)]
pub struct RouteList<'a> {
    pub routes: &'a mut [Route<'a>],
    pub contact_plan_version: u64,
    pub next_sequence_number: u64,
}

impl<'a> RouteList<'a> {
    /// CCSDS 734.3-B-1 - 2.3.2 Routing Lists
    pub fn new(routes: &'a mut [Route<'a>]) -> Self {
        Self {
            routes,
            contact_plan_version: 0,
            next_sequence_number: 0,
        }
    }

    /// CCSDS 734.3-B-1 - 3.2.3 Route Pruning
    pub fn prune(&mut self, contact_plan: &ContactPlan<'_>, now: u64) {
        if self.contact_plan_version != contact_plan.version {
            for route in self.routes.iter_mut() {
                route.state = RouteState::Free;
            }

            self.contact_plan_version = contact_plan.version;
        }

        for route in self.routes.iter_mut() {
            if route.state != RouteState::Free && route.termination_time(contact_plan).is_none_or(|termination_time| termination_time <= now) {
                route.state = RouteState::Free;
            }
        }
    }

    /// CCSDS 734.3-B-1 - 2.3.2 Routing Lists
    pub fn computed_route_indices(&self, destination_node: u64) -> impl Iterator<Item = usize> + '_ {
        self.routes
            .iter()
            .enumerate()
            .filter(move |(_, route)| route.state == RouteState::Computed && route.destination_node == destination_node)
            .map(|(index, _)| index)
    }
}

#[cfg(test)]
pub(crate) mod test {
    use crate::function::contact_plan::Contact;
    use crate::function::contact_plan::RangeInterval;
    use crate::function::contact_plan::contact_plan::ContactPlan;
    use crate::function::route_computation::Route;
    use crate::function::route_computation::RouteList;
    use crate::function::route_computation::RouteState;

    pub(crate) const A: u64 = 1;
    pub(crate) const B: u64 = 2;
    pub(crate) const C: u64 = 3;
    pub(crate) const D: u64 = 4;

    // CCSDS 734.3-B-1 figures 3-2 and 3-3.
    pub(crate) fn contacts() -> [Option<Contact>; 16] {
        let mut contacts = [None; 16];
        let plan = [
            (A, B, 1000, 1100),
            (B, A, 1000, 1100),
            (B, D, 1100, 1200),
            (D, B, 1100, 1200),
            (A, C, 1100, 1200),
            (C, A, 1100, 1200),
            (A, B, 1300, 1400),
            (B, A, 1300, 1400),
            (B, D, 1400, 1500),
            (D, B, 1400, 1500),
            (C, D, 1500, 1600),
            (D, D, 1500, 1600),
        ];

        for (index, (sending_node, receiving_node, start_time, end_time)) in plan.into_iter().enumerate() {
            contacts[index] = Some(Contact::new(sending_node, receiving_node, start_time, end_time, 1000));
        }

        contacts
    }

    pub(crate) fn range_intervals() -> [Option<RangeInterval>; 8] {
        let mut range_intervals = [None; 8];
        let plan = [(A, B, 1000, 1100, 1), (A, C, 1100, 1200, 30), (B, D, 1400, 1500, 120), (C, D, 1500, 1600, 90), (A, B, 1300, 1400, 1), (B, D, 1100, 1200, 1), (D, D, 1500, 1600, 0)];

        for (index, (sending_node, receiving_node, start_time, end_time, range)) in plan.into_iter().enumerate() {
            range_intervals[index] = Some(RangeInterval {
                sending_node,
                receiving_node,
                start_time,
                end_time,
                range,
            });
        }

        range_intervals
    }

    #[test]
    fn computes_the_termination_time_of_a_route() {
        let mut contacts = contacts();
        let mut range_intervals = range_intervals();
        let contact_plan = ContactPlan::new(&mut contacts, &mut range_intervals);
        let mut route_contacts = [0, 2, 0];
        let mut route = Route::new(&mut route_contacts);

        route.length = 2;

        assert_eq!(route.contact_indices(), &[0, 2]);
        assert_eq!(route.termination_time(&contact_plan), Some(1100));

        route.contacts[1] = 15;

        assert_eq!(route.termination_time(&contact_plan), None);
    }

    #[test]
    fn prunes_terminated_routes_and_routes_of_a_changed_contact_plan() {
        let mut contacts = contacts();
        let mut range_intervals = range_intervals();
        let mut contact_plan = ContactPlan::new(&mut contacts, &mut range_intervals);
        let mut route_contacts_1 = [0, 2];
        let mut route_contacts_2 = [6, 8];
        let mut routes = [Route::new(&mut route_contacts_1), Route::new(&mut route_contacts_2)];

        for route in routes.iter_mut() {
            route.length = 2;
            route.destination_node = D;
            route.state = RouteState::Computed;
        }

        let mut route_list = RouteList::new(&mut routes);

        route_list.prune(&contact_plan, 1100);

        assert_eq!(route_list.computed_route_indices(D).count(), 1);
        assert_eq!(route_list.computed_route_indices(D).next(), Some(1));

        contact_plan.remove_range_interval(7);
        contact_plan.remove_range_interval(0);
        route_list.prune(&contact_plan, 1100);

        assert_eq!(route_list.computed_route_indices(D).count(), 0);
    }
}
