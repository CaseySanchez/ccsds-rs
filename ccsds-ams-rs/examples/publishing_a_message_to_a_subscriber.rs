//! Starts a configuration server, a registrar, and two modules of one cell through the sync service providers, exchanging MAMS and AAMS PDUs through an in-memory network, and publishes one message to the subscribing module.

use core::cell::Cell;
use core::time::Duration;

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
use ccsds_ams_rs::service::configuration_server::configuration_server::ConfigurationServer;
use ccsds_ams_rs::service::configuration_server::configuration_server::ConfigurationServerOutput;
use ccsds_ams_rs::service::configuration_server::configuration_server::ConfigurationServerOutputs;
use ccsds_ams_rs::service::module::Clock;
use ccsds_ams_rs::service::module::module::Module;
use ccsds_ams_rs::service::module::module::ModuleOutput;
use ccsds_ams_rs::service::module::module::ModuleOutputs;
use ccsds_ams_rs::service::registrar::registrar::Registrar;
use ccsds_ams_rs::service::registrar::registrar::RegistrarOutput;
use ccsds_ams_rs::service::registrar::registrar::RegistrarOutputs;
use ccsds_ams_rs::service::transport_service::transport_indication::TransportIndication;
use ccsds_ams_rs::service::transport_service::transport_request::TransportRequest;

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
const DATAGRAM_LENGTH: usize = 256;

const BEST_EFFORT: ServiceMode = ServiceMode {
    sequence: Sequence::ArrivalOrder,
    diligence: Diligence::BestEffort,
};

// The P-field of the time code in each MAMS PDU: 1958 January 1 epoch, 4 octets of the basic time unit, 1 octet of the fractional time unit.
const META_AMS_CONFIGURATION: MetaAmsConfiguration<'static> = MetaAmsConfiguration {
    checksum_flag: true,
    time_code_preamble_field: &[0b0001_1101],
};

struct Configuration;

impl CommonManagementInformationBase for Configuration {
    type Address = u8;
    type Error = &'static str;

    fn local_continuum_number(&self) -> u16 {
        CONTINUUM_NUMBER
    }

    fn configuration_server_response_interval(&self) -> Duration {
        Duration::from_secs(5)
    }

    fn registrar_response_interval(&self) -> Duration {
        Duration::from_secs(5)
    }

    fn registrar_heartbeat_interval(&self) -> Duration {
        Duration::from_secs(10)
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
        Duration::from_secs(60)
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
        b"memory"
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

// Return the time of a monotonic clock here. Call `expire_timers` of each provider periodically to evaluate the timers against it.
struct SharedClock<'c> {
    now: &'c Cell<Duration>,
}

impl Clock for SharedClock<'_> {
    fn now(&self) -> Duration {
        self.now.get()
    }
}

type ExampleModule<'s, 'c> = Module<'s, Configuration, SharedClock<'c>, u8>;
type ExampleRegistrar<'s, 'c> = Registrar<'s, Configuration, SharedClock<'c>, u8>;
type ExampleConfigurationServer<'s, 'c> = ConfigurationServer<'s, Configuration, SharedClock<'c>, u8>;

#[derive(Clone, Copy)]
struct Datagram {
    source: u8,
    destination: u8,
    octets: [u8; DATAGRAM_LENGTH],
    length: usize,
}

#[derive(Default)]
struct Network {
    datagrams: [Option<Datagram>; 16],
}

impl Network {
    // Returns `false` when the network rejects the transport request.
    fn send(&mut self, source: u8, transport_request: &TransportRequest<'_, u8>) -> bool {
        let length = transport_request.transport_service_data_unit.len();
        let mut octets = [0u8; DATAGRAM_LENGTH];

        match octets.get_mut(..length) {
            Some(datagram_octets) => datagram_octets.copy_from_slice(transport_request.transport_service_data_unit),
            None => return false,
        }

        match self.datagrams.iter_mut().find(|datagram| datagram.is_none()) {
            Some(datagram) => {
                *datagram = Some(Datagram { source, destination: transport_request.destination_transport_service_address, octets, length });

                true
            },
            None => false,
        }
    }

    fn receive(&mut self) -> Option<Datagram> {
        let datagram = self.datagrams[0].take();

        self.datagrams.rotate_left(1);

        datagram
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
    transmission_buffer: [u8; DATAGRAM_LENGTH],
    envelope_buffer: [u8; DATAGRAM_LENGTH],
    reception_buffer: [u8; DATAGRAM_LENGTH],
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
            transmission_buffer: [0u8; DATAGRAM_LENGTH],
            envelope_buffer: [0u8; DATAGRAM_LENGTH],
            reception_buffer: [0u8; DATAGRAM_LENGTH],
        }
    }

    // The registrar assigns the module number at registration.
    fn module<'s, 'c>(&'s mut self, now: &'c Cell<Duration>) -> ExampleModule<'s, 'c> {
        let module_state = ModuleState::new(0, 0, ROLE_NUMBER, &mut self.noted_modules, &mut self.noted_subscriptions, &mut self.noted_invitations, &mut self.pending_queries);
        let meta_ams_module_state = MetaAmsModuleState::new(&mut self.contact_summary);
        let outbox = Outbox::new(&mut self.outbox_buffer, &mut self.transmissions, &mut self.indications);

        Module::new(Configuration, SharedClock { now }, module_state, meta_ams_module_state, META_AMS_CONFIGURATION, outbox, &mut self.transmission_buffer, &mut self.envelope_buffer, &mut self.reception_buffer)
    }
}
struct Participants<'s, 'c> {
    configuration_server: ExampleConfigurationServer<'s, 'c>,
    registrar: ExampleRegistrar<'s, 'c>,
    publisher: ExampleModule<'s, 'c>,
    subscriber: ExampleModule<'s, 'c>,
    received: Option<(u8, i16)>,
}

// Poll the outputs of each input until none remain.
fn poll_configuration_server(mut configuration_server_outputs: ConfigurationServerOutputs<'_, '_, u8, &'static str>, network: &mut Network) -> Result<(), &'static str> {
    loop {
        let transmitted = match configuration_server_outputs.poll() {
            Ok(Some(ConfigurationServerOutput::TransportRequest(transport_request))) => network.send(CONFIGURATION_SERVER_ADDRESS, &transport_request),
            Ok(Some(ConfigurationServerOutput::MetaAmsIndication(_))) => true,
            Ok(None) => return Ok(()),
            Err(_) => return Err("configuration server failed"),
        };

        // When the transport service rejects a request, deliver the indication that `transmission_failed` returns.
        if !transmitted {
            println!("publishing_a_message_to_a_subscriber: configuration server {:?}", configuration_server_outputs.transmission_failed());

            return Err("configuration server transmission failed");
        }
    }
}

fn poll_registrar(mut registrar_outputs: RegistrarOutputs<'_, '_, u8, &'static str>, network: &mut Network) -> Result<(), &'static str> {
    loop {
        let transmitted = match registrar_outputs.poll() {
            Ok(Some(RegistrarOutput::TransportRequest(transport_request))) => network.send(REGISTRAR_ADDRESS, &transport_request),
            Ok(Some(RegistrarOutput::MetaAmsIndication(_))) => true,
            Ok(None) => return Ok(()),
            Err(_) => return Err("registrar failed"),
        };

        if !transmitted {
            println!("publishing_a_message_to_a_subscriber: registrar {:?}", registrar_outputs.transmission_failed());

            return Err("registrar transmission failed");
        }
    }
}

fn poll_module<ApplicationData: AsRef<[u8]>>(name: &str, mut module_outputs: ModuleOutputs<'_, '_, Configuration, SharedClock<'_>, u8, ApplicationData>, meta_ams_address: u8, address: u8, network: &mut Network) -> Result<(), &'static str> {
    loop {
        let transmitted = match module_outputs.poll() {
            Ok(Some(ModuleOutput::MetaAmsTransportRequest(transport_request))) => network.send(meta_ams_address, &transport_request),
            Ok(Some(ModuleOutput::TransportRequest(transport_request))) => network.send(address, &transport_request),
            Ok(Some(ModuleOutput::Indication(Indication::FaultIndication(_)))) => return Err("fault indication"),
            Ok(Some(ModuleOutput::Indication(indication))) => {
                println!("publishing_a_message_to_a_subscriber: {name} {indication:?}");

                true
            },
            Ok(None) => return Ok(()),
            Err(_) => return Err("module failed"),
        };

        if !transmitted {
            println!("publishing_a_message_to_a_subscriber: {name} {:?}", module_outputs.transmission_failed());

            return Err("module transmission failed");
        }
    }
}

// Passes each datagram to the provider at its destination until the network is empty.
fn deliver(participants: &mut Participants<'_, '_>, network: &mut Network) -> Result<(), &'static str> {
    while let Some(datagram) = network.receive() {
        let transport_indication = TransportIndication::new(&datagram.octets[..datagram.length], datagram.source, 0);

        let result = match datagram.destination {
            CONFIGURATION_SERVER_ADDRESS => poll_configuration_server(participants.configuration_server.transport_indication(transport_indication), network),
            REGISTRAR_ADDRESS => poll_registrar(participants.registrar.transport_indication(transport_indication), network),
            PUBLISHER_META_AMS_ADDRESS => poll_module("publisher", participants.publisher.meta_ams_transport_indication(transport_indication), PUBLISHER_META_AMS_ADDRESS, PUBLISHER_ADDRESS, network),
            SUBSCRIBER_META_AMS_ADDRESS => poll_module("subscriber", participants.subscriber.meta_ams_transport_indication(transport_indication), SUBSCRIBER_META_AMS_ADDRESS, SUBSCRIBER_ADDRESS, network),
            // An AAMS PDU causes at most one indication.
            SUBSCRIBER_ADDRESS => match participants.subscriber.transport_indication(transport_indication) {
                Ok(Some(Indication::MessageIndication(message_indication))) => {
                    println!("publishing_a_message_to_a_subscriber: subscriber {message_indication:?}");

                    if message_indication.application_data != Some(APPLICATION_DATA) {
                        return Err("unexpected application data");
                    }

                    participants.received = Some((message_indication.module_number_of_source, message_indication.subject_number));

                    Ok(())
                },
                Ok(_) => Ok(()),
                Err(_) => return Err("message reception failed"),
            },
            _ => Err("unknown destination"),
        };

        if let Err(error) = result {
            return Err(error);
        }
    }

    Ok(())
}

fn register_request<'a>(meta_ams_endpoint_name: &'a [u8], delivery_specification: &'a [DeliveryPointSpecification<'a>]) -> Result<RegisterRequest<'a>, &'static str> {
    match RegisterRequest::new(b"application", b"authority", 0, ROLE_NUMBER, Some(meta_ams_endpoint_name), Some(delivery_specification)) {
        Ok(register_request) => Ok(register_request),
        Err(_) => Err("invalid register request"),
    }
}

fn run() -> Result<(), &'static str> {
    let now = Cell::new(Duration::ZERO);
    let mut network = Network::default();

    let mut configuration_server_noted_registrars: [Option<NotedCellRegistrar<u8>>; 1] = [const { None }; 1];
    let mut configuration_server_outbox_buffer = [0u8; 1024];
    let mut configuration_server_transmissions: [Option<Transmission<u8>>; 8] = [const { None }; 8];
    let mut configuration_server_indications = [None; 8];
    let configuration_server_state = ConfigurationServerState::new(0, &mut configuration_server_noted_registrars, Duration::ZERO);
    let configuration_server_outbox = Outbox::new(&mut configuration_server_outbox_buffer, &mut configuration_server_transmissions, &mut configuration_server_indications);

    let mut registered_modules: [Option<RegisteredModule<u8>>; 4] = [const { None }; 4];
    let mut registrar_noted_registrars: [Option<NotedRegistrar<u8>>; 1] = [const { None }; 1];
    let mut registrar_outbox_buffer = [0u8; 1024];
    let mut registrar_transmissions: [Option<Transmission<u8>>; 8] = [const { None }; 8];
    let mut registrar_indications = [None; 8];
    let registrar_state = RegistrarState::new(VENTURE_NUMBER, 0, &[REGISTRAR_ADDRESS], &mut registered_modules, &mut registrar_noted_registrars, Duration::ZERO);
    let registrar_outbox = Outbox::new(&mut registrar_outbox_buffer, &mut registrar_transmissions, &mut registrar_indications);

    let mut publisher_pools = ModulePools::new();
    let mut subscriber_pools = ModulePools::new();

    let mut participants = Participants {
        configuration_server: ConfigurationServer::new(Configuration, SharedClock { now: &now }, configuration_server_state, META_AMS_CONFIGURATION, configuration_server_outbox),
        registrar: Registrar::new(Configuration, SharedClock { now: &now }, registrar_state, META_AMS_CONFIGURATION, registrar_outbox),
        publisher: publisher_pools.module(&now),
        subscriber: subscriber_pools.module(&now),
        received: None,
    };

    // The configuration server and the registrar find each other.
    if let Err(error) = poll_configuration_server(participants.configuration_server.expire_timers(), &mut network) {
        return Err(error);
    }

    if let Err(error) = poll_registrar(participants.registrar.expire_timers(), &mut network) {
        return Err(error);
    }

    if let Err(error) = deliver(&mut participants, &mut network) {
        return Err(error);
    }

    // A new registrar accepts registrations once the module loss imputation interval has elapsed, so that modules of a previous registrar can reconnect.
    now.set(Duration::from_secs(61));

    // Register.request of each module.
    let publisher_delivery_specification = [DeliveryPointSpecification {
        transport_service_name: b"memory",
        transport_service_endpoint_specification: &[PUBLISHER_ADDRESS],
    }];

    let register_request_of_publisher = match register_request(&[PUBLISHER_META_AMS_ADDRESS], &publisher_delivery_specification) {
        Ok(register_request) => register_request,
        Err(error) => return Err(error),
    };

    if let Err(error) = poll_module("publisher", participants.publisher.register_request(register_request_of_publisher), PUBLISHER_META_AMS_ADDRESS, PUBLISHER_ADDRESS, &mut network) {
        return Err(error);
    }

    if let Err(error) = deliver(&mut participants, &mut network) {
        return Err(error);
    }

    let subscriber_delivery_specification = [DeliveryPointSpecification {
        transport_service_name: b"memory",
        transport_service_endpoint_specification: &[SUBSCRIBER_ADDRESS],
    }];

    let register_request_of_subscriber = match register_request(&[SUBSCRIBER_META_AMS_ADDRESS], &subscriber_delivery_specification) {
        Ok(register_request) => register_request,
        Err(error) => return Err(error),
    };

    if let Err(error) = poll_module("subscriber", participants.subscriber.register_request(register_request_of_subscriber), SUBSCRIBER_META_AMS_ADDRESS, SUBSCRIBER_ADDRESS, &mut network) {
        return Err(error);
    }

    if let Err(error) = deliver(&mut participants, &mut network) {
        return Err(error);
    }

    // Assert_subscription.request: receive the subject from any role of unit 0 in this continuum.
    let assert_subscription_request = match AssertSubscriptionRequest::new(SUBJECT_NUMBER, BEST_EFFORT, None, None, CONTINUUM_NUMBER, 0, 0) {
        Ok(assert_subscription_request) => assert_subscription_request,
        Err(_) => return Err("invalid assert subscription request"),
    };

    if let Err(error) = poll_module("subscriber", participants.subscriber.assert_subscription_request(assert_subscription_request), SUBSCRIBER_META_AMS_ADDRESS, SUBSCRIBER_ADDRESS, &mut network) {
        return Err(error);
    }

    if let Err(error) = deliver(&mut participants, &mut network) {
        return Err(error);
    }

    // Publish.request
    let publish_request = match PublishRequest::new(SUBJECT_NUMBER, None, None, 5, Some(APPLICATION_DATA), None) {
        Ok(publish_request) => publish_request,
        Err(_) => return Err("invalid publish request"),
    };

    if let Err(error) = poll_module("publisher", participants.publisher.publish_request(publish_request), PUBLISHER_META_AMS_ADDRESS, PUBLISHER_ADDRESS, &mut network) {
        return Err(error);
    }

    if let Err(error) = deliver(&mut participants, &mut network) {
        return Err(error);
    }

    // Message.indication
    if participants.received != Some((participants.publisher.module_state.module_number, SUBJECT_NUMBER)) {
        return Err("message not delivered to the subscriber");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("publishing_a_message_to_a_subscriber: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("publishing_a_message_to_a_subscriber: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
