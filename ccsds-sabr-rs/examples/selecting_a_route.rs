//! Selects a route from node 1 to node 3 through node 2 with the Contact Graph Routing procedure and accounts for the transmission of the bundle in the backlog of the entry node.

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

// Node 1 reaches node 3 only through node 2: sending node, receiving node, start time, and end time of each contact.
const CONTACTS: [(u64, u64, u64, u64); 2] = [(1, 2, 1000, 1100), (2, 3, 1050, 1150)];

fn run() -> Result<(), &'static str> {
    let mut contacts = [None; 4];
    let mut range_intervals = [None; 4];
    let mut contact_plan = ContactPlan::new(&mut contacts, &mut range_intervals);

    for (sending_node, receiving_node, start_time, end_time) in CONTACTS {
        if contact_plan.add_contact(Contact::new(sending_node, receiving_node, start_time, end_time, 1000)).is_err() {
            return Err("invalid contact");
        }

        let range_interval = RangeInterval {
            sending_node,
            receiving_node,
            start_time,
            end_time,
            range: 1,
        };

        if contact_plan.add_range_interval(range_interval).is_err() {
            return Err("invalid range interval");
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
        Err(_) => return Err("routing failed"),
    };

    for candidate_route in &candidate_routes[..candidate_route_count] {
        println!("selecting_a_route: candidate route entry node {}, {} contacts, projected bundle arrival time {}", candidate_route.entry_node, candidate_route.contact_count, candidate_route.projected_bundle_arrival_time);
    }

    if candidate_route_count != 1 || candidate_routes[0].entry_node != 2 || candidate_routes[0].contact_count != 2 {
        return Err("unexpected candidate routes");
    }

    // The bundle is queued for transmission to the entry node of the selected route.
    println!("selecting_a_route: applicable backlog of node 2 after routing {}", state.applicable_backlog(2, 1));

    if state.applicable_backlog(2, 1) != bundle.estimated_volume_consumption {
        return Err("unexpected backlog after routing");
    }

    // Report the transmission of the bundle to remove it from the backlog.
    state.transmitted(2, 1, bundle.estimated_volume_consumption);

    println!("selecting_a_route: applicable backlog of node 2 after transmission {}", state.applicable_backlog(2, 1));

    if state.applicable_backlog(2, 1) != 0 {
        return Err("unexpected backlog after transmission");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("selecting_a_route: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("selecting_a_route: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
