//! Publishes one message through the `ccsds-ams-rs` async wrappers of a configuration server, a registrar, and a publishing and a subscribing module, each driven by `run` over `ccsds-io-rs` `tokio-udp` links on loopback, on a tokio current-thread runtime.

use core::fmt::Debug;
use core::future::pending;
use core::future::poll_fn;
use core::task::Poll;
use core::time::Duration;
use std::net::SocketAddr;

use ccsds_ams_rs::function::MetaAmsConfiguration;
use ccsds_ams_rs::function::MetaAmsIndication;
use ccsds_ams_rs::function::Outbox;
use ccsds_ams_rs::function::Transmission;
use ccsds_ams_rs::function::configuration_server_state::NotedCellRegistrar;
use ccsds_ams_rs::function::configuration_server_state::configuration_server_state::ConfigurationServerState;
use ccsds_ams_rs::function::management_information_base::CommonManagementInformationBase;
use ccsds_ams_rs::function::management_information_base::ConfigurationServerManagementInformationBase;
use ccsds_ams_rs::function::management_information_base::ModuleManagementInformationBase;
use ccsds_ams_rs::function::management_information_base::RegistrarManagementInformationBase;
use ccsds_ams_rs::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
use ccsds_ams_rs::function::module_state::NotedAssertion;
use ccsds_ams_rs::function::module_state::NotedModule;
use ccsds_ams_rs::function::module_state::PendingQuery;
use ccsds_ams_rs::function::module_state::module_state::ModuleState;
use ccsds_ams_rs::function::registrar_state::NotedRegistrar;
use ccsds_ams_rs::function::registrar_state::RegisteredModule;
use ccsds_ams_rs::function::registrar_state::registrar_state::RegistrarState;
use ccsds_ams_rs::service::asynchronous_message_service::DeliveryPointSpecification;
use ccsds_ams_rs::service::asynchronous_message_service::Diligence;
use ccsds_ams_rs::service::asynchronous_message_service::Indication;
use ccsds_ams_rs::service::asynchronous_message_service::Sequence;
use ccsds_ams_rs::service::asynchronous_message_service::ServiceMode;
use ccsds_ams_rs::service::asynchronous_message_service::assert_subscription_request::AssertSubscriptionRequest;
use ccsds_ams_rs::service::asynchronous_message_service::publish_request::PublishRequest;
use ccsds_ams_rs::service::asynchronous_message_service::register_request::RegisterRequest;
use ccsds_ams_rs::service::configuration_server::ConfigurationServerError;
use ccsds_ams_rs::service::configuration_server::async_configuration_server::AsyncConfigurationServer;
use ccsds_ams_rs::service::configuration_server::configuration_server::ConfigurationServer;
use ccsds_ams_rs::service::module::AsyncModuleError;
use ccsds_ams_rs::service::module::Clock;
use ccsds_ams_rs::service::module::ModuleError;
use ccsds_ams_rs::service::module::ModuleInput;
use ccsds_ams_rs::service::module::async_module::AsyncModule;
use ccsds_ams_rs::service::module::module::Module;
use ccsds_ams_rs::service::registrar::RegistrarError;
use ccsds_ams_rs::service::registrar::async_registrar::AsyncRegistrar;
use ccsds_ams_rs::service::registrar::registrar::Registrar;
use ccsds_ams_rs::service::transport_service::transport_indication::TransportIndication;
use ccsds_ams_rs::service::transport_service::transport_request::TransportRequest;
use ccsds_io_rs::alarm::Alarm;
use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;
use ccsds_io_rs::receive::Receive;
use ccsds_io_rs::tokio::udp::UdpLink;
use ccsds_io_rs::tokio::udp::UdpLinkError;
use tokio::io::ReadBuf;
use tokio::net::UdpSocket;
use tokio::time::Instant;

// Each transport service address is one ASCII digit, which is also its endpoint name.
const CONFIGURATION_SERVER_ADDRESS: u8 = b'1';
const REGISTRAR_ADDRESS: u8 = b'2';
const PUBLISHER_META_AMS_ADDRESS: u8 = b'3';
const SUBSCRIBER_META_AMS_ADDRESS: u8 = b'4';
const PUBLISHER_ADDRESS: u8 = b'5';
const SUBSCRIBER_ADDRESS: u8 = b'6';

const CONTINUUM_NUMBER: u16 = 1;
const VENTURE_NUMBER: u8 = 1;
const ROLE_NUMBER: u8 = 3;
const SUBJECT_NUMBER: i16 = 5;
const APPLICATION_DATA: &[u8] = b"hello";
const TRANSPORT_SERVICE_NAME: &[u8] = b"udp";
const TRANSPORT_SERVICE_DATA_UNIT_LENGTH: usize = 1024;
const TIMEOUT: Duration = Duration::from_secs(10);

const BEST_EFFORT: ServiceMode = ServiceMode {
    sequence: Sequence::ArrivalOrder,
    diligence: Diligence::BestEffort,
};

// The P-field of the time code in each MAMS PDU: 1958 January 1 epoch, 4 octets of the basic time unit, 1 octet of the fractional time unit.
const META_AMS_CONFIGURATION: MetaAmsConfiguration<'static> = MetaAmsConfiguration {
    checksum_flag: true,
    time_code_preamble_field: &[0b0001_1101],
};

const PUBLISHER_DELIVERY_SPECIFICATION: [DeliveryPointSpecification<'static>; 1] = [DeliveryPointSpecification {
    transport_service_name: TRANSPORT_SERVICE_NAME,
    transport_service_endpoint_specification: &[PUBLISHER_ADDRESS],
}];

const SUBSCRIBER_DELIVERY_SPECIFICATION: [DeliveryPointSpecification<'static>; 1] = [DeliveryPointSpecification {
    transport_service_name: TRANSPORT_SERVICE_NAME,
    transport_service_endpoint_specification: &[SUBSCRIBER_ADDRESS],
}];

// A registrar accepts registrations once the module loss imputation interval (600 ms) has elapsed since it started.
const PUBLISHER_STEPS: [(Duration, Step); 2] = [
    (Duration::from_millis(1000), Step::Register { meta_ams_endpoint_name: &[PUBLISHER_META_AMS_ADDRESS], delivery_specification: &PUBLISHER_DELIVERY_SPECIFICATION }),
    (Duration::from_millis(2000), Step::Publish),
];

const SUBSCRIBER_STEPS: [(Duration, Step); 2] = [
    (Duration::from_millis(1250), Step::Register { meta_ams_endpoint_name: &[SUBSCRIBER_META_AMS_ADDRESS], delivery_specification: &SUBSCRIBER_DELIVERY_SPECIFICATION }),
    (Duration::from_millis(1500), Step::AssertSubscription),
];

struct Configuration;

impl CommonManagementInformationBase for Configuration {
    type Address = u8;
    type Error = &'static str;

    fn local_continuum_number(&self) -> u16 {
        CONTINUUM_NUMBER
    }

    fn configuration_server_response_interval(&self) -> Duration {
        Duration::from_secs(1)
    }

    fn registrar_response_interval(&self) -> Duration {
        Duration::from_secs(1)
    }

    fn registrar_heartbeat_interval(&self) -> Duration {
        Duration::from_millis(100)
    }

    fn missing_heartbeat_limit(&self) -> u32 {
        3
    }

    fn configuration_server_addresses(&self) -> &[u8] {
        &[CONFIGURATION_SERVER_ADDRESS]
    }

    fn meta_ams_address(&self, meta_ams_endpoint_name: &[u8]) -> Option<u8> {
        meta_ams_endpoint_name.first().copied()
    }

    // This cell does not authenticate. Sign and verify MAMS PDUs here otherwise.
    fn digital_signature(&self, _buffer: &mut [u8]) -> Result<usize, &'static str> {
        Ok(0)
    }

    fn is_authentic(&self, _senders_venture_number: u8, _senders_unit_number: u16, _senders_role_number: u8, _digital_signature: &[u8]) -> bool {
        true
    }
}

impl ConfigurationServerManagementInformationBase for Configuration {
    fn is_known_cell(&self, venture_number: u8, unit_number: u16) -> bool {
        venture_number == VENTURE_NUMBER && unit_number == 0
    }

    fn number_of_cells(&self, _venture_number: u8) -> usize {
        1
    }
}

impl RegistrarManagementInformationBase for Configuration {
    fn resynchronization_interval(&self) -> Duration {
        Duration::from_secs(10)
    }
}

impl ModuleManagementInformationBase for Configuration {
    fn unit_contains(&self, containing_unit_number: u16, contained_unit_number: u16) -> bool {
        containing_unit_number == contained_unit_number
    }

    fn is_authorized_sender(&self, _subject_number: i16, _role_number: Option<u8>) -> bool {
        true
    }

    fn is_authorized_receiver(&self, _subject_number: i16, _role_number: Option<u8>) -> bool {
        true
    }

    // Marshal, and encrypt where the subject requires it, the application data here.
    fn encode_application_data(&self, _subject_number: i16, application_data: &[u8], buffer: &mut [u8]) -> Result<usize, &'static str> {
        match buffer.get_mut(..application_data.len()) {
            Some(encoded_application_data) => encoded_application_data.copy_from_slice(application_data),
            None => return Err("application data buffer too short"),
        }

        Ok(application_data.len())
    }

    fn decode_application_data(&self, subject_number: i16, application_data: &[u8], buffer: &mut [u8]) -> Result<usize, &'static str> {
        self.encode_application_data(subject_number, application_data, buffer)
    }

    fn venture_number(&self, application_name: &[u8], authority_name: &[u8]) -> Option<u8> {
        if application_name == b"application" && authority_name == b"authority" { Some(VENTURE_NUMBER) } else { None }
    }

    fn primary_transport_service_name(&self) -> &[u8] {
        TRANSPORT_SERVICE_NAME
    }

    fn default_meta_ams_delivery_point_specification(&self) -> &[u8] {
        b"0"
    }

    fn default_delivery_specification(&self) -> &[DeliveryPointSpecification<'_>] {
        &[]
    }

    fn endpoint_name(&self, _transport_service_name: &[u8], transport_service_endpoint_specification: &[u8], buffer: &mut [u8]) -> Result<usize, &'static str> {
        match buffer.get_mut(..transport_service_endpoint_specification.len()) {
            Some(endpoint_name) => endpoint_name.copy_from_slice(transport_service_endpoint_specification),
            None => return Err("endpoint name buffer too short"),
        }

        Ok(transport_service_endpoint_specification.len())
    }

    fn transport_service_mode(&self, _transport_service_name: &[u8]) -> Option<ServiceMode> {
        Some(BEST_EFFORT)
    }

    fn delivery_vector_number(&self, _service_mode: ServiceMode) -> u8 {
        1
    }

    fn service_mode(&self, _delivery_vector_number: u8) -> Option<ServiceMode> {
        Some(BEST_EFFORT)
    }

    fn delivery_point_address(&self, _transport_service_name: &[u8], endpoint_name: &[u8]) -> Option<u8> {
        endpoint_name.first().copied()
    }
}

// Measures time from one origin shared by every provider, so that each `Alarm` waits on the clock its provider reads.
#[derive(Clone, Copy)]
struct TokioClock {
    origin: Instant,
}

impl Clock for TokioClock {
    fn now(&self) -> Duration {
        self.origin.elapsed()
    }
}

impl Alarm for TokioClock {
    type Instant = Duration;

    async fn wait_until(&mut self, instant: Duration) {
        match self.origin.checked_add(instant) {
            Some(deadline) => tokio::time::sleep_until(deadline).await,
            None => pending().await,
        }
    }
}

type ExampleModule<'s> = Module<'s, Configuration, TokioClock, u8>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TransportServiceError {
    UdpLinkError(UdpLinkError),
    UnknownDestination,
}

/// The UDP link to one peer endpoint. The link a datagram arrives on identifies its source.
struct Peer {
    address: u8,
    udp_link: UdpLink,
}

/// The transport service of one endpoint.
struct UdpTransportService<const PEERS: usize> {
    peers: [Peer; PEERS],
}

impl<const PEERS: usize> ErrorType for UdpTransportService<PEERS> {
    type Error = TransportServiceError;
}

impl<'a, const PEERS: usize> Deliver<TransportRequest<'a, u8>> for UdpTransportService<PEERS> {
    async fn deliver(&mut self, transport_request: TransportRequest<'a, u8>) -> Result<(), TransportServiceError> {
        let peer = match self.peers.iter_mut().find(|peer| peer.address == transport_request.destination_transport_service_address) {
            Some(peer) => peer,
            None => return Err(TransportServiceError::UnknownDestination),
        };

        match peer.udp_link.deliver(transport_request.transport_service_data_unit).await {
            Ok(()) => Ok(()),
            Err(udp_link_error) => Err(TransportServiceError::UdpLinkError(udp_link_error)),
        }
    }
}

impl<const PEERS: usize> Receive for UdpTransportService<PEERS> {
    type Item<'b> = TransportIndication<'b, u8>;

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<TransportIndication<'b, u8>, TransportServiceError> {
        // Polls the socket of every link, so that a datagram on any of them completes the reception. Dropping this future loses no datagram.
        let reception = poll_fn(|context| {
            for (index, peer) in self.peers.iter().enumerate() {
                let mut read_buffer = ReadBuf::new(&mut *buffer);

                match peer.udp_link.socket().poll_recv_from(context, &mut read_buffer) {
                    Poll::Ready(Ok(_)) => return Poll::Ready(Ok((index, read_buffer.filled().len()))),
                    Poll::Ready(Err(error)) => return Poll::Ready(Err(error.kind())),
                    Poll::Pending => (),
                }
            }

            Poll::Pending
        });

        let (index, length) = match reception.await {
            Ok(received) => received,
            Err(error_kind) => return Err(TransportServiceError::UdpLinkError(UdpLinkError::Io(error_kind))),
        };

        match (self.peers.get(index), buffer.get(..length)) {
            (Some(peer), Some(transport_service_data_unit)) => Ok(TransportIndication::new(transport_service_data_unit, peer.address, 0)),
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UserError {
    FaultIndication,
    ProviderError,
    // `run` returns when the user rejects an indication, so the subscriber's user ends it once the message is delivered.
    MessageDelivered,
}

/// Prints each indication delivered to the user of a module.
struct ModuleUser {
    name: &'static str,
}

impl ErrorType for ModuleUser {
    type Error = UserError;
}

impl<'a> Deliver<Indication<'a>> for ModuleUser {
    async fn deliver(&mut self, indication: Indication<'a>) -> Result<(), UserError> {
        println!("message_udp_tokio: {} {:?}", self.name, indication);

        match indication {
            Indication::MessageIndication(message_indication) if message_indication.subject_number == SUBJECT_NUMBER && message_indication.application_data == Some(APPLICATION_DATA) => Err(UserError::MessageDelivered),
            Indication::FaultIndication(_) => Err(UserError::FaultIndication),
            _ => Ok(()),
        }
    }
}

// `AsyncModule::run` delivers an error of its provider here, and ends when the user rejects it.
impl<ManagementInformationBaseError: Debug> Deliver<ModuleError<ManagementInformationBaseError>> for ModuleUser {
    async fn deliver(&mut self, module_error: ModuleError<ManagementInformationBaseError>) -> Result<(), UserError> {
        println!("message_udp_tokio: {} {module_error:?}", self.name);

        Err(UserError::ProviderError)
    }
}

/// Prints each indication delivered to the user of a registrar or a configuration server.
struct MetaAmsUser {
    name: &'static str,
}

impl ErrorType for MetaAmsUser {
    type Error = UserError;
}

impl Deliver<MetaAmsIndication> for MetaAmsUser {
    async fn deliver(&mut self, meta_ams_indication: MetaAmsIndication) -> Result<(), UserError> {
        println!("message_udp_tokio: {} {:?}", self.name, meta_ams_indication);

        match meta_ams_indication {
            MetaAmsIndication::FaultIndication(_) => Err(UserError::FaultIndication),
            _ => Ok(()),
        }
    }
}

// `AsyncRegistrar::run` delivers an error of its provider here, and ends when the user rejects it.
impl<ManagementInformationBaseError: Debug> Deliver<RegistrarError<ManagementInformationBaseError>> for MetaAmsUser {
    async fn deliver(&mut self, registrar_error: RegistrarError<ManagementInformationBaseError>) -> Result<(), UserError> {
        println!("message_udp_tokio: {} {registrar_error:?}", self.name);

        Err(UserError::ProviderError)
    }
}

// `AsyncConfigurationServer::run` delivers an error of its provider here, and ends when the user rejects it.
impl<ManagementInformationBaseError: Debug> Deliver<ConfigurationServerError<ManagementInformationBaseError>> for MetaAmsUser {
    async fn deliver(&mut self, configuration_server_error: ConfigurationServerError<ManagementInformationBaseError>) -> Result<(), UserError> {
        println!("message_udp_tokio: {} {configuration_server_error:?}", self.name);

        Err(UserError::ProviderError)
    }
}

#[derive(Clone, Copy)]
enum Step {
    Register { meta_ams_endpoint_name: &'static [u8], delivery_specification: &'static [DeliveryPointSpecification<'static>] },
    AssertSubscription,
    Publish,
}

/// Passes each request of the user of a module at its scheduled time, then never completes.
struct ScriptedInputs {
    clock: TokioClock,
    steps: &'static [(Duration, Step)],
    index: usize,
}

impl ErrorType for ScriptedInputs {
    type Error = &'static str;
}

impl Receive for ScriptedInputs {
    type Item<'b> = ModuleInput<'b, &'b [u8]>;

    async fn receive<'b>(&mut self, _buffer: &'b mut [u8]) -> Result<ModuleInput<'b, &'b [u8]>, &'static str> {
        let (instant, step) = match self.steps.get(self.index) {
            Some(scheduled_step) => *scheduled_step,
            None => return pending().await,
        };

        self.clock.wait_until(instant).await;

        let module_input = match step {
            Step::Register { meta_ams_endpoint_name, delivery_specification } => match RegisterRequest::new(b"application", b"authority", 0, ROLE_NUMBER, Some(meta_ams_endpoint_name), Some(delivery_specification)) {
                Ok(register_request) => ModuleInput::RegisterRequest(register_request),
                Err(_) => return Err("invalid register request"),
            },
            // Receive the subject from any role of unit 0 in this continuum.
            Step::AssertSubscription => match AssertSubscriptionRequest::new(SUBJECT_NUMBER, BEST_EFFORT, None, None, CONTINUUM_NUMBER, 0, 0) {
                Ok(assert_subscription_request) => ModuleInput::AssertSubscriptionRequest(assert_subscription_request),
                Err(_) => return Err("invalid assert subscription request"),
            },
            Step::Publish => match PublishRequest::new(SUBJECT_NUMBER, None, None, 5, Some(APPLICATION_DATA), None) {
                Ok(publish_request) => ModuleInput::PublishRequest(publish_request),
                Err(_) => return Err("invalid publish request"),
            },
        };

        self.index += 1;

        Ok(module_input)
    }
}

struct ModulePools {
    noted_modules: [Option<NotedModule<u8>>; 4],
    noted_subscriptions: [Option<NotedAssertion>; 4],
    noted_invitations: [Option<NotedAssertion>; 4],
    pending_queries: [Option<PendingQuery>; 2],
    contact_summary: [u8; 128],
    outbox_buffer: [u8; 1024],
    transmissions: [Option<Transmission<u8>>; 8],
    indications: [Option<MetaAmsIndication>; 8],
    transmission_buffer: [u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH],
    envelope_buffer: [u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH],
    reception_buffer: [u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH],
}

impl ModulePools {
    fn new() -> Self {
        Self {
            noted_modules: [const { None }; 4],
            noted_subscriptions: [None; 4],
            noted_invitations: [None; 4],
            pending_queries: [None; 2],
            contact_summary: [0u8; 128],
            outbox_buffer: [0u8; 1024],
            transmissions: [const { None }; 8],
            indications: [None; 8],
            transmission_buffer: [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH],
            envelope_buffer: [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH],
            reception_buffer: [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH],
        }
    }

    // The registrar assigns the module number at registration.
    fn module(&mut self, clock: TokioClock) -> ExampleModule<'_> {
        let module_state = ModuleState::new(0, 0, ROLE_NUMBER, &mut self.noted_modules, &mut self.noted_subscriptions, &mut self.noted_invitations, &mut self.pending_queries);
        let meta_ams_module_state = MetaAmsModuleState::new(&mut self.contact_summary);
        let outbox = Outbox::new(&mut self.outbox_buffer, &mut self.transmissions, &mut self.indications);

        Module::new(Configuration, clock, module_state, meta_ams_module_state, META_AMS_CONFIGURATION, outbox, &mut self.transmission_buffer, &mut self.envelope_buffer, &mut self.reception_buffer)
    }
}

async fn bind() -> Result<(UdpSocket, SocketAddr), &'static str> {
    let socket = match UdpSocket::bind(SocketAddr::from(([127, 0, 0, 1], 0))).await {
        Ok(socket) => socket,
        Err(_) => return Err("bind failed"),
    };

    match socket.local_addr() {
        Ok(local_address) => Ok((socket, local_address)),
        Err(_) => Err("no local address"),
    }
}

// Returns the peer of `second_address` at the first endpoint and the peer of `first_address` at the second.
async fn connect(first_address: u8, second_address: u8) -> Result<(Peer, Peer), &'static str> {
    let (first_socket, first_local_address) = match bind().await {
        Ok(bound) => bound,
        Err(error) => return Err(error),
    };

    let (second_socket, second_local_address) = match bind().await {
        Ok(bound) => bound,
        Err(error) => return Err(error),
    };

    let first_peer = Peer { address: second_address, udp_link: UdpLink::new(first_socket, second_local_address) };
    let second_peer = Peer { address: first_address, udp_link: UdpLink::new(second_socket, first_local_address) };

    Ok((first_peer, second_peer))
}

async fn run() -> Result<(), &'static str> {
    let clock = TokioClock { origin: Instant::now() };

    // Connect every pair of endpoints that exchange MAMS or AAMS PDUs.
    let (configuration_server_to_registrar, registrar_to_configuration_server) = match connect(CONFIGURATION_SERVER_ADDRESS, REGISTRAR_ADDRESS).await {
        Ok(peers) => peers,
        Err(error) => return Err(error),
    };

    let (configuration_server_to_publisher, publisher_to_configuration_server) = match connect(CONFIGURATION_SERVER_ADDRESS, PUBLISHER_META_AMS_ADDRESS).await {
        Ok(peers) => peers,
        Err(error) => return Err(error),
    };

    let (configuration_server_to_subscriber, subscriber_to_configuration_server) = match connect(CONFIGURATION_SERVER_ADDRESS, SUBSCRIBER_META_AMS_ADDRESS).await {
        Ok(peers) => peers,
        Err(error) => return Err(error),
    };

    let (registrar_to_publisher, publisher_to_registrar) = match connect(REGISTRAR_ADDRESS, PUBLISHER_META_AMS_ADDRESS).await {
        Ok(peers) => peers,
        Err(error) => return Err(error),
    };

    let (registrar_to_subscriber, subscriber_to_registrar) = match connect(REGISTRAR_ADDRESS, SUBSCRIBER_META_AMS_ADDRESS).await {
        Ok(peers) => peers,
        Err(error) => return Err(error),
    };

    let (publisher_to_subscriber, subscriber_to_publisher) = match connect(PUBLISHER_META_AMS_ADDRESS, SUBSCRIBER_META_AMS_ADDRESS).await {
        Ok(peers) => peers,
        Err(error) => return Err(error),
    };

    let (publisher_to_subscriber_delivery_point, subscriber_to_publisher_delivery_point) = match connect(PUBLISHER_ADDRESS, SUBSCRIBER_ADDRESS).await {
        Ok(peers) => peers,
        Err(error) => return Err(error),
    };

    let mut configuration_server_noted_registrars: [Option<NotedCellRegistrar<u8>>; 1] = [const { None }; 1];
    let mut configuration_server_outbox_buffer = [0u8; 1024];
    let mut configuration_server_transmissions: [Option<Transmission<u8>>; 8] = [const { None }; 8];
    let mut configuration_server_indications = [None; 8];
    let configuration_server_state = ConfigurationServerState::new(0, &mut configuration_server_noted_registrars, Duration::ZERO);
    let configuration_server_outbox = Outbox::new(&mut configuration_server_outbox_buffer, &mut configuration_server_transmissions, &mut configuration_server_indications);
    let configuration_server = ConfigurationServer::new(Configuration, clock, configuration_server_state, META_AMS_CONFIGURATION, configuration_server_outbox);
    let configuration_server_transport_service = UdpTransportService { peers: [configuration_server_to_registrar, configuration_server_to_publisher, configuration_server_to_subscriber] };
    let mut async_configuration_server = AsyncConfigurationServer::new(configuration_server, configuration_server_transport_service, MetaAmsUser { name: "configuration server" });

    let mut registered_modules: [Option<RegisteredModule<u8>>; 4] = [const { None }; 4];
    let mut registrar_noted_registrars: [Option<NotedRegistrar<u8>>; 1] = [const { None }; 1];
    let mut registrar_outbox_buffer = [0u8; 1024];
    let mut registrar_transmissions: [Option<Transmission<u8>>; 8] = [const { None }; 8];
    let mut registrar_indications = [None; 8];
    let registrar_state = RegistrarState::new(VENTURE_NUMBER, 0, &[REGISTRAR_ADDRESS], &mut registered_modules, &mut registrar_noted_registrars, Duration::ZERO);
    let registrar_outbox = Outbox::new(&mut registrar_outbox_buffer, &mut registrar_transmissions, &mut registrar_indications);
    let registrar = Registrar::new(Configuration, clock, registrar_state, META_AMS_CONFIGURATION, registrar_outbox);
    let registrar_transport_service = UdpTransportService { peers: [registrar_to_configuration_server, registrar_to_publisher, registrar_to_subscriber] };
    let mut async_registrar = AsyncRegistrar::new(registrar, registrar_transport_service, MetaAmsUser { name: "registrar" });

    let mut publisher_pools = ModulePools::new();
    let publisher_transport_service = UdpTransportService { peers: [publisher_to_subscriber_delivery_point] };
    let publisher_meta_ams_transport_service = UdpTransportService { peers: [publisher_to_configuration_server, publisher_to_registrar, publisher_to_subscriber] };
    let mut async_publisher = AsyncModule::new(publisher_pools.module(clock), publisher_transport_service, publisher_meta_ams_transport_service, ModuleUser { name: "publisher" });
    let mut publisher_inputs = ScriptedInputs { clock, steps: &PUBLISHER_STEPS, index: 0 };

    let mut subscriber_pools = ModulePools::new();
    let subscriber_transport_service = UdpTransportService { peers: [subscriber_to_publisher_delivery_point] };
    let subscriber_meta_ams_transport_service = UdpTransportService { peers: [subscriber_to_configuration_server, subscriber_to_registrar, subscriber_to_publisher] };
    let mut async_subscriber = AsyncModule::new(subscriber_pools.module(clock), subscriber_transport_service, subscriber_meta_ams_transport_service, ModuleUser { name: "subscriber" });
    let mut subscriber_inputs = ScriptedInputs { clock, steps: &SUBSCRIBER_STEPS, index: 0 };

    let mut configuration_server_buffer = [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH];
    let mut registrar_buffer = [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH];
    let mut publisher_input_buffer = [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH];
    let mut publisher_buffer = [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH];
    let mut publisher_meta_ams_buffer = [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH];
    let mut subscriber_input_buffer = [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH];
    let mut subscriber_buffer = [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH];
    let mut subscriber_meta_ams_buffer = [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH];

    // Each `run` returns only with an error; the subscriber's returns once the message is delivered.
    tokio::select! {
        async_configuration_server_error = async_configuration_server.run(&mut configuration_server_buffer) => {
            println!("message_udp_tokio: configuration server {async_configuration_server_error:?}");

            Err("configuration server failed")
        },
        async_registrar_error = async_registrar.run(&mut registrar_buffer) => {
            println!("message_udp_tokio: registrar {async_registrar_error:?}");

            Err("registrar failed")
        },
        async_module_error = async_publisher.run(&mut publisher_inputs, &mut publisher_input_buffer, &mut publisher_buffer, &mut publisher_meta_ams_buffer) => {
            println!("message_udp_tokio: publisher {async_module_error:?}");

            Err("publisher failed")
        },
        async_module_error = async_subscriber.run(&mut subscriber_inputs, &mut subscriber_input_buffer, &mut subscriber_buffer, &mut subscriber_meta_ams_buffer) => match async_module_error {
            AsyncModuleError::UserError(UserError::MessageDelivered) => Ok(()),
            async_module_error => {
                println!("message_udp_tokio: subscriber {async_module_error:?}");

                Err("subscriber failed")
            },
        },
        () = tokio::time::sleep(TIMEOUT) => Err("message not delivered before the timeout"),
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let passed = match run().await {
        Ok(()) => true,
        Err(error) => {
            println!("message_udp_tokio: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("message_udp_tokio: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
