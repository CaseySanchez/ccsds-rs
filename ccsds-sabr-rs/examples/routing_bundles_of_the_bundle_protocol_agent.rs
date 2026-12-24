//! Routes an encoded bundle from node 1 to node 3 through `BundleProtocolRouting`, calling the `Routing` methods of `ccsds-bp-rs` in the order the Bundle Protocol Agent calls them.

use ccsds_bp_rs::function::RouteDecision;
use ccsds_bp_rs::function::Routing;
use ccsds_bp_rs::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use ccsds_bp_rs::protocol_data_unit::block_processing_control_flags::block_processing_control_flags::BlockProcessingControlFlags;
use ccsds_bp_rs::protocol_data_unit::bundle::bundle::Bundle;
use ccsds_bp_rs::protocol_data_unit::bundle::canonical_bundle_blocks::CanonicalBundleBlocks;
use ccsds_bp_rs::protocol_data_unit::bundle_processing_control_flags::Priority;
use ccsds_bp_rs::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
use ccsds_bp_rs::protocol_data_unit::canonical_bundle_block::canonical_bundle_block::CanonicalBundleBlock;
use ccsds_bp_rs::protocol_data_unit::endpoint_identifier::dictionary::Dictionary;
use ccsds_bp_rs::protocol_data_unit::endpoint_identifier::dictionary_mut::DictionaryMut;
use ccsds_bp_rs::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use ccsds_bp_rs::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
use ccsds_bp_rs::protocol_data_unit::primary_bundle_block::primary_bundle_block::PrimaryBundleBlock;
use ccsds_sabr_rs::function::bundle_protocol_routing::bundle_protocol_routing::BundleProtocolRouting;
use ccsds_sabr_rs::function::contact_graph_routing::CandidateRoute;
use ccsds_sabr_rs::function::contact_graph_routing::contact_graph_routing::ContactGraphRoutingProcedure;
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

// Payload of the bundle.
const PAYLOAD: [u8; 100] = [0x55; 100];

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
    let state = ContactGraphRoutingState::new(contact_plan, RouteList::new(&mut routes), workspace, &mut queued_volumes, &mut excluded_neighbors);

    // The routing of node 1, passed to `BundleProtocolAgent::new` as the `routing` argument.
    let procedure = ContactGraphRoutingProcedure::new(RouteComputationProcedure::new(OneWayLightTimeMargin::default()));
    let mut candidate_routes = [CandidateRoute::default(); 4];
    let mut routing = BundleProtocolRouting::new(state, procedure, 1, &mut candidate_routes);

    // Encode a bundle of normal priority from ipn:1.1 to ipn:3.1 created at time 0 with a lifetime of 5000 seconds.
    let destination_endpoint_identifier = match EndpointIdentifier::new(b"ipn", b"3.1") {
        Ok(endpoint_identifier) => endpoint_identifier,
        Err(_) => return Err("invalid destination endpoint identifier"),
    };

    let source_endpoint_identifier = match EndpointIdentifier::new(b"ipn", b"1.1") {
        Ok(endpoint_identifier) => endpoint_identifier,
        Err(_) => return Err("invalid source endpoint identifier"),
    };

    let mut dictionary_buffer = [0u8; 64];
    let mut dictionary = DictionaryMut::new(&mut dictionary_buffer);

    let destination = match dictionary.insert(&destination_endpoint_identifier) {
        Ok(endpoint_identifier_reference) => endpoint_identifier_reference,
        Err(_) => return Err("dictionary full"),
    };

    let source = match dictionary.insert(&source_endpoint_identifier) {
        Ok(endpoint_identifier_reference) => endpoint_identifier_reference,
        Err(_) => return Err("dictionary full"),
    };

    let mut bundle_processing_control_flags = BundleProcessingControlFlags::new(0);

    if bundle_processing_control_flags.set_priority(Priority::Normal).is_err() {
        return Err("invalid priority");
    }

    let primary_bundle_block = PrimaryBundleBlock::new(bundle_processing_control_flags, destination, source, source, source, CreationTimestamp::new(0, 0), 5000, Dictionary::new(dictionary.buffer()), None, None);
    let mut block_processing_control_flags = BlockProcessingControlFlags::default();

    block_processing_control_flags.set_last_block(true);

    let canonical_bundle_blocks = [CanonicalBundleBlock::bundle_payload_block(block_processing_control_flags, &PAYLOAD)];
    let mut buffer = [0u8; 256];

    let bundle_length = match Bundle::new(primary_bundle_block, CanonicalBundleBlocks::Decoded(&canonical_bundle_blocks)).encode(&mut buffer) {
        Ok(bundle_length) => bundle_length,
        Err(_) => return Err("bundle encoding failed"),
    };

    let bundle = match Bundle::decode(&buffer[..bundle_length]) {
        Ok((bundle, _)) => bundle,
        Err(_) => return Err("bundle decoding failed"),
    };

    // The agent asks for a route at time 1000.
    let now = DelayTolerantNetworkingTime { seconds: 1000, nanoseconds: 0 };
    let route_decision = routing.route(&bundle, None, now);

    println!("routing_bundles_of_the_bundle_protocol_agent: {:?}", route_decision);

    let neighbor = match route_decision {
        RouteDecision::Forward { neighbor, .. } => neighbor,
        RouteDecision::Contraindicated { .. } => return Err("forwarding contraindicated"),
    };

    if neighbor != 2 {
        return Err("unexpected neighbor");
    }

    // A bundle that is not critical is forwarded to the entry node of the selected route only.
    println!("routing_bundles_of_the_bundle_protocol_agent: additional neighbor {:?}", routing.additional_neighbor(0));

    if routing.additional_neighbor(0).is_some() {
        return Err("unexpected additional neighbor");
    }

    let estimated_volume_consumption = BundleProtocolRouting::estimated_volume_consumption(&bundle, bundle_length);

    println!("routing_bundles_of_the_bundle_protocol_agent: applicable backlog of node 2 after routing {}", routing.state.applicable_backlog(2, 1));

    if routing.state.applicable_backlog(2, 1) != estimated_volume_consumption {
        return Err("unexpected backlog after routing");
    }

    // The agent reports the transmission of the bundle to the neighbor.
    routing.transmitted(neighbor, &bundle, None, bundle_length);

    println!("routing_bundles_of_the_bundle_protocol_agent: applicable backlog of node 2 after transmission {}", routing.state.applicable_backlog(2, 1));

    if routing.state.applicable_backlog(2, 1) != 0 {
        return Err("unexpected backlog after transmission");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("routing_bundles_of_the_bundle_protocol_agent: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("routing_bundles_of_the_bundle_protocol_agent: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
