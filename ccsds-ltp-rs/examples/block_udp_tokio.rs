//! Transfers a block that consists only of red-part data between two `ccsds-ltp-rs` async engines, each driven by `AsyncEngine::run` over a `ccsds-io-rs` `tokio-udp` UDP link on loopback, on a tokio current-thread runtime.

use std::net::SocketAddr;

use ccsds_io_rs::alarm::Alarm;
use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;
use ccsds_io_rs::receive::Receive;
use ccsds_io_rs::tokio::udp::UdpLink;
use ccsds_io_rs::tokio::udp::UdpLinkError;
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
use ccsds_ltp_rs::service::engine::EngineError;
use ccsds_ltp_rs::service::engine::EngineInput;
use ccsds_ltp_rs::service::engine::async_engine::AsyncEngine;
use ccsds_ltp_rs::service::engine::engine::Engine;
use ccsds_ltp_rs::service::licklider_transmission_protocol_service::Indication;
use ccsds_ltp_rs::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;
use ccsds_ltp_rs::service::service_data_aggregation_service::service_data_aggregation_indication::ServiceDataAggregationIndication;
use ccsds_ltp_rs::service::underlying_communication_protocol_service::segment_request::SegmentRequest;
use core::convert::Infallible;
use core::future::pending;
use core::time::Duration;
use tokio::net::UdpSocket;
use tokio::sync::Notify;
use tokio::time::Instant;

const SENDING_ENGINE_IDENTIFIER: u64 = 1;
const RECEIVING_ENGINE_IDENTIFIER: u64 = 2;
const CLIENT_SERVICE_IDENTIFIER: u64 = 7;
const MAXIMUM_SEGMENT_LENGTH: usize = 128;
const BLOCK: [u8; 4] = [0xDE, 0xAD, 0xBE, 0xEF];

// The address of the remote engine in the underlying communication protocol is its UDP socket address.
struct Configuration {
    local_engine_identifier: u64,
    remote_address: SocketAddr,
}

impl ManagementInformationBase for Configuration {
    type Address = SocketAddr;

    fn local_engine_configuration_information(&self) -> LocalEngineConfigurationInformation<'_> {
        LocalEngineConfigurationInformation {
            local_engine_identifier: self.local_engine_identifier,
            checkpoint_retransmission_limit: 2,
            report_segment_retransmission_limit: 2,
            reception_problem_limit: 4,
            cancellation_segment_retransmission_limit: 2,
            retransmission_cycle_limit: 2,
            local_queuing_and_processing_delay: Duration::from_millis(100),
            local_operating_schedule: &[],
            service_data_aggregation_aggregation_size: 64,
            service_data_aggregation_aggregation_time: Duration::from_secs(1),
            implements_green_part_data: true,
        }
    }

    fn remote_engine_configuration_information(&self, remote_engine_identifier: u64) -> Option<RemoteEngineConfigurationInformation<'_, SocketAddr>> {
        Some(RemoteEngineConfigurationInformation {
            remote_engine_identifier,
            underlying_communication_protocols_address: self.remote_address,
            maximum_segment_length: MAXIMUM_SEGMENT_LENGTH,
            one_way_light_time_outbound: Duration::from_millis(100),
            one_way_light_time_inbound: Duration::from_millis(100),
            remote_queuing_and_processing_delay: Duration::from_millis(100),
            remote_operating_schedule: &[],
            use_authentication_when_sending: false,
            allowable_authentication_ciphersuites: &[],
            sending_authentication_keys: &[],
            require_authentication_on_incoming_sessions: false,
            receiving_authentication_keys: &[],
        })
    }
}

// The engine reads the time elapsed since `start` and waits on the same clock through `Alarm`.
#[derive(Clone, Copy)]
struct TokioClock {
    start: Instant,
}

impl Clock for TokioClock {
    fn now(&self) -> Duration {
        self.start.elapsed()
    }
}

impl Alarm for TokioClock {
    type Instant = Duration;

    async fn wait_until(&mut self, instant: Self::Instant) {
        tokio::time::sleep_until(self.start + instant).await;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnderlyingCommunicationProtocolError {
    UdpLinkError(UdpLinkError),
    UnknownAddress,
}

// The underlying communication protocol: one UDP link to the remote engine, whose source address is that of the link.
struct UnderlyingCommunicationProtocol {
    udp_link: UdpLink,
}

impl ErrorType for UnderlyingCommunicationProtocol {
    type Error = UnderlyingCommunicationProtocolError;
}

impl<'a> Deliver<SegmentRequest<'a, SocketAddr>> for UnderlyingCommunicationProtocol {
    async fn deliver(&mut self, segment_request: SegmentRequest<'a, SocketAddr>) -> Result<(), Self::Error> {
        if segment_request.underlying_communication_protocols_address != self.udp_link.remote_address() {
            return Err(UnderlyingCommunicationProtocolError::UnknownAddress);
        }

        match self.udp_link.deliver(segment_request.segment).await {
            Ok(()) => Ok(()),
            Err(udp_link_error) => Err(UnderlyingCommunicationProtocolError::UdpLinkError(udp_link_error)),
        }
    }
}

impl Receive for UnderlyingCommunicationProtocol {
    type Item<'b> = (&'b [u8], SocketAddr);

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        let remote_address = self.udp_link.remote_address();

        match self.udp_link.receive(buffer).await {
            Ok(segment) => Ok((segment, remote_address)),
            Err(udp_link_error) => Err(UnderlyingCommunicationProtocolError::UdpLinkError(udp_link_error)),
        }
    }
}

// The client service instance: requests the link to the remote engine, then transmits `block` if any, then waits.
struct ClientServiceRequests {
    remote_engine_identifier: u64,
    started: bool,
    block: Option<&'static [u8]>,
}

impl ErrorType for ClientServiceRequests {
    type Error = &'static str;
}

impl Receive for ClientServiceRequests {
    type Item<'b> = EngineInput<&'b [u8]>;

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        if !self.started {
            self.started = true;

            return Ok(EngineInput::StartTransmission(self.remote_engine_identifier));
        }

        let block = match self.block.take() {
            Some(block) => block,
            None => return pending().await,
        };

        // The client service data is copied into the buffer passed to `receive`.
        let client_service_data_to_send = match buffer.get_mut(..block.len()) {
            Some(client_service_data_to_send) => client_service_data_to_send,
            None => return Err("input buffer too short"),
        };

        client_service_data_to_send.copy_from_slice(block);

        // Transmission.request: all octets are red-part data.
        match TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, self.remote_engine_identifier, &*client_service_data_to_send, block.len()) {
            Ok(transmission_request) => Ok(EngineInput::TransmissionRequest(transmission_request)),
            Err(_) => Err("invalid transmission request"),
        }
    }
}

// The client service instance: records the red part received and notifies `notify` at RedPartReception.indication or TransmissionSessionCompletion.indication.
struct ClientServiceIndications<'n> {
    engine_name: &'static str,
    red_part: Option<[u8; 4]>,
    notify: &'n Notify,
}

impl ErrorType for ClientServiceIndications<'_> {
    type Error = Infallible;
}

impl<'a> Deliver<Indication<'a>> for ClientServiceIndications<'_> {
    async fn deliver(&mut self, indication: Indication<'a>) -> Result<(), Self::Error> {
        println!("block_udp_tokio: {} {indication:02X?}", self.engine_name);

        match indication {
            Indication::RedPartReceptionIndication(red_part_reception_indication) => {
                self.red_part = red_part_reception_indication.red_part_bytes.try_into().ok();
                self.notify.notify_one();
            },
            Indication::TransmissionSessionCompletionIndication(_) => self.notify.notify_one(),
            _ => (),
        }

        Ok(())
    }
}

impl<'a> Deliver<ServiceDataAggregationIndication<Indication<'a>>> for ClientServiceIndications<'_> {
    async fn deliver(&mut self, service_data_aggregation_indication: ServiceDataAggregationIndication<Indication<'a>>) -> Result<(), Self::Error> {
        println!("block_udp_tokio: {} {service_data_aggregation_indication:02X?}", self.engine_name);

        Ok(())
    }
}

// `AsyncEngine::run` delivers an error of its provider here and continues.
impl Deliver<EngineError> for ClientServiceIndications<'_> {
    async fn deliver(&mut self, engine_error: EngineError) -> Result<(), Self::Error> {
        println!("block_udp_tokio: {} {engine_error:?}", self.engine_name);

        Ok(())
    }
}

// Declares an async engine over `udp_link`, and its storage for one session in each direction, in the enclosing scope.
macro_rules! async_engine {
    ($async_engine:ident, $engine_name:expr, $local_engine_identifier:expr, $clock:expr, $udp_link:expr, $notify:expr) => {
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
        let udp_link: UdpLink = $udp_link;
        let engine = Engine::new(
            Configuration { local_engine_identifier: $local_engine_identifier, remote_address: udp_link.remote_address() },
            $clock,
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
        let mut $async_engine = AsyncEngine::new(engine, UnderlyingCommunicationProtocol { udp_link }, ClientServiceIndications { engine_name: $engine_name, red_part: None, notify: $notify });
    };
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

async fn run() -> Result<(), &'static str> {
    let (sending_socket, sending_address) = match bind().await {
        Ok(bound) => bound,
        Err(error) => return Err(error),
    };

    let (receiving_socket, receiving_address) = match bind().await {
        Ok(bound) => bound,
        Err(error) => return Err(error),
    };

    let clock = TokioClock { start: Instant::now() };
    let transmission_session_completion = Notify::new();
    let red_part_reception = Notify::new();

    async_engine!(async_sending_engine, "sending engine", SENDING_ENGINE_IDENTIFIER, clock, UdpLink::new(sending_socket, receiving_address), &transmission_session_completion);
    async_engine!(async_receiving_engine, "receiving engine", RECEIVING_ENGINE_IDENTIFIER, clock, UdpLink::new(receiving_socket, sending_address), &red_part_reception);

    let mut sending_requests = ClientServiceRequests { remote_engine_identifier: RECEIVING_ENGINE_IDENTIFIER, started: false, block: Some(&BLOCK) };
    let mut receiving_requests = ClientServiceRequests { remote_engine_identifier: SENDING_ENGINE_IDENTIFIER, started: false, block: None };
    let mut sending_input_buffer = [0u8; 64];
    let mut sending_segment_buffer = [0u8; MAXIMUM_SEGMENT_LENGTH];
    let mut receiving_input_buffer = [0u8; 64];
    let mut receiving_segment_buffer = [0u8; MAXIMUM_SEGMENT_LENGTH];

    // Each `run` repeats until an error, so the engines run until the block is received and the transmission session completes.
    let result = tokio::select! {
        ((), ()) = async { tokio::join!(transmission_session_completion.notified(), red_part_reception.notified()) } => Ok(()),
        _ = async_sending_engine.run(&mut sending_requests, &mut sending_input_buffer, &mut sending_segment_buffer) => Err("sending engine failed"),
        _ = async_receiving_engine.run(&mut receiving_requests, &mut receiving_input_buffer, &mut receiving_segment_buffer) => Err("receiving engine failed"),
    };

    if let Err(error) = result {
        return Err(error);
    }

    if async_receiving_engine.user().red_part != Some(BLOCK) {
        return Err("unexpected red part");
    }

    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let passed = match run().await {
        Ok(()) => true,
        Err(error) => {
            println!("block_udp_tokio: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("block_udp_tokio: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
