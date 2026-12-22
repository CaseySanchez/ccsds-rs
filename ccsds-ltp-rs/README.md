# ccsds-ltp-rs

Implements the [CCSDS 734.1-B-1 Licklider Transmission Protocol](https://ccsds.org/publications/bluebooks/entry/3163/) standard.

## Dependencies

None. CCSDS 734.1-B-1 references CCSDS 133.1-B-2 and 133.0-B-1 normatively (1.6 [9], [11]) for carrying LTP segments (annex B), which this crate does not implement; the caller carries the segments over the underlying service.

The `async` feature also depends on [ccsds-io-rs](../ccsds-io-rs/), which no document references.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the LTP internal procedures (RFC 5326 6), LTP authentication (RFC 5327 2.1), Service Data Aggregation (7.2), and the management information base (annex C). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the LTP segment structure (RFC 5326 3) and self-delimiting numeric values (RFC 5326 2). |
| [service](./src/service/) | Implements the LTP service primitives (4), the SDA service interface (7.2.2), the underlying communication protocol primitives (RFC 5326 5), and the LTP engine. |

## Conventions

- Each `Engine` method accepts one input and returns the `EngineOutputs` it causes. Poll them until they return `None`; dropping them earlier discards the notices not returned, and leaves the segments not returned queued.
- `EngineOutputs::poll` returns a rejection of the input after the outputs that precede it.
- Call `Engine::expire_timers` at `Engine::next_expiration`, the earliest time at which it has an effect, or periodically. Timers and aggregation time limits are evaluated against the caller-supplied `Clock` only when it is called.

## Features

| Name | Description |
| --- | --- |
| `async` | Adds `AsyncEngine`, which calls the `Engine` and awaits the underlying communication protocol, the client service, and the clock through the `ccsds-io-rs` traits. |

With `async`:

- The underlying communication protocol implements `Deliver<SegmentRequest<'a, Address>>` and `Receive` with `Item<'b> = (&'b [u8], Address)`. The client service implements `Deliver<Indication<'a>>` and `Deliver<ServiceDataAggregationIndication<Indication<'a>>>`.
- The `Engine`'s `Clock` also implements `Alarm<Instant = Duration>`, so the wrapper waits on the same clock the `Engine` reads.
- `AsyncEngine::run` waits for the first of an `EngineInput`, a received segment, and `Engine::next_expiration`, applies it, delivers every output, and repeats until an error. The inputs implement `Receive` with `Item<'b> = EngineInput<&'b [u8]>`, copying any client service data into the buffer passed to `receive`.
- `run` drops the two receptions that did not complete, so the inputs and the underlying communication protocol must not lose a data unit when a `receive` future is dropped before it completes.
- Spawning `run` as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`).

## Examples

The `Engine` is sans-I/O. Each method takes a primitive, or a segment received from the underlying communication protocol, and returns the segments to send and the indications to deliver. The caller implements the management information base, the clock, the random number generator, and LTP authentication, and supplies every pool and buffer.

### Transferring a Block Reliably

The sending engine transmits a block that consists only of red-part data. The receiving engine answers with a report segment, which the sending engine acknowledges before it completes the session.

```rust
use ccsds_ltp_rs::function::IndicationOutbox;
use ccsds_ltp_rs::function::RandomNumberGenerator;
use ccsds_ltp_rs::function::engine_state::engine_state::EngineState;
use ccsds_ltp_rs::function::licklider_transmission_protocol_authentication::AuthenticationCryptography;
use ccsds_ltp_rs::function::management_information_base::LocalEngineConfigurationInformation;
use ccsds_ltp_rs::function::management_information_base::ManagementInformationBase;
use ccsds_ltp_rs::function::management_information_base::RemoteEngineConfigurationInformation;
use ccsds_ltp_rs::function::reception_session::reception_session::ReceptionSession;
use ccsds_ltp_rs::function::scope_list::Scope;
use ccsds_ltp_rs::function::service_data_aggregation::ClientDataUnitLength;
use ccsds_ltp_rs::function::transmission_session::transmission_session::TransmissionSession;
use ccsds_ltp_rs::protocol_data_unit::segment::extension::authentication_extension::Ciphersuite;
use ccsds_ltp_rs::protocol_data_unit::segment::report_segment::reception_claim::ReceptionClaim;
use ccsds_ltp_rs::service::engine::Clock;
use ccsds_ltp_rs::service::engine::EngineOutput;
use ccsds_ltp_rs::service::engine::engine::Engine;
use ccsds_ltp_rs::service::engine::engine::EngineOutputs;
use ccsds_ltp_rs::service::licklider_transmission_protocol_service::Indication;
use ccsds_ltp_rs::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;
use core::convert::Infallible;
use core::time::Duration;

const SENDING_ENGINE_IDENTIFIER: u64 = 1;
const RECEIVING_ENGINE_IDENTIFIER: u64 = 2;
const CLIENT_SERVICE_IDENTIFIER: u64 = 7;

// The address of each engine in the underlying communication protocol is its engine ID.
struct Configuration {
    local_engine_identifier: u64,
}

impl ManagementInformationBase for Configuration {
    type Address = u64;

    fn local_engine_configuration_information(&self) -> LocalEngineConfigurationInformation<'_> {
        LocalEngineConfigurationInformation {
            local_engine_identifier: self.local_engine_identifier,
            checkpoint_retransmission_limit: 2,
            report_segment_retransmission_limit: 2,
            reception_problem_limit: 4,
            cancellation_segment_retransmission_limit: 2,
            retransmission_cycle_limit: 2,
            local_queuing_and_processing_delay: Duration::from_secs(1),
            local_operating_schedule: &[],
            service_data_aggregation_aggregation_size: 64,
            service_data_aggregation_aggregation_time: Duration::from_secs(1),
            implements_green_part_data: true,
        }
    }

    fn remote_engine_configuration_information(&self, remote_engine_identifier: u64) -> Option<RemoteEngineConfigurationInformation<'_, u64>> {
        Some(RemoteEngineConfigurationInformation {
            remote_engine_identifier,
            underlying_communication_protocols_address: remote_engine_identifier,
            maximum_segment_length: 128,
            one_way_light_time_outbound: Duration::from_secs(1),
            one_way_light_time_inbound: Duration::from_secs(1),
            remote_queuing_and_processing_delay: Duration::from_secs(1),
            remote_operating_schedule: &[],
            use_authentication_when_sending: false,
            allowable_authentication_ciphersuites: &[],
            sending_authentication_keys: &[],
            require_authentication_on_incoming_sessions: false,
            receiving_authentication_keys: &[],
        })
    }
}

// Return the time of a monotonic clock here. Call `Engine::expire_timers` periodically to evaluate the timers against it.
struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> Duration {
        Duration::ZERO
    }
}

// Return an unpredictable number here.
struct FixedNumber;

impl RandomNumberGenerator for FixedNumber {
    fn random(&mut self, minimum: u64, _maximum: u64) -> u64 {
        minimum
    }
}

// LTP authentication is unused in this configuration.
struct NoAuthentication;

impl AuthenticationCryptography for NoAuthentication {
    type Error = Infallible;

    fn authentication_value_length(&self, _ciphersuite: Ciphersuite, _key: &[u8]) -> Option<usize> {
        None
    }

    fn generate(&mut self, _ciphersuite: Ciphersuite, _key: &[u8], _input: &[u8], _authentication_value: &mut [u8]) -> Result<(), Infallible> {
        Ok(())
    }

    fn verify(&mut self, _ciphersuite: Ciphersuite, _key: &[u8], _input: &[u8], _authentication_value: &[u8]) -> bool {
        false
    }
}

// Service Data Aggregation is unused in this configuration.
struct NoAggregation;

impl ClientDataUnitLength for NoAggregation {
    fn client_data_unit_length(&self, _client_service_identifier: u64, _buffer: &[u8]) -> Option<usize> {
        None
    }
}

// Declares an engine, and its storage for one session in each direction, in the enclosing scope.
macro_rules! engine {
    ($engine:ident, $local_engine_identifier:expr) => {
        let mut transmission_block = [0u8; 64];
        let mut transmission_scopes = [Scope::default(); 4];
        let mut transmission_checkpoints = [None; 4];
        let mut transmission_report_serial_numbers = [None; 4];
        let mut transmission_sessions = [TransmissionSession::new(&mut transmission_block, &mut transmission_scopes, &mut transmission_checkpoints, &mut transmission_report_serial_numbers)];
        let mut reception_block = [0u8; 64];
        let mut reception_scopes = [Scope::default(); 4];
        let mut reception_report_segments = [None; 4];
        let mut reception_claims = [ReceptionClaim::new(0, 0); 8];
        let mut reception_sessions = [ReceptionSession::new(&mut reception_block, &mut reception_scopes, &mut reception_report_segments, &mut reception_claims)];
        let mut queue = [None; 8];
        let mut remote_engines = [None; 1];
        let mut indications = [None; 8];
        let mut transmission_buffer = [0u8; 128];
        let mut authentication_buffer = [0u8; 128];
        let mut $engine = Engine::new(
            Configuration { local_engine_identifier: $local_engine_identifier },
            FixedClock,
            FixedNumber,
            NoAuthentication,
            NoAggregation,
            EngineState::new(&mut transmission_sessions, &mut reception_sessions, &mut queue, &mut remote_engines),
            IndicationOutbox::new(&mut indications),
            &[CLIENT_SERVICE_IDENTIFIER],
            &mut transmission_buffer,
            &mut authentication_buffer,
            &mut [],
        );
    };
}

// What one input to an engine caused.
#[derive(Default)]
struct Outcome {
    segment: Option<([u8; 128], usize)>,
    red_part: Option<[u8; 4]>,
    completed: bool,
}

// Polls the outputs until none remain. Send each segment to the address in its request, and deliver each indication to the client service instance.
fn poll(mut engine_outputs: EngineOutputs<'_, '_, '_, Configuration, FixedClock, FixedNumber, NoAuthentication, NoAggregation>) -> Outcome {
    let mut outcome = Outcome::default();

    loop {
        match engine_outputs.poll() {
            Ok(Some(EngineOutput::SegmentRequest(segment_request))) => {
                let mut segment = [0u8; 128];
                let segment_length = segment_request.segment.len();

                segment[..segment_length].copy_from_slice(segment_request.segment);
                outcome.segment = Some((segment, segment_length));
            },
            Ok(Some(EngineOutput::Indication(Indication::RedPartReceptionIndication(red_part_reception_indication)))) => outcome.red_part = red_part_reception_indication.red_part_bytes.try_into().ok(),
            Ok(Some(EngineOutput::Indication(Indication::TransmissionSessionCompletionIndication(_)))) => outcome.completed = true,
            Ok(Some(_)) => (),
            Ok(None) => return outcome,
            Err(engine_error) => panic!("engine failed: {:?}", engine_error),
        }
    }
}

engine!(sending_engine, SENDING_ENGINE_IDENTIFIER);
engine!(receiving_engine, RECEIVING_ENGINE_IDENTIFIER);

// Report that the link to the remote engine is available.
poll(sending_engine.start_transmission(RECEIVING_ENGINE_IDENTIFIER));
poll(receiving_engine.start_transmission(SENDING_ENGINE_IDENTIFIER));

// Transmission.request: all 4 octets are red-part data.
let block = [0xDE, 0xAD, 0xBE, 0xEF];

let transmission_request = match TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, RECEIVING_ENGINE_IDENTIFIER, &block, 4) {
    Ok(transmission_request) => transmission_request,
    Err(transmission_request_error) => panic!("invalid transmission request: {:?}", transmission_request_error),
};

let transmission = poll(sending_engine.transmission_request(transmission_request));

let (data_segment, data_segment_length) = match transmission.segment {
    Some(segment) => segment,
    None => panic!("missing data segment"),
};

// The receiving engine delivers RedPartReception.indication and returns a report segment.
let reception = poll(receiving_engine.receive(&data_segment[..data_segment_length], SENDING_ENGINE_IDENTIFIER));

assert_eq!(reception.red_part, Some(block));

let (report_segment, report_segment_length) = match reception.segment {
    Some(segment) => segment,
    None => panic!("missing report segment"),
};

// The sending engine delivers TransmissionSessionCompletion.indication and returns a report-acknowledgment segment.
let completion = poll(sending_engine.receive(&report_segment[..report_segment_length], RECEIVING_ENGINE_IDENTIFIER));

assert!(completion.completed);

let (report_acknowledgment_segment, report_acknowledgment_segment_length) = match completion.segment {
    Some(segment) => segment,
    None => panic!("missing report-acknowledgment segment"),
};

poll(receiving_engine.receive(&report_acknowledgment_segment[..report_acknowledgment_segment_length], SENDING_ENGINE_IDENTIFIER));
```
