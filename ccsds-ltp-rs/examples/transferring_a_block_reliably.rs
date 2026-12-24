//! Transfers a block that consists only of red-part data between two sync LTP engines: the receiving engine answers with a report segment, which the sending engine acknowledges before it completes the session.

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
const MAXIMUM_SEGMENT_LENGTH: usize = 128;
const BLOCK: [u8; 4] = [0xDE, 0xAD, 0xBE, 0xEF];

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
            maximum_segment_length: MAXIMUM_SEGMENT_LENGTH,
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

// Return the time of a monotonic clock here. Call `Engine::expire_timers` at `Engine::next_expiration` to evaluate the timers against it.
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
        let mut transmission_buffer = [0u8; MAXIMUM_SEGMENT_LENGTH];
        let mut authentication_buffer = [0u8; MAXIMUM_SEGMENT_LENGTH];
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
    segment: Option<([u8; MAXIMUM_SEGMENT_LENGTH], usize)>,
    red_part: Option<[u8; 4]>,
    completed: bool,
}

impl Outcome {
    fn segment(&self) -> Option<&[u8]> {
        match &self.segment {
            Some((segment, segment_length)) => segment.get(..*segment_length),
            None => None,
        }
    }
}

// Polls the outputs until none remain. Send each segment to the address in its request, and deliver each indication to the client service instance.
fn poll(engine_name: &str, mut engine_outputs: EngineOutputs<'_, '_, '_, Configuration, FixedClock, FixedNumber, NoAuthentication, NoAggregation>) -> Result<Outcome, &'static str> {
    let mut outcome = Outcome::default();

    loop {
        let engine_output = match engine_outputs.poll() {
            Ok(Some(engine_output)) => engine_output,
            Ok(None) => return Ok(outcome),
            Err(_) => return Err("engine failed"),
        };

        println!("transferring_a_block_reliably: {engine_name} {engine_output:02X?}");

        match engine_output {
            EngineOutput::SegmentRequest(segment_request) => {
                let mut segment = [0u8; MAXIMUM_SEGMENT_LENGTH];
                let segment_length = segment_request.segment.len();

                match segment.get_mut(..segment_length) {
                    Some(destination) => destination.copy_from_slice(segment_request.segment),
                    None => return Err("segment too long"),
                }

                outcome.segment = Some((segment, segment_length));
            },
            EngineOutput::Indication(Indication::RedPartReceptionIndication(red_part_reception_indication)) => outcome.red_part = red_part_reception_indication.red_part_bytes.try_into().ok(),
            EngineOutput::Indication(Indication::TransmissionSessionCompletionIndication(_)) => outcome.completed = true,
            _ => (),
        }
    }
}

fn run() -> Result<(), &'static str> {
    engine!(sending_engine, SENDING_ENGINE_IDENTIFIER);
    engine!(receiving_engine, RECEIVING_ENGINE_IDENTIFIER);

    // Report that the link to the remote engine is available.
    if let Err(error) = poll("sending engine", sending_engine.start_transmission(RECEIVING_ENGINE_IDENTIFIER)) {
        return Err(error);
    }

    if let Err(error) = poll("receiving engine", receiving_engine.start_transmission(SENDING_ENGINE_IDENTIFIER)) {
        return Err(error);
    }

    // Transmission.request: all 4 octets are red-part data.
    let transmission_request = match TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, RECEIVING_ENGINE_IDENTIFIER, BLOCK.as_slice(), BLOCK.len()) {
        Ok(transmission_request) => transmission_request,
        Err(_) => return Err("invalid transmission request"),
    };

    let transmission = match poll("sending engine", sending_engine.transmission_request(transmission_request)) {
        Ok(transmission) => transmission,
        Err(error) => return Err(error),
    };

    let data_segment = match transmission.segment() {
        Some(data_segment) => data_segment,
        None => return Err("missing data segment"),
    };

    // The receiving engine delivers RedPartReception.indication and returns a report segment.
    let reception = match poll("receiving engine", receiving_engine.receive(data_segment, SENDING_ENGINE_IDENTIFIER)) {
        Ok(reception) => reception,
        Err(error) => return Err(error),
    };

    if reception.red_part != Some(BLOCK) {
        return Err("unexpected red part");
    }

    let report_segment = match reception.segment() {
        Some(report_segment) => report_segment,
        None => return Err("missing report segment"),
    };

    // The sending engine delivers TransmissionSessionCompletion.indication and returns a report-acknowledgment segment.
    let completion = match poll("sending engine", sending_engine.receive(report_segment, RECEIVING_ENGINE_IDENTIFIER)) {
        Ok(completion) => completion,
        Err(error) => return Err(error),
    };

    if !completion.completed {
        return Err("missing transmission session completion");
    }

    let report_acknowledgment_segment = match completion.segment() {
        Some(report_acknowledgment_segment) => report_acknowledgment_segment,
        None => return Err("missing report-acknowledgment segment"),
    };

    // The receiving engine closes the reception session and returns nothing.
    let acknowledgment = match poll("receiving engine", receiving_engine.receive(report_acknowledgment_segment, SENDING_ENGINE_IDENTIFIER)) {
        Ok(acknowledgment) => acknowledgment,
        Err(error) => return Err(error),
    };

    if acknowledgment.segment.is_some() {
        return Err("unexpected segment");
    }

    if sending_engine.next_expiration().is_some() || receiving_engine.next_expiration().is_some() {
        return Err("unexpected running timer");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("transferring_a_block_reliably: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("transferring_a_block_reliably: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
