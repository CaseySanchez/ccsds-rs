//! Sends a bundle from node 1 to node 2 through two `AsyncBundleProtocolAgent`s driven by `run`, over `ccsds-io-rs` `tokio-udp` links on loopback as the convergence layer, on a tokio current-thread runtime.

use core::convert::Infallible;
use core::future::pending;
use core::pin::pin;
use core::time::Duration;
use std::time::SystemTime;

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
use ccsds_bp_rs::service::bundle_protocol_agent::BundleProtocolAgentError;
use ccsds_bp_rs::service::bundle_protocol_agent::BundleProtocolAgentInput;
use ccsds_bp_rs::service::bundle_protocol_agent::Clock;
use ccsds_bp_rs::service::bundle_protocol_agent::ConvergenceLayerRequest;
use ccsds_bp_rs::service::bundle_protocol_agent::async_bundle_protocol_agent::AsyncBundleProtocolAgent;
use ccsds_bp_rs::service::bundle_protocol_agent::bundle_protocol_agent::BundleProtocolAgent;
use ccsds_bp_rs::service::bundle_protocol_service::ClassOfService;
use ccsds_bp_rs::service::bundle_protocol_service::DeliveryFailureAction;
use ccsds_bp_rs::service::bundle_protocol_service::DeliveryOptions;
use ccsds_bp_rs::service::bundle_protocol_service::RegistrationState;
use ccsds_bp_rs::service::bundle_protocol_service::bundle_delivery_indication::BundleDeliveryIndication;
use ccsds_bp_rs::service::bundle_protocol_service::change_registration_state_request::ChangeRegistrationStateRequest;
use ccsds_bp_rs::service::bundle_protocol_service::local_bundle_identifier_indication::LocalBundleIdentifierIndication;
use ccsds_bp_rs::service::bundle_protocol_service::register_request::RegisterRequest;
use ccsds_bp_rs::service::bundle_protocol_service::send_request::SendRequest;
use ccsds_io_rs::alarm::Alarm;
use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;
use ccsds_io_rs::receive::Receive;
use ccsds_io_rs::select::Selected3;
use ccsds_io_rs::select::select3;
use ccsds_io_rs::tokio::channel::ChannelDeliver;
use ccsds_io_rs::tokio::channel::ChannelDeliverError;
use ccsds_io_rs::tokio::channel::ChannelReceive;
use ccsds_io_rs::tokio::udp::UdpLink;
use ccsds_io_rs::tokio::udp::UdpLinkError;
use tokio::net::UdpSocket;

const SENDING_NODE_NUMBER: u64 = 1;
const RECEIVING_NODE_NUMBER: u64 = 2;
const APPLICATION_DATA_UNIT: &[u8] = b"hello";
const BUNDLE_BUFFER_LENGTH: usize = 512;
const INPUT_BUFFER_LENGTH: usize = 64;
const APPLICATION_DATA_UNIT_BUFFER_LENGTH: usize = 64;
const APPLICATION_DATA_UNIT_CHANNEL_DEPTH: usize = 1;

// Seconds from the Unix epoch to the DTN epoch, 2000-01-01T00:00:00Z.
const DELAY_TOLERANT_NETWORKING_EPOCH_UNIX_SECONDS: u64 = 946_684_800;

type ApplicationDataUnit = heapless::Vec<u8, APPLICATION_DATA_UNIT_BUFFER_LENGTH>;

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

// Reads the DTN time from the tokio clock and waits on it, so that `run` waits on the clock the bundle protocol agent reads.
#[derive(Clone, Copy)]
struct TokioClock {
    start: tokio::time::Instant,
    delay_tolerant_networking_time_at_start: Duration,
}

impl TokioClock {
    fn new() -> Result<Self, &'static str> {
        let unix_time = match SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) {
            Ok(unix_time) => unix_time,
            Err(_) => return Err("system time precedes the Unix epoch"),
        };

        let delay_tolerant_networking_time_at_start = match unix_time.checked_sub(Duration::from_secs(DELAY_TOLERANT_NETWORKING_EPOCH_UNIX_SECONDS)) {
            Some(delay_tolerant_networking_time_at_start) => delay_tolerant_networking_time_at_start,
            None => return Err("system time precedes the DTN epoch"),
        };

        Ok(Self {
            start: tokio::time::Instant::now(),
            delay_tolerant_networking_time_at_start,
        })
    }
}

impl Clock for TokioClock {
    fn now(&self) -> DelayTolerantNetworkingTime {
        let delay_tolerant_networking_time = self.delay_tolerant_networking_time_at_start.saturating_add(self.start.elapsed());
        let nanoseconds = u64::from(delay_tolerant_networking_time.subsec_nanos());

        match DelayTolerantNetworkingTime::new(delay_tolerant_networking_time.as_secs(), nanoseconds) {
            Ok(now) => now,
            // The subsecond nanoseconds of a `Duration` are fewer than one second.
            Err(_) => unreachable!(),
        }
    }
}

impl Alarm for TokioClock {
    type Instant = DelayTolerantNetworkingTime;

    async fn wait_until(&mut self, instant: DelayTolerantNetworkingTime) {
        let delay_tolerant_networking_time = match Duration::from_secs(instant.seconds).checked_add(Duration::from_nanos(instant.nanoseconds)) {
            Some(delay_tolerant_networking_time) => delay_tolerant_networking_time,
            None => pending().await,
        };

        let elapsed = delay_tolerant_networking_time.saturating_sub(self.delay_tolerant_networking_time_at_start);

        match self.start.checked_add(elapsed) {
            Some(deadline) => tokio::time::sleep_until(deadline).await,
            None => pending().await,
        }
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

// Sends each bundle as one UDP datagram to the only neighbor, and receives each datagram as one bundle.
struct UdpConvergenceLayer {
    udp_link: UdpLink,
}

impl ErrorType for UdpConvergenceLayer {
    type Error = UdpLinkError;
}

impl<'a> Deliver<ConvergenceLayerRequest<'a, u64>> for UdpConvergenceLayer {
    async fn deliver(&mut self, convergence_layer_request: ConvergenceLayerRequest<'a, u64>) -> Result<(), UdpLinkError> {
        println!("bundle_udp_tokio: convergence layer request to neighbor {}, {:02X?}", convergence_layer_request.neighbor, convergence_layer_request.bundle);

        self.udp_link.deliver(convergence_layer_request.bundle).await
    }
}

impl Receive for UdpConvergenceLayer {
    type Item<'b> = &'b mut [u8];

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<&'b mut [u8], UdpLinkError> {
        self.udp_link.receive(buffer).await
    }
}

// Passes each delivered application data unit into a `ccsds-io-rs` `tokio-channel` channel.
struct Application {
    application_data_units: ChannelDeliver<ApplicationDataUnit>,
}

impl ErrorType for Application {
    type Error = ChannelDeliverError<heapless::CapacityError>;
}

impl<'a> Deliver<BundleDeliveryIndication<'a, &'a [u8]>> for Application {
    async fn deliver(&mut self, bundle_delivery_indication: BundleDeliveryIndication<'a, &'a [u8]>) -> Result<(), Self::Error> {
        println!("bundle_udp_tokio: BundleDelivery.indication {:02X?}", bundle_delivery_indication.application_data_unit);

        self.application_data_units.deliver(bundle_delivery_indication.application_data_unit).await
    }
}

impl Deliver<LocalBundleIdentifierIndication> for Application {
    async fn deliver(&mut self, local_bundle_identifier_indication: LocalBundleIdentifierIndication) -> Result<(), Self::Error> {
        println!("bundle_udp_tokio: LocalBundleIdentifier.indication {local_bundle_identifier_indication:?}");

        Ok(())
    }
}

// `AsyncBundleProtocolAgent::run` delivers an error of its provider here and continues.
impl Deliver<BundleProtocolAgentError> for Application {
    async fn deliver(&mut self, bundle_protocol_agent_error: BundleProtocolAgentError) -> Result<(), Self::Error> {
        println!("bundle_udp_tokio: {bundle_protocol_agent_error:?}");

        Ok(())
    }
}

// Returns the Send.request of the user application once, then waits indefinitely.
struct Inputs {
    send_request: Option<SendRequest<'static, &'static [u8]>>,
}

impl ErrorType for Inputs {
    type Error = Infallible;
}

impl Receive for Inputs {
    type Item<'b> = BundleProtocolAgentInput<'b, &'b [u8]>;

    async fn receive<'b>(&mut self, _buffer: &'b mut [u8]) -> Result<BundleProtocolAgentInput<'b, &'b [u8]>, Infallible> {
        match self.send_request.take() {
            Some(send_request) => Ok(BundleProtocolAgentInput::SendRequest(send_request)),
            None => pending().await,
        }
    }
}

// Declares a bundle protocol agent, and its storage, in the enclosing scope.
macro_rules! bundle_protocol_agent {
    ($bundle_protocol_agent:ident, $node_number:expr, $neighbor:expr, $clock:expr) => {
        let mut bundle_buffers = [[0u8; BUNDLE_BUFFER_LENGTH]; 4];
        let mut stored_bundles = bundle_buffers.each_mut().map(|buffer| StoredBundle::new(buffer));
        let mut registrations = [None; 2];
        let mut working_buffer = [0u8; 4096];
        let mut pending_aggregate_custody_signals: [PendingAggregateCustodySignal<'_>; 0] = [];
        let $bundle_protocol_agent = BundleProtocolAgent::new(
            Configuration { node_number: $node_number },
            $clock,
            StaticRouting { neighbor: $neighbor },
            BundleProtocolAgentState::new(&mut stored_bundles, &mut registrations, &mut working_buffer, &mut pending_aggregate_custody_signals, $clock.now()),
        );
    };
}

fn send_request() -> Result<SendRequest<'static, &'static [u8]>, &'static str> {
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

    match SendRequest::new(source, destination, report_to, ClassOfService::Normal, true, delivery_options, 3600, APPLICATION_DATA_UNIT) {
        Ok(send_request) => Ok(send_request),
        Err(_) => Err("invalid send request"),
    }
}

async fn run() -> Result<(), &'static str> {
    let clock = match TokioClock::new() {
        Ok(clock) => clock,
        Err(error) => return Err(error),
    };

    // Each node's convergence layer is a UDP socket on loopback that sends to the other node's socket.
    let sending_socket = match UdpSocket::bind("127.0.0.1:0").await {
        Ok(sending_socket) => sending_socket,
        Err(_) => return Err("sending socket bind failed"),
    };

    let receiving_socket = match UdpSocket::bind("127.0.0.1:0").await {
        Ok(receiving_socket) => receiving_socket,
        Err(_) => return Err("receiving socket bind failed"),
    };

    let (sending_address, receiving_address) = match (sending_socket.local_addr(), receiving_socket.local_addr()) {
        (Ok(sending_address), Ok(receiving_address)) => (sending_address, receiving_address),
        _ => return Err("socket address unavailable"),
    };

    let sending_convergence_layer = UdpConvergenceLayer { udp_link: UdpLink::new(sending_socket, receiving_address) };
    let receiving_convergence_layer = UdpConvergenceLayer { udp_link: UdpLink::new(receiving_socket, sending_address) };

    // Each user application receives its application data units through a channel.
    let (sending_application_data_unit_sender, _sending_application_data_unit_receiver) = tokio::sync::mpsc::channel(APPLICATION_DATA_UNIT_CHANNEL_DEPTH);
    let (receiving_application_data_unit_sender, receiving_application_data_unit_receiver) = tokio::sync::mpsc::channel(APPLICATION_DATA_UNIT_CHANNEL_DEPTH);
    let mut application_data_units = ChannelReceive::<ApplicationDataUnit>::new(receiving_application_data_unit_receiver);

    bundle_protocol_agent!(sending_bundle_protocol_agent, SENDING_NODE_NUMBER, RECEIVING_NODE_NUMBER, clock);
    bundle_protocol_agent!(receiving_bundle_protocol_agent, RECEIVING_NODE_NUMBER, SENDING_NODE_NUMBER, clock);

    let mut async_sending_bundle_protocol_agent = AsyncBundleProtocolAgent::new(sending_bundle_protocol_agent, sending_convergence_layer, Application { application_data_units: ChannelDeliver::new(sending_application_data_unit_sender) });
    let mut async_receiving_bundle_protocol_agent = AsyncBundleProtocolAgent::new(receiving_bundle_protocol_agent, receiving_convergence_layer, Application { application_data_units: ChannelDeliver::new(receiving_application_data_unit_sender) });

    // Register.request and ChangeRegistrationState.request: node 2 receives the bundles for ipn:2.1.
    let registered_endpoint_identifier = match InterplanetaryNetworkEndpointIdentifier::new(RECEIVING_NODE_NUMBER, 1) {
        Ok(registered_endpoint_identifier) => registered_endpoint_identifier,
        Err(_) => return Err("invalid registered endpoint ID"),
    };

    if async_receiving_bundle_protocol_agent.register_request(RegisterRequest::new(DeliveryFailureAction::Defer, registered_endpoint_identifier)).await.is_err() {
        return Err("register request failed");
    }

    if async_receiving_bundle_protocol_agent.change_registration_state_request(ChangeRegistrationStateRequest::new(registered_endpoint_identifier, RegistrationState::Active)).await.is_err() {
        return Err("change registration state request failed");
    }

    // The Send.request is an input of the sending node; the receiving node has none.
    let mut sending_inputs = match send_request() {
        Ok(send_request) => Inputs { send_request: Some(send_request) },
        Err(error) => return Err(error),
    };

    let mut receiving_inputs = Inputs { send_request: None };
    let mut sending_input_buffer = [0u8; INPUT_BUFFER_LENGTH];
    let mut sending_bundle_buffer = [0u8; BUNDLE_BUFFER_LENGTH];
    let mut receiving_input_buffer = [0u8; INPUT_BUFFER_LENGTH];
    let mut receiving_bundle_buffer = [0u8; BUNDLE_BUFFER_LENGTH];
    let mut application_data_unit_buffer = [0u8; APPLICATION_DATA_UNIT_BUFFER_LENGTH];

    // Both agents run until the receiving user application has the application data unit.
    let sending = pin!(async_sending_bundle_protocol_agent.run(&mut sending_inputs, &mut sending_input_buffer, &mut sending_bundle_buffer));
    let receiving = pin!(async_receiving_bundle_protocol_agent.run(&mut receiving_inputs, &mut receiving_input_buffer, &mut receiving_bundle_buffer));
    let delivered = pin!(application_data_units.receive(&mut application_data_unit_buffer));

    match select3(sending, receiving, delivered).await {
        Selected3::First(async_bundle_protocol_agent_error) => {
            println!("bundle_udp_tokio: sending node error {async_bundle_protocol_agent_error:?}");

            Err("sending node failed")
        },
        Selected3::Second(async_bundle_protocol_agent_error) => {
            println!("bundle_udp_tokio: receiving node error {async_bundle_protocol_agent_error:?}");

            Err("receiving node failed")
        },
        Selected3::Third(Ok(application_data_unit)) if application_data_unit == APPLICATION_DATA_UNIT => Ok(()),
        Selected3::Third(Ok(_)) => Err("unexpected application data unit"),
        Selected3::Third(Err(_)) => Err("application data unit channel failed"),
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let passed = match run().await {
        Ok(()) => true,
        Err(error) => {
            println!("bundle_udp_tokio: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("bundle_udp_tokio: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
