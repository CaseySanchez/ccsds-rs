//! Sends a bundle from node 1 to node 2 through two sync bundle protocol agents, passing each convergence layer request directly to the receiving agent.

use ccsds_bp_rs::function::RouteDecision;
use ccsds_bp_rs::function::Routing;
use ccsds_bp_rs::function::aggregate_custody_signal_state::pending_aggregate_custody_signal::PendingAggregateCustodySignal;
use ccsds_bp_rs::function::bundle_protocol_agent_state::StoredBundle;
use ccsds_bp_rs::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use ccsds_bp_rs::function::management_information_base::ManagementInformationBase;
use ccsds_bp_rs::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use ccsds_bp_rs::protocol_data_unit::bundle::bundle::Bundle;
use ccsds_bp_rs::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
use ccsds_bp_rs::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use ccsds_bp_rs::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
use ccsds_bp_rs::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;
use ccsds_bp_rs::service::bundle_protocol_agent::BundleProtocolAgentOutput;
use ccsds_bp_rs::service::bundle_protocol_agent::Clock;
use ccsds_bp_rs::service::bundle_protocol_agent::bundle_protocol_agent::BundleProtocolAgent;
use ccsds_bp_rs::service::bundle_protocol_service::ClassOfService;
use ccsds_bp_rs::service::bundle_protocol_service::DeliveryFailureAction;
use ccsds_bp_rs::service::bundle_protocol_service::DeliveryOptions;
use ccsds_bp_rs::service::bundle_protocol_service::RegistrationState;
use ccsds_bp_rs::service::bundle_protocol_service::change_registration_state_request::ChangeRegistrationStateRequest;
use ccsds_bp_rs::service::bundle_protocol_service::register_request::RegisterRequest;
use ccsds_bp_rs::service::bundle_protocol_service::send_request::SendRequest;

const SENDING_NODE_NUMBER: u64 = 1;
const RECEIVING_NODE_NUMBER: u64 = 2;
const APPLICATION_DATA_UNIT: &[u8] = b"hello";

struct Configuration {
    node_number: u64,
}

impl ManagementInformationBase for Configuration {
    fn node_number(&self) -> u64 {
        self.node_number
    }

    fn extended_class_of_service_block_type_code(&self) -> u8 {
        19
    }

    fn generates_status_reports(&self) -> bool {
        false
    }

    fn accepts_custody(&self, _bundle: &Bundle<'_>) -> bool {
        false
    }

    fn custody_transfer_countdown_interval(&self, _bundle: &Bundle<'_>) -> Option<u64> {
        None
    }

    fn fragments_bundles(&self) -> bool {
        false
    }

    fn aggregate_custody_signals_enabled(&self) -> bool {
        false
    }

    fn aggregate_custody_signal_maximum_bundle_length(&self) -> usize {
        256
    }

    fn aggregate_custody_signal_maximum_aggregation_time(&self) -> u64 {
        60
    }

    fn aggregate_custody_signal_lifetime(&self) -> u64 {
        3600
    }
}

// Returns the current DTN time. Call `BundleProtocolAgent::expire_timers` periodically to evaluate the deadlines against it.
struct FixedClock {
    now: DelayTolerantNetworkingTime,
}

impl Clock for FixedClock {
    fn now(&self) -> DelayTolerantNetworkingTime {
        self.now
    }
}

// Forwards every bundle to one neighbor. See ccsds-sabr-rs for routing from a contact plan.
struct StaticRouting {
    neighbor: u64,
}

impl Routing for StaticRouting {
    type Neighbor = u64;

    fn route(&mut self, _bundle: &Bundle<'_>, _extended_class_of_service: Option<&ExtendedClassOfServiceBlock>, _now: DelayTolerantNetworkingTime) -> RouteDecision<u64> {
        RouteDecision::Forward {
            neighbor: self.neighbor,
            maximum_bundle_length: None,
            unidirectional: false,
        }
    }
}

// Declares a bundle protocol agent, and its storage, in the enclosing scope.
macro_rules! bundle_protocol_agent {
    ($bundle_protocol_agent:ident, $node_number:expr, $neighbor:expr, $now:expr) => {
        let mut bundle_buffers = [[0u8; 512]; 4];
        let mut stored_bundles = bundle_buffers.each_mut().map(|buffer| StoredBundle::new(buffer));
        let mut registrations = [None; 2];
        let mut working_buffer = [0u8; 4096];
        let mut pending_aggregate_custody_signals: [PendingAggregateCustodySignal<'_>; 0] = [];
        let mut $bundle_protocol_agent = BundleProtocolAgent::new(
            Configuration { node_number: $node_number },
            FixedClock { now: $now },
            StaticRouting { neighbor: $neighbor },
            BundleProtocolAgentState::new(&mut stored_bundles, &mut registrations, &mut working_buffer, &mut pending_aggregate_custody_signals, $now),
        );
    };
}

fn run() -> Result<(), &'static str> {
    let now = match DelayTolerantNetworkingTime::new(10, 0) {
        Ok(now) => now,
        Err(_) => return Err("invalid DTN time"),
    };

    bundle_protocol_agent!(sending_bundle_protocol_agent, SENDING_NODE_NUMBER, RECEIVING_NODE_NUMBER, now);
    bundle_protocol_agent!(receiving_bundle_protocol_agent, RECEIVING_NODE_NUMBER, SENDING_NODE_NUMBER, now);

    // Register.request and ChangeRegistrationState.request: node 2 receives the bundles for ipn:2.1.
    let registered_endpoint_identifier = match InterplanetaryNetworkEndpointIdentifier::new(RECEIVING_NODE_NUMBER, 1) {
        Ok(registered_endpoint_identifier) => registered_endpoint_identifier,
        Err(_) => return Err("invalid registered endpoint ID"),
    };

    if receiving_bundle_protocol_agent.register_request(RegisterRequest::new(DeliveryFailureAction::Defer, registered_endpoint_identifier)).is_err() {
        return Err("register request failed");
    }

    if receiving_bundle_protocol_agent.change_registration_state_request(ChangeRegistrationStateRequest::new(registered_endpoint_identifier, RegistrationState::Active)).is_err() {
        return Err("change registration state request failed");
    }

    match receiving_bundle_protocol_agent.poll() {
        Ok(None) => (),
        Ok(Some(_)) => return Err("unexpected output after registration"),
        Err(_) => return Err("poll failed after registration"),
    }

    // Send.request
    let source = match EndpointIdentifier::decode(b"ipn:1.1") {
        Ok(source) => source,
        Err(_) => return Err("invalid source endpoint ID"),
    };

    let destination = match EndpointIdentifier::decode(b"ipn:2.1") {
        Ok(destination) => destination,
        Err(_) => return Err("invalid destination endpoint ID"),
    };

    let report_to = match EndpointIdentifier::decode(b"dtn:none") {
        Ok(report_to) => report_to,
        Err(_) => return Err("invalid report-to endpoint ID"),
    };

    let delivery_options = DeliveryOptions {
        bundle_processing_control_flags: BundleProcessingControlFlags::new(0),
        extended_class_of_service: None,
    };

    let send_request = match SendRequest::new(source, destination, report_to, ClassOfService::Normal, true, delivery_options, 3600, APPLICATION_DATA_UNIT) {
        Ok(send_request) => send_request,
        Err(_) => return Err("invalid send request"),
    };

    let local_bundle_identifier_indication = match sending_bundle_protocol_agent.send_request(send_request) {
        Ok(local_bundle_identifier_indication) => local_bundle_identifier_indication,
        Err(_) => return Err("send request failed"),
    };

    println!("sending_a_bundle_between_two_nodes: LocalBundleIdentifier.indication {local_bundle_identifier_indication:?}");

    // Pass each bundle to the convergence layer that reaches its neighbor, here the receiving bundle protocol agent.
    let mut forwarded = false;

    loop {
        match sending_bundle_protocol_agent.poll() {
            Ok(Some(BundleProtocolAgentOutput::ConvergenceLayerRequest(convergence_layer_request))) => {
                println!("sending_a_bundle_between_two_nodes: convergence layer request to neighbor {}, {:02X?}", convergence_layer_request.neighbor, convergence_layer_request.bundle);

                if convergence_layer_request.neighbor != RECEIVING_NODE_NUMBER {
                    return Err("unexpected neighbor");
                }

                if receiving_bundle_protocol_agent.receive(convergence_layer_request.bundle).is_err() {
                    return Err("bundle reception failed");
                }

                forwarded = true;
            },
            Ok(Some(BundleProtocolAgentOutput::BundleDeliveryIndication(_))) => return Err("unexpected delivery at the sending node"),
            Ok(None) => break,
            Err(_) => return Err("bundle forwarding failed"),
        }
    }

    if !forwarded {
        return Err("no bundle forwarded");
    }

    // BundleDelivery.indication
    let mut delivered = false;

    loop {
        match receiving_bundle_protocol_agent.poll() {
            Ok(Some(BundleProtocolAgentOutput::BundleDeliveryIndication(bundle_delivery_indication))) => {
                println!("sending_a_bundle_between_two_nodes: BundleDelivery.indication {:02X?}", bundle_delivery_indication.application_data_unit);

                if bundle_delivery_indication.application_data_unit != APPLICATION_DATA_UNIT {
                    return Err("unexpected application data unit");
                }

                delivered = true;
            },
            Ok(Some(BundleProtocolAgentOutput::ConvergenceLayerRequest(_))) => return Err("unexpected convergence layer request at the receiving node"),
            Ok(None) => break,
            Err(_) => return Err("bundle delivery failed"),
        }
    }

    if !delivered {
        return Err("no bundle delivered");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("sending_a_bundle_between_two_nodes: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("sending_a_bundle_between_two_nodes: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
