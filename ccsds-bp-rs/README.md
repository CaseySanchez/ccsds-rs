# ccsds-bp-rs

Implements the [CCSDS 734.2-B-1 Bundle Protocol Specification](https://ccsds.org/publications/bluebooks/entry/3164/) standard.

## Dependencies

Each crate below implements a document that CCSDS 734.2-B-1 references normatively (1.5 References).

| Crate | Reference |
| --- | --- |
| [ccsds-ltp-rs](../ccsds-ltp-rs/) | [6] CCSDS 734.1-B-1 Licklider Transmission Protocol (LTP) for CCSDS |
| [ccsds-epp-rs](../ccsds-epp-rs/) | [8] CCSDS 133.1-B-2 Encapsulation Service |

Reference [8] cites CCSDS 133.1-B-2; `ccsds-epp-rs` implements CCSDS 133.1-B-3.

The `async` feature also depends on [ccsds-io-rs](../ccsds-io-rs/), which no document references.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the bundle protocol agent procedures (RFC 5050 5, 6), Compressed Bundle Header Encoding (RFC 6260 3), and the DTPC procedures (annex E). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the bundle format (RFC 5050 4), administrative records (RFC 5050 6.1), the "ipn" scheme (RFC 6260 2.1), the ECOS, ACS, and CTEB formats (annexes C, D), and the DTPC PDU (annex E). |
| [service](./src/service/) | Implements the BP service primitives (CCSDS 734.2-B-1 4), the bundle protocol agent service provider (RFC 5050 5), the LTP and Encapsulation Service convergence layer adapters (annex B), and the DTPC service and entity (annex E). |

## Conventions

- Poll `BundleProtocolAgent::poll` until it returns `None` after each input. The forwarding or delivery of a bundle concludes at the call that follows the `poll` that returned it.
- Each `DelayTolerantPayloadConditioningEntity` method that causes outputs returns `DelayTolerantPayloadConditioningEntityOutputs`. Poll them until they return `None`; dropping them earlier discards the outputs not returned.
- Call `expire_timers` of each periodically. Deadlines are evaluated against the caller-supplied `Clock` only when it is called.
- Each convergence layer adapter converts between the primitives of the bundle protocol agent and those of the underlying service; the caller passes them on.

## Features

| Name | Description |
| --- | --- |
| `async` | Adds `AsyncBundleProtocolAgent` and `AsyncDelayTolerantPayloadConditioningEntity`, which call the service providers and await their lower layers, users, and clocks through the `ccsds-io-rs` traits. |

With `async`:

- The convergence layer of a bundle protocol agent implements `Deliver<ConvergenceLayerRequest<'a, Neighbor>>` and `Receive` with `Item<'b> = &'b [u8]`. Its user implements `Deliver<BundleDeliveryIndication<'a, &'a [u8]>>` and `Deliver<LocalBundleIdentifierIndication>`; `send_request` also returns the `LocalBundleIdentifierIndication`, and `input` delivers it.
- The BP service of a DTPC entity implements `Deliver<SendRequest<'a, &'a [u8]>>` and `Receive` with `Item<'b> = BundleDeliveryIndication<'b, &'b [u8]>`. Its user application implements `Deliver<UserApplicationIndication<ItemIndication<'a, &'a [u8]>>>` and `Deliver<FaultIndication>`; a fault returned by `register_request` is delivered to it.
- The convergence layer adapters have no wrapper; the caller passes their primitives on.
- The `Clock` of each also implements `Alarm<Instant = DelayTolerantNetworkingTime>`. `run` waits for the first of an input, a data unit from the lower layer, and `next_expiration`, applies it, delivers every output, and repeats until an error. The inputs implement `Receive` with `Item<'b> = BundleProtocolAgentInput<'b, &'b [u8]>` or `DelayTolerantPayloadConditioningEntityInput<'b, &'b [u8]>`.
- `next_expiration` omits bundles whose forwarding is contraindicated: `expire_timers` retries them at every call, so the caller retries them by calling `expire_timers` when a route may exist.
- A rejected convergence layer request is returned as `LowerError`; the bundle protocol agent concludes the forwarding at its next call.
- `run` drops the receptions that did not complete, so the inputs and lower layers must not lose a data unit when a `receive` future is dropped before it completes.
- Spawning `run` as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`).

## Examples

The `BundleProtocolAgent` is sans-I/O. Each method takes a primitive, or a bundle received from a convergence layer, and `poll` returns the bundles to send and the indications to deliver. The caller implements the management information base, the clock, and routing, and supplies every pool and buffer.

### Sending a Bundle between Two Nodes

```rust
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

// Return the current DTN time here. Call `BundleProtocolAgent::expire_timers` periodically to evaluate the deadlines against it.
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

let now = match DelayTolerantNetworkingTime::new(10, 0) {
    Ok(now) => now,
    Err(delay_tolerant_networking_time_error) => panic!("invalid DTN time: {:?}", delay_tolerant_networking_time_error),
};

bundle_protocol_agent!(sending_bundle_protocol_agent, 1, 2, now);
bundle_protocol_agent!(receiving_bundle_protocol_agent, 2, 1, now);

// Register.request and ChangeRegistrationState.request: node 2 receives the bundles for ipn:2.1.
let registered_endpoint_identifier = match InterplanetaryNetworkEndpointIdentifier::new(2, 1) {
    Ok(registered_endpoint_identifier) => registered_endpoint_identifier,
    Err(interplanetary_network_endpoint_identifier_error) => panic!("invalid endpoint ID: {:?}", interplanetary_network_endpoint_identifier_error),
};

if let Err(bundle_protocol_agent_error) = receiving_bundle_protocol_agent.register_request(RegisterRequest::new(DeliveryFailureAction::Defer, registered_endpoint_identifier)) {
    panic!("register request failed: {:?}", bundle_protocol_agent_error);
}

if let Err(bundle_protocol_agent_error) = receiving_bundle_protocol_agent.change_registration_state_request(ChangeRegistrationStateRequest::new(registered_endpoint_identifier, RegistrationState::Active)) {
    panic!("change registration state request failed: {:?}", bundle_protocol_agent_error);
}

assert!(matches!(receiving_bundle_protocol_agent.poll(), Ok(None)));

// Send.request
let source = match EndpointIdentifier::decode(b"ipn:1.1") {
    Ok(source) => source,
    Err(endpoint_identifier_error) => panic!("invalid endpoint ID: {:?}", endpoint_identifier_error),
};

let destination = match EndpointIdentifier::decode(b"ipn:2.1") {
    Ok(destination) => destination,
    Err(endpoint_identifier_error) => panic!("invalid endpoint ID: {:?}", endpoint_identifier_error),
};

let report_to = match EndpointIdentifier::decode(b"dtn:none") {
    Ok(report_to) => report_to,
    Err(endpoint_identifier_error) => panic!("invalid endpoint ID: {:?}", endpoint_identifier_error),
};

let delivery_options = DeliveryOptions {
    bundle_processing_control_flags: BundleProcessingControlFlags::new(0),
    extended_class_of_service: None,
};

let send_request = match SendRequest::new(source, destination, report_to, ClassOfService::Normal, true, delivery_options, 3600, b"hello") {
    Ok(send_request) => send_request,
    Err(bundle_protocol_service_error) => panic!("invalid send request: {:?}", bundle_protocol_service_error),
};

if let Err(bundle_protocol_agent_error) = sending_bundle_protocol_agent.send_request(send_request) {
    panic!("send request failed: {:?}", bundle_protocol_agent_error);
}

// Pass each bundle to the convergence layer that reaches its neighbor.
let mut delivered = false;

loop {
    match sending_bundle_protocol_agent.poll() {
        Ok(Some(BundleProtocolAgentOutput::ConvergenceLayerRequest(convergence_layer_request))) => {
            assert_eq!(convergence_layer_request.neighbor, 2);

            if let Err(bundle_protocol_agent_error) = receiving_bundle_protocol_agent.receive(convergence_layer_request.bundle) {
                panic!("bundle reception failed: {:?}", bundle_protocol_agent_error);
            }
        },
        Ok(Some(BundleProtocolAgentOutput::BundleDeliveryIndication(_))) => (),
        Ok(None) => break,
        Err(bundle_protocol_agent_error) => panic!("bundle forwarding failed: {:?}", bundle_protocol_agent_error),
    }
}

// BundleDelivery.indication
loop {
    match receiving_bundle_protocol_agent.poll() {
        Ok(Some(BundleProtocolAgentOutput::BundleDeliveryIndication(bundle_delivery_indication))) => {
            assert_eq!(bundle_delivery_indication.application_data_unit, b"hello");

            delivered = true;
        },
        Ok(Some(BundleProtocolAgentOutput::ConvergenceLayerRequest(_))) => (),
        Ok(None) => break,
        Err(bundle_protocol_agent_error) => panic!("bundle delivery failed: {:?}", bundle_protocol_agent_error),
    }
}

assert!(delivered);
```
