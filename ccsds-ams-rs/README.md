# ccsds-ams-rs

Implements the [CCSDS 735.1-B-1 Asynchronous Message Service](https://ccsds.org/publications/bluebooks/entry/3149/) standard.

## Dependencies

Each crate below implements a document that CCSDS 735.1-B-1 references normatively (1.4 References).

| Crate | Reference |
| --- | --- |
| [ccsds-time-code-rs](../ccsds-time-code-rs/) | [3] CCSDS 301.0-B-4 Time Code Formats |

The `async` feature also depends on [ccsds-io-rs](../ccsds-io-rs/), which no document references.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the Meta-AMS configuration procedures (4.2), the Application AMS communication procedures (4.3), and the Remote AMS gateway procedures (4.4). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the AAMS, MAMS, and RAMS protocol data units (5). |
| [service](./src/service/) | Implements the AMS service primitives (3.1), the module, registrar, configuration server, and RAMS gateway service providers (4.2, 4.3, 4.4), and the transport service primitives (3.2). |

## Conventions

- Each input returns the outputs it causes, such as `ModuleOutputs` and `RemoteAmsGatewayOutputs`. Poll them until they return `None`; dropping them earlier discards the outputs not returned.
- Report a transport request that the transport service rejects through `transmission_failed` of the outputs, and deliver the Fault.indication that it returns.
- Call `expire_timers` of each module, registrar, and configuration server periodically. Timers are evaluated against the caller-supplied `Clock` only when it is called.

## Features

| Name | Description |
| --- | --- |
| `async` | Adds `AsyncModule`, `AsyncRegistrar`, `AsyncConfigurationServer`, and `AsyncRemoteAmsGateway`, which call the service providers and await their transport services, users, and clocks through the `ccsds-io-rs` traits. |

With `async`:

- Each transport service implements `Deliver<TransportRequest<'a, Address>>` and `Receive` with `Item<'b> = TransportIndication<'b, Address>`. `AsyncModule` holds one for application AMS messages (`lower`) and one for meta-AMS messages (`meta_ams_lower`).
- The user of a module implements `Deliver<Indication<'a>>`; the user of a registrar or configuration server implements `Deliver<MetaAmsIndication>`. The local module of a RAMS gateway implements `Deliver<AssertSubscriptionRequest>`, `Deliver<CancelSubscriptionRequest>`, and `Deliver<SendRequest<&'a [u8]>>`.
- A transport request that the transport service rejects is reported through `transmission_failed`, and the returned indication is delivered to the user; the transport service error is not returned. A RAMS gateway has no `transmission_failed`, so its wrapper returns the error.
- The `Clock` of a module, registrar, or configuration server also implements `Alarm<Instant = Duration>`. `run` waits for the first of an input (module and RAMS gateway), a transport indication from each transport service, and `next_expiration` (module, registrar, configuration server), applies it, delivers every output, and repeats until an error. The inputs implement `Receive` with `Item<'b> = ModuleInput<'b, &'b [u8]>` or `RemoteAmsGatewayInput<Neighbor, &'b [u8]>`.
- `run` drops the receptions that did not complete, so the inputs and transport services must not lose a data unit when a `receive` future is dropped before it completes.
- Spawning `run` as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`).

## Examples

The service providers are sans-I/O. Each method takes a primitive, or a transport service data unit received from the transport service, and returns the transport requests to send and the indications to deliver. The caller implements the management information base and the clock, and supplies every pool and buffer.

### Publishing a Message to a Subscriber

A cell needs a configuration server and a registrar before modules can register. In this example all four share one process and exchange MAMS and AAMS PDUs through an in-memory network. A real deployment gives each its own transport service endpoint.

```rust
use ccsds_ams_rs::function::MetaAmsConfiguration;
use ccsds_ams_rs::function::Outbox;
use ccsds_ams_rs::function::configuration_server_state::configuration_server_state::ConfigurationServerState;
use ccsds_ams_rs::function::management_information_base::CommonManagementInformationBase;
use ccsds_ams_rs::function::management_information_base::ConfigurationServerManagementInformationBase;
use ccsds_ams_rs::function::management_information_base::ModuleManagementInformationBase;
use ccsds_ams_rs::function::management_information_base::RegistrarManagementInformationBase;
use ccsds_ams_rs::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
use ccsds_ams_rs::function::module_state::module_state::ModuleState;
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
use ccsds_ams_rs::service::transport_service::TransportIndication;
use ccsds_ams_rs::service::transport_service::TransportRequest;
use core::cell::Cell;
use core::convert::Infallible;
use core::time::Duration;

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

const BEST_EFFORT: ServiceMode = ServiceMode {
    sequence: Sequence::ArrivalOrder,
    diligence: Diligence::BestEffort,
};

struct Configuration;

impl CommonManagementInformationBase for Configuration {
    type Address = u8;
    type Error = Infallible;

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
    fn digital_signature(&self, _buffer: &mut [u8]) -> Result<usize, Infallible> {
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
    fn encode_application_data(&self, _subject_number: i16, application_data: &[u8], buffer: &mut [u8]) -> Result<usize, Infallible> {
        buffer[..application_data.len()].copy_from_slice(application_data);

        Ok(application_data.len())
    }

    fn decode_application_data(&self, subject_number: i16, application_data: &[u8], buffer: &mut [u8]) -> Result<usize, Infallible> {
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

    fn endpoint_name(&self, _transport_service_name: &[u8], transport_service_endpoint_specification: &[u8], buffer: &mut [u8]) -> Result<usize, Infallible> {
        buffer[..transport_service_endpoint_specification.len()].copy_from_slice(transport_service_endpoint_specification);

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

#[derive(Clone, Copy)]
struct Datagram {
    source: u8,
    destination: u8,
    octets: [u8; 256],
    length: usize,
}

#[derive(Default)]
struct Network {
    datagrams: [Option<Datagram>; 16],
}

impl Network {
    fn send(&mut self, source: u8, transport_request: &TransportRequest<'_, u8>) {
        let length = transport_request.transport_service_data_unit.len();
        let mut octets = [0u8; 256];

        octets[..length].copy_from_slice(transport_request.transport_service_data_unit);

        // When the transport service rejects a request, call `transmission_failed` of the outputs and deliver the Fault.indication that it returns.
        match self.datagrams.iter_mut().find(|datagram| datagram.is_none()) {
            Some(datagram) => *datagram = Some(Datagram { source, destination: transport_request.destination_transport_service_address, octets, length }),
            None => panic!("network full"),
        }
    }

    fn receive(&mut self) -> Option<Datagram> {
        let datagram = self.datagrams[0].take();

        self.datagrams.rotate_left(1);

        datagram
    }
}

// Poll the outputs of each input until none remain.
fn poll_configuration_server(mut configuration_server_outputs: ConfigurationServerOutputs<'_, '_, u8, Infallible>, network: &mut Network) {
    loop {
        match configuration_server_outputs.poll() {
            Ok(Some(ConfigurationServerOutput::TransportRequest(transport_request))) => network.send(CONFIGURATION_SERVER_ADDRESS, &transport_request),
            Ok(Some(ConfigurationServerOutput::MetaAmsIndication(_))) => (),
            Ok(None) => return,
            Err(configuration_server_error) => panic!("configuration server failed: {:?}", configuration_server_error),
        }
    }
}

fn poll_registrar(mut registrar_outputs: RegistrarOutputs<'_, '_, u8, Infallible>, network: &mut Network) {
    loop {
        match registrar_outputs.poll() {
            Ok(Some(RegistrarOutput::TransportRequest(transport_request))) => network.send(REGISTRAR_ADDRESS, &transport_request),
            Ok(Some(RegistrarOutput::MetaAmsIndication(_))) => (),
            Ok(None) => return,
            Err(registrar_error) => panic!("registrar failed: {:?}", registrar_error),
        }
    }
}

fn poll_module<ApplicationData: AsRef<[u8]>>(mut module_outputs: ModuleOutputs<'_, '_, Configuration, SharedClock<'_>, u8, ApplicationData>, meta_ams_address: u8, address: u8, network: &mut Network) {
    loop {
        match module_outputs.poll() {
            Ok(Some(ModuleOutput::MetaAmsTransportRequest(transport_request))) => network.send(meta_ams_address, &transport_request),
            Ok(Some(ModuleOutput::TransportRequest(transport_request))) => network.send(address, &transport_request),
            Ok(Some(ModuleOutput::Indication(Indication::FaultIndication(fault_indication)))) => panic!("fault: {:?}", fault_indication),
            Ok(Some(ModuleOutput::Indication(_))) => (),
            Ok(None) => return,
            Err(module_error) => panic!("module failed: {:?}", module_error),
        }
    }
}

// Declares a module, and its storage, in the enclosing scope.
macro_rules! module {
    ($module:ident, $now:expr, $meta_ams_configuration:expr) => {
        let mut noted_modules = [const { None }; 4];
        let mut noted_subscriptions = [None; 4];
        let mut noted_invitations = [None; 4];
        let mut pending_queries = [None; 2];
        let mut contact_summary = [0u8; 128];
        let mut outbox_buffer = [0u8; 1024];
        let mut transmissions = [const { None }; 8];
        let mut indications = [None; 8];
        let mut transmission_buffer = [0u8; 128];
        let mut envelope_buffer = [0u8; 128];
        let mut reception_buffer = [0u8; 128];
        let mut $module = Module::new(
            Configuration,
            SharedClock { now: $now },
            ModuleState::new(0, 0, ROLE_NUMBER, &mut noted_modules, &mut noted_subscriptions, &mut noted_invitations, &mut pending_queries),
            MetaAmsModuleState::new(&mut contact_summary),
            $meta_ams_configuration,
            Outbox::new(&mut outbox_buffer, &mut transmissions, &mut indications),
            &mut transmission_buffer,
            &mut envelope_buffer,
            &mut reception_buffer,
        );
    };
}

let now = Cell::new(Duration::ZERO);
let mut network = Network::default();

// The P-field of the time code in each MAMS PDU: 1958 January 1 epoch, 4 octets of the basic time unit, 1 octet of the fractional time unit.
let meta_ams_configuration = MetaAmsConfiguration {
    checksum_flag: true,
    time_code_preamble_field: &[0b0001_1101],
};

let mut configuration_server_noted_registrars = [const { None }; 1];
let mut configuration_server_outbox_buffer = [0u8; 1024];
let mut configuration_server_transmissions = [const { None }; 8];
let mut configuration_server_indications = [None; 8];
let mut configuration_server = ConfigurationServer::new(
    Configuration,
    SharedClock { now: &now },
    ConfigurationServerState::new(0, &mut configuration_server_noted_registrars, Duration::ZERO),
    meta_ams_configuration,
    Outbox::new(&mut configuration_server_outbox_buffer, &mut configuration_server_transmissions, &mut configuration_server_indications),
);

let mut registered_modules = [const { None }; 4];
let mut registrar_noted_registrars = [const { None }; 1];
let mut registrar_outbox_buffer = [0u8; 1024];
let mut registrar_transmissions = [const { None }; 8];
let mut registrar_indications = [None; 8];
let mut registrar = Registrar::new(
    Configuration,
    SharedClock { now: &now },
    RegistrarState::new(VENTURE_NUMBER, 0, &[REGISTRAR_ADDRESS], &mut registered_modules, &mut registrar_noted_registrars, Duration::ZERO),
    meta_ams_configuration,
    Outbox::new(&mut registrar_outbox_buffer, &mut registrar_transmissions, &mut registrar_indications),
);

module!(publisher, &now, meta_ams_configuration);
module!(subscriber, &now, meta_ams_configuration);

let mut received = None;

// Passes each datagram to the provider at its destination until the network is empty.
macro_rules! deliver {
    () => {
        while let Some(datagram) = network.receive() {
            let transport_indication = TransportIndication::new(&datagram.octets[..datagram.length], datagram.source, 0);

            match datagram.destination {
                CONFIGURATION_SERVER_ADDRESS => poll_configuration_server(configuration_server.transport_indication(transport_indication), &mut network),
                REGISTRAR_ADDRESS => poll_registrar(registrar.transport_indication(transport_indication), &mut network),
                PUBLISHER_META_AMS_ADDRESS => poll_module(publisher.meta_ams_transport_indication(transport_indication), PUBLISHER_META_AMS_ADDRESS, PUBLISHER_ADDRESS, &mut network),
                SUBSCRIBER_META_AMS_ADDRESS => poll_module(subscriber.meta_ams_transport_indication(transport_indication), SUBSCRIBER_META_AMS_ADDRESS, SUBSCRIBER_ADDRESS, &mut network),
                // An AAMS PDU causes at most one indication.
                SUBSCRIBER_ADDRESS => match subscriber.transport_indication(transport_indication) {
                    Ok(Some(Indication::MessageIndication(message_indication))) => {
                        received = Some((message_indication.module_number_of_source, message_indication.subject_number, message_indication.application_data == Some(b"hello".as_slice())));
                    },
                    Ok(_) => (),
                    Err(module_error) => panic!("message reception failed: {:?}", module_error),
                },
                _ => panic!("unknown destination"),
            }
        }
    };
}

// The configuration server and the registrar find each other.
poll_configuration_server(configuration_server.expire_timers(), &mut network);
poll_registrar(registrar.expire_timers(), &mut network);
deliver!();

// A new registrar accepts registrations once modules of a previous registrar have had time to reconnect.
now.set(Duration::from_secs(61));

// Register.request of each module.
let publisher_delivery_specification = [DeliveryPointSpecification {
    transport_service_name: b"memory",
    transport_service_endpoint_specification: &[PUBLISHER_ADDRESS],
}];

let register_request = match RegisterRequest::new(b"application", b"authority", 0, ROLE_NUMBER, Some(&[PUBLISHER_META_AMS_ADDRESS]), Some(&publisher_delivery_specification)) {
    Ok(register_request) => register_request,
    Err(asynchronous_message_service_error) => panic!("invalid register request: {:?}", asynchronous_message_service_error),
};

poll_module(publisher.register_request(register_request), PUBLISHER_META_AMS_ADDRESS, PUBLISHER_ADDRESS, &mut network);
deliver!();

let subscriber_delivery_specification = [DeliveryPointSpecification {
    transport_service_name: b"memory",
    transport_service_endpoint_specification: &[SUBSCRIBER_ADDRESS],
}];

let register_request = match RegisterRequest::new(b"application", b"authority", 0, ROLE_NUMBER, Some(&[SUBSCRIBER_META_AMS_ADDRESS]), Some(&subscriber_delivery_specification)) {
    Ok(register_request) => register_request,
    Err(asynchronous_message_service_error) => panic!("invalid register request: {:?}", asynchronous_message_service_error),
};

poll_module(subscriber.register_request(register_request), SUBSCRIBER_META_AMS_ADDRESS, SUBSCRIBER_ADDRESS, &mut network);
deliver!();

// Assert_subscription.request: receive the subject from any role of unit 0 in this continuum.
let assert_subscription_request = match AssertSubscriptionRequest::new(SUBJECT_NUMBER, BEST_EFFORT, None, None, CONTINUUM_NUMBER, 0, 0) {
    Ok(assert_subscription_request) => assert_subscription_request,
    Err(asynchronous_message_service_error) => panic!("invalid assert subscription request: {:?}", asynchronous_message_service_error),
};

poll_module(subscriber.assert_subscription_request(assert_subscription_request), SUBSCRIBER_META_AMS_ADDRESS, SUBSCRIBER_ADDRESS, &mut network);
deliver!();

// Publish.request
let publish_request = match PublishRequest::new(SUBJECT_NUMBER, None, None, 5, Some(b"hello"), None) {
    Ok(publish_request) => publish_request,
    Err(asynchronous_message_service_error) => panic!("invalid publish request: {:?}", asynchronous_message_service_error),
};

poll_module(publisher.publish_request(publish_request), PUBLISHER_META_AMS_ADDRESS, PUBLISHER_ADDRESS, &mut network);
deliver!();

// Message.indication
assert_eq!(received, Some((publisher.module_state.module_number, SUBJECT_NUMBER, true)));
```
