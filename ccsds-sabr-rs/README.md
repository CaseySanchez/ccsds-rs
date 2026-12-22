# ccsds-sabr-rs

Implements the [CCSDS 734.3-B-1 Schedule-Aware Bundle Routing](https://ccsds.org/publications/bluebooks/entry/3167/) standard.

## Dependencies

Each crate below implements a document that CCSDS 734.3-B-1 references normatively (1.5 References).

| Crate | Reference |
| --- | --- |
| [ccsds-bp-rs](../ccsds-bp-rs/) | [1] CCSDS 734.2-B-1 CCSDS Bundle Protocol Specification |

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the Contact Graph Routing procedures (CCSDS 734.3-B-1 3). |

## Examples

The routing procedures are pure computations over a caller-supplied contact plan, route list, and workspace. Nodes are identified by node number, times are in seconds, ranges are in light seconds, and data rates are in octets per second.

### Selecting a Route

```rust
use ccsds_sabr_rs::function::contact_graph_routing::CandidateRoute;
use ccsds_sabr_rs::function::contact_graph_routing::RoutingBundle;
use ccsds_sabr_rs::function::contact_graph_routing::contact_graph_routing::ContactGraphRoutingProcedure;
use ccsds_sabr_rs::function::contact_graph_routing::estimated_volume_consumption;
use ccsds_sabr_rs::function::contact_graph_routing_state::contact_graph_routing_state::ContactGraphRoutingState;
use ccsds_sabr_rs::function::contact_plan::Contact;
use ccsds_sabr_rs::function::contact_plan::OneWayLightTimeMargin;
use ccsds_sabr_rs::function::contact_plan::RangeInterval;
use ccsds_sabr_rs::function::contact_plan::contact_plan::ContactPlan;
use ccsds_sabr_rs::function::route_computation::Route;
use ccsds_sabr_rs::function::route_computation::RouteComputationWorkspace;
use ccsds_sabr_rs::function::route_computation::RouteList;
use ccsds_sabr_rs::function::route_computation::route_computation::RouteComputationProcedure;

// Node 1 reaches node 3 only through node 2.
let mut contacts = [None; 4];
let mut range_intervals = [None; 4];
let mut contact_plan = ContactPlan::new(&mut contacts, &mut range_intervals);

for (sending_node, receiving_node, start_time, end_time) in [(1, 2, 1000, 1100), (2, 3, 1050, 1150)] {
    if let Err(contact_graph_routing_error) = contact_plan.add_contact(Contact::new(sending_node, receiving_node, start_time, end_time, 1000)) {
        panic!("invalid contact: {:?}", contact_graph_routing_error);
    }

    let range_interval = RangeInterval {
        sending_node,
        receiving_node,
        start_time,
        end_time,
        range: 1,
    };

    if let Err(contact_graph_routing_error) = contact_plan.add_range_interval(range_interval) {
        panic!("invalid range interval: {:?}", contact_graph_routing_error);
    }
}

// Storage for the computed routes, the route computation, the backlog of each neighbor, and the excluded neighbors.
let mut route_contacts = [[0usize; 4]; 4];
let mut routes = route_contacts.each_mut().map(|contacts| Route::new(contacts));
let workspace = RouteComputationWorkspace {
    earliest_arrival_times: &mut [0; 4],
    predecessors: &mut [0; 4],
    visited: &mut [false; 4],
    suppressed: &mut [false; 4],
    excluded_spur_contacts: &mut [false; 4],
    path: &mut [0; 4],
};
let mut queued_volumes = [None; 4];
let mut excluded_neighbors = [None; 4];
let mut state = ContactGraphRoutingState::new(contact_plan, RouteList::new(&mut routes), workspace, &mut queued_volumes, &mut excluded_neighbors);

// Route a bundle with a 40-octet header and a 960-octet payload from node 1 to node 3 at time 1000.
let bundle = RoutingBundle {
    destination_node: 3,
    expiration_time: 5000,
    estimated_volume_consumption: estimated_volume_consumption(40, 960),
    priority: 1,
    is_critical: false,
    is_fragmentation_permitted: true,
    is_custodial: false,
    previous_node: None,
    is_reforwarded_due_to_custody_refusal: false,
};

let contact_graph_routing_procedure = ContactGraphRoutingProcedure::new(RouteComputationProcedure::new(OneWayLightTimeMargin::default()));
let mut candidate_routes = [CandidateRoute::default(); 4];

let candidate_route_count = match contact_graph_routing_procedure.route(&mut state, 1, &bundle, 1000, &mut candidate_routes) {
    Ok(candidate_route_count) => candidate_route_count,
    Err(contact_graph_routing_error) => panic!("routing failed: {:?}", contact_graph_routing_error),
};

// Queue the bundle for transmission to the entry node of the selected route.
assert_eq!(candidate_route_count, 1);
assert_eq!(candidate_routes[0].entry_node, 2);
assert_eq!(candidate_routes[0].contact_count, 2);
assert_eq!(state.applicable_backlog(2, 1), bundle.estimated_volume_consumption);

// Report the transmission of the bundle to remove it from the backlog.
state.transmitted(2, 1, bundle.estimated_volume_consumption);

assert_eq!(state.applicable_backlog(2, 1), 0);
```

### Routing Bundles of the Bundle Protocol Agent

`BundleProtocolRouting` implements the `Routing` trait of [ccsds-bp-rs](../ccsds-bp-rs/) with the same state and procedure. Pass it to `BundleProtocolAgent::new` as the `routing` argument.
