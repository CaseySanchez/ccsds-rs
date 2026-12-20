use core::time::Duration;

use crate::function::engine_state::EngineStateError;
use crate::function::engine_state::QueuedSegment;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::management_information_base::RemoteEngineConfigurationInformation;
use crate::function::reception_session::reception_session::ReceptionSession;
use crate::protocol_data_unit::segment::SegmentError;
use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

pub mod acknowledge_cancellation_procedure;
pub mod cancel_session_procedure;
pub mod cancellation_request_procedure;
pub mod close_session_procedure;
pub mod data_segment_reception_procedure;
pub mod engine_state;
pub mod handle_miscolored_segment_procedure;
pub mod handling_system_error_conditions_procedure;
pub mod licklider_transmission_protocol_authentication;
pub mod management_information_base;
pub mod reception_session;
pub mod scope_list;
pub mod resume_timers_procedure;
pub mod retransmit_cancellation_segment_procedure;
pub mod retransmit_checkpoint_procedure;
pub mod retransmit_data_procedure;
pub mod retransmit_report_segment_procedure;
pub mod send_reception_report_procedure;
pub mod service_data_aggregation;
pub mod signify_green_part_segment_arrival_procedure;
pub mod signify_red_part_reception_procedure;
pub mod signify_transmission_completion_procedure;
pub mod start_cancel_timer_procedure;
pub mod start_checkpoint_timer_procedure;
pub mod start_report_segment_timer_procedure;
pub mod start_transmission_procedure;
pub mod stop_cancel_timer_procedure;
pub mod stop_report_segment_timer_procedure;
pub mod stop_transmission_procedure;
pub mod suspend_timers_procedure;
pub mod transmission_request_procedure;
pub mod transmission_session;

/// CCSDS 734.1-B-1 - 3.5.2 Limits on the Ranges of LTP Field Values
pub const INITIAL_SERIAL_NUMBER_MINIMUM: u64 = 1;

/// CCSDS 734.1-B-1 - 3.5.2 Limits on the Ranges of LTP Field Values
pub const INITIAL_SERIAL_NUMBER_MAXIMUM: u64 = (1 << 14) - 1;

/// CCSDS 734.1-B-1 - 3.5.4 Limits on the Ranges of LTP Field Values
pub const SERIAL_NUMBER_MAXIMUM: u64 = 1 << 32;

/// CCSDS 734.1-B-1 - 3.5.1 Limits on the Ranges of LTP Field Values
pub const SESSION_NUMBER_MINIMUM: u64 = 1;

/// CCSDS 734.1-B-1 - 3.5.1 Limits on the Ranges of LTP Field Values
pub const SESSION_NUMBER_MAXIMUM: u64 = (1 << 32) - 1;

/// CCSDS 734.1-B-1 - 3.5.3 Limits on the Ranges of LTP Field Values
pub trait RandomNumberGenerator {
    /// CCSDS 734.1-B-1 - 3.5.3 Limits on the Ranges of LTP Field Values
    fn random(&mut self, minimum: u64, maximum: u64) -> u64;
}

/// RFC 5326 - 6.2 Start Checkpoint Timer
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timer {
    pub transmission_time: Duration,
    pub expected_arrival_time: Duration,
    pub suspended: bool,
}

impl Timer {
    /// RFC 5326 - 6.7 Retransmit Checkpoint
    pub fn is_expired(&self, now: Duration) -> bool {
        !self.suspended && now >= self.expected_arrival_time
    }

    /// RFC 5326 - 6.7 Retransmit Checkpoint
    pub fn expiration(&self) -> Option<Duration> {
        if self.suspended {
            return None;
        }

        Some(self.expected_arrival_time)
    }
}

/// RFC 5326 - 6.15 Start Cancel Timer
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cancellation {
    pub segment_type_code: SegmentTypeCode,
    pub reason_code: ReasonCode,
    pub transmission_count: u64,
    pub timer: Option<Timer>,
}

/// CCSDS 734.1-B-1 - 7.2.3.2 Client Service Data
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientServiceData {
    pub session_index: usize,
    pub client_service_identifier: u64,
    pub length: usize,
}

/// RFC 5326 - 7 Notices to Client Service
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineIndication {
    TransmissionSessionStart {
        session_identifier: SessionIdentifier,
    },
    ReceptionSessionStart {
        session_identifier: SessionIdentifier,
    },
    GreenPartSegmentArrival {
        session_identifier: SessionIdentifier,
        offset: u64,
        end_of_block: bool,
        source_ltp_engine_identifier: u64,
    },
    RedPartReception {
        session_identifier: SessionIdentifier,
        client_service_data: ClientServiceData,
        end_of_block: bool,
        source_ltp_engine_identifier: u64,
    },
    InitialTransmissionCompletion {
        session_identifier: SessionIdentifier,
        client_service_data: ClientServiceData,
    },
    TransmissionSessionCompletion {
        session_identifier: SessionIdentifier,
        client_service_data: ClientServiceData,
    },
    TransmissionSessionCancellation {
        session_identifier: SessionIdentifier,
        reason_code: ReasonCode,
        client_service_data: ClientServiceData,
    },
    ReceptionSessionCancellation {
        session_identifier: SessionIdentifier,
        reason_code: ReasonCode,
        client_service_data: ClientServiceData,
    },
}

/// RFC 5326 - 7 Notices to Client Service
#[derive(Debug)]
pub struct IndicationOutbox<'o> {
    pub indications: &'o mut [Option<EngineIndication>],
    pub length: usize,
}

impl<'o> IndicationOutbox<'o> {
    /// RFC 5326 - 7 Notices to Client Service
    pub fn new(indications: &'o mut [Option<EngineIndication>]) -> Self {
        Self { indications, length: 0 }
    }

    /// RFC 5326 - 7 Notices to Client Service
    pub fn push(&mut self, engine_indication: EngineIndication) -> Result<(), ProcedureError> {
        match self.indications.get_mut(self.length) {
            Some(slot) => {
                *slot = Some(engine_indication);
                self.length += 1;

                Ok(())
            },
            None => Err(ProcedureError::OutboxFull),
        }
    }

    /// RFC 5326 - 7 Notices to Client Service
    pub fn iter(&self) -> impl Iterator<Item = EngineIndication> + '_ {
        self.indications[..self.length].iter().flatten().copied()
    }

    /// RFC 5326 - 7 Notices to Client Service
    pub fn clear(&mut self) {
        self.indications.iter_mut().for_each(|indication| *indication = None);
        self.length = 0;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcedureError {
    TransmissionSessionPoolFull,
    ReceptionSessionPoolFull,
    QueueFull,
    RemoteEnginePoolFull,
    OutboxFull,
    BlockTooLarge,
    EmptyBlock,
    SessionNumbersExhausted,
    GreenPartDataNotImplemented,
    UnknownRemoteEngine,
    UnknownSession,
    MaximumSegmentLengthTooSmall,
    SegmentError(SegmentError),
}

impl From<EngineStateError> for ProcedureError {
    fn from(value: EngineStateError) -> Self {
        match value {
            EngineStateError::QueueFull => ProcedureError::QueueFull,
            EngineStateError::RemoteEnginePoolFull => ProcedureError::RemoteEnginePoolFull,
        }
    }
}

/// RFC 5326 - 6.5 Suspend Timers
pub(crate) fn nominal_remote_engine_acknowledge_transmission_time<Address>(timer: &Timer, remote_engine_configuration_information: &RemoteEngineConfigurationInformation<'_, Address>) -> Duration {
    timer.transmission_time + remote_engine_configuration_information.one_way_light_time_outbound + remote_engine_configuration_information.remote_queuing_and_processing_delay
}

/// RFC 5326 - 6.5 Suspend Timers
pub(crate) fn for_each_timer_of_remote_engine<Address: Copy>(engine_state: &mut EngineState<'_, Address>, remote_engine_identifier: u64, mut apply: impl FnMut(&mut Timer)) {
    for transmission_session in engine_state.transmission_sessions.iter_mut() {
        let state = match transmission_session.state.as_mut() {
            Some(state) if state.destination_ltp_engine_identifier == remote_engine_identifier => state,
            _ => continue,
        };

        if let Some(timer) = state.cancellation.as_mut().and_then(|cancellation| cancellation.timer.as_mut()) {
            apply(timer);
        }

        transmission_session.checkpoints.iter_mut().flatten().filter_map(|checkpoint| checkpoint.timer.as_mut()).for_each(&mut apply);
    }

    for reception_session in engine_state.reception_sessions.iter_mut() {
        let state = match reception_session.state.as_mut() {
            Some(state) if state.session_identifier.session_originator == remote_engine_identifier => state,
            _ => continue,
        };

        if let Some(timer) = state.cancellation.as_mut().and_then(|cancellation| cancellation.timer.as_mut()) {
            apply(timer);
        }

        reception_session.report_segments.iter_mut().flatten().filter_map(|report_segment| report_segment.timer.as_mut()).for_each(&mut apply);
    }
}

/// RFC 5326 - 6.2 Start Checkpoint Timer
pub(crate) fn start_timer<Mib: ManagementInformationBase, Address: Copy>(management_information_base: &Mib, engine_state: &EngineState<'_, Address>, remote_engine_identifier: u64, now: Duration) -> Option<Timer> {
    let local_engine_configuration_information = management_information_base.local_engine_configuration_information();

    match management_information_base.remote_engine_configuration_information(remote_engine_identifier) {
        Some(remote_engine_configuration_information) => {
            let expected_arrival_time = now
                + remote_engine_configuration_information.one_way_light_time_outbound
                + remote_engine_configuration_information.remote_queuing_and_processing_delay
                + remote_engine_configuration_information.one_way_light_time_inbound
                + local_engine_configuration_information.local_queuing_and_processing_delay;

            Some(Timer {
                transmission_time: now,
                expected_arrival_time,
                suspended: !engine_state.remote_engine_state(remote_engine_identifier).reception_started,
            })
        },
        None => None,
    }
}

/// CCSDS 734.1-B-1 - 3.5.4 Limits on the Ranges of LTP Field Values
pub(crate) fn initial_serial_number<Random: RandomNumberGenerator>(random_number_generator: &mut Random) -> u64 {
    random_number_generator.random(INITIAL_SERIAL_NUMBER_MINIMUM, INITIAL_SERIAL_NUMBER_MAXIMUM).clamp(INITIAL_SERIAL_NUMBER_MINIMUM, INITIAL_SERIAL_NUMBER_MAXIMUM)
}

/// RFC 5326 - 6.19 Cancel Session
pub(crate) fn cancel_transmission_session<Address: Copy>(engine_state: &mut EngineState<'_, Address>, transmission_session_index: usize) {
    let session_number = match engine_state.transmission_sessions[transmission_session_index].state {
        Some(state) => state.session_identifier.session_number,
        None => return,
    };

    engine_state.remove_queued_segments_of_transmission_session(session_number);

    let transmission_session = &mut engine_state.transmission_sessions[transmission_session_index];

    transmission_session.checkpoints.iter_mut().for_each(|checkpoint| *checkpoint = None);

    if let Some(state) = transmission_session.state.as_mut()
        && let Some(cancellation) = state.cancellation.as_mut()
    {
        cancellation.timer = None;
    }
}

/// RFC 5326 - 6.19 Cancel Session
pub(crate) fn cancel_reception_session<Address: Copy>(engine_state: &mut EngineState<'_, Address>, reception_session_index: usize) {
    let session_identifier = match engine_state.reception_sessions[reception_session_index].state {
        Some(state) => state.session_identifier,
        None => return,
    };

    engine_state.remove_queued_segments_of_reception_session(session_identifier);

    let reception_session = &mut engine_state.reception_sessions[reception_session_index];

    reception_session.report_segments.iter_mut().flatten().for_each(|report_segment| report_segment.timer = None);

    if let Some(state) = reception_session.state.as_mut()
        && let Some(cancellation) = state.cancellation.as_mut()
    {
        cancellation.timer = None;
    }
}

/// RFC 5326 - 6.19 Cancel Session
pub(crate) fn queue_cancel_segment_from_block_sender<Mib: ManagementInformationBase>(
    management_information_base: &Mib,
    engine_state: &mut EngineState<'_, Mib::Address>,
    transmission_session_index: usize,
    reason_code: ReasonCode,
) -> Result<(), ProcedureError> {
    let state = match engine_state.transmission_sessions[transmission_session_index].state {
        Some(state) => state,
        None => return Err(ProcedureError::UnknownSession),
    };

    let remote_engine_configuration_information = match management_information_base.remote_engine_configuration_information(state.destination_ltp_engine_identifier) {
        Some(remote_engine_configuration_information) => remote_engine_configuration_information,
        None => {
            engine_state.transmission_sessions[transmission_session_index].close();

            return Ok(());
        },
    };

    if let Err(error) = engine_state.enqueue(
        Some(state.destination_ltp_engine_identifier),
        remote_engine_configuration_information.underlying_communication_protocols_address,
        QueuedSegment::CancelSegment {
            session_identifier: state.session_identifier,
            segment_type_code: SegmentTypeCode::CancelSegmentFromBlockSender,
            reason_code,
        },
    ) {
        return Err(ProcedureError::from(error));
    }

    if let Some(state) = engine_state.transmission_sessions[transmission_session_index].state.as_mut() {
        state.cancellation = Some(Cancellation {
            segment_type_code: SegmentTypeCode::CancelSegmentFromBlockSender,
            reason_code,
            transmission_count: 1,
            timer: None,
        });
    }

    Ok(())
}

/// RFC 5326 - 6.19 Cancel Session
pub(crate) fn queue_cancel_segment_from_block_receiver<Mib: ManagementInformationBase>(
    management_information_base: &Mib,
    engine_state: &mut EngineState<'_, Mib::Address>,
    reception_session_index: usize,
    reason_code: ReasonCode,
) -> Result<(), ProcedureError> {
    let state = match engine_state.reception_sessions[reception_session_index].state {
        Some(state) => state,
        None => return Err(ProcedureError::UnknownSession),
    };

    let remote_engine_identifier = state.session_identifier.session_originator;

    let remote_engine_configuration_information = match management_information_base.remote_engine_configuration_information(remote_engine_identifier) {
        Some(remote_engine_configuration_information) => remote_engine_configuration_information,
        None => {
            engine_state.reception_sessions[reception_session_index].close();

            return Ok(());
        },
    };

    if let Err(error) = engine_state.enqueue(
        Some(remote_engine_identifier),
        remote_engine_configuration_information.underlying_communication_protocols_address,
        QueuedSegment::CancelSegment {
            session_identifier: state.session_identifier,
            segment_type_code: SegmentTypeCode::CancelSegmentFromBlockReceiver,
            reason_code,
        },
    ) {
        return Err(ProcedureError::from(error));
    }

    if let Some(state) = engine_state.reception_sessions[reception_session_index].state.as_mut() {
        state.cancellation = Some(Cancellation {
            segment_type_code: SegmentTypeCode::CancelSegmentFromBlockReceiver,
            reason_code,
            transmission_count: 1,
            timer: None,
        });
    }

    Ok(())
}

/// RFC 5326 - 6.22 Handling System Error Conditions
pub(crate) fn cancel_transmission_session_with<Mib: ManagementInformationBase>(
    management_information_base: &Mib,
    engine_state: &mut EngineState<'_, Mib::Address>,
    transmission_session_index: usize,
    reason_code: ReasonCode,
    outbox: &mut IndicationOutbox<'_>,
) -> Result<(), ProcedureError> {
    let session_identifier = match engine_state.transmission_sessions[transmission_session_index].state {
        Some(state) => state.session_identifier,
        None => return Err(ProcedureError::UnknownSession),
    };

    let client_service_data = transmission_client_service_data(engine_state, transmission_session_index);

    cancel_transmission_session(engine_state, transmission_session_index);

    if let Err(error) = queue_cancel_segment_from_block_sender(management_information_base, engine_state, transmission_session_index, reason_code) {
        return Err(error);
    }

    outbox.push(EngineIndication::TransmissionSessionCancellation { session_identifier, reason_code, client_service_data })
}

/// RFC 5326 - 6.22 Handling System Error Conditions
pub(crate) fn cancel_reception_session_with<Mib: ManagementInformationBase>(
    management_information_base: &Mib,
    engine_state: &mut EngineState<'_, Mib::Address>,
    reception_session_index: usize,
    reason_code: ReasonCode,
    outbox: &mut IndicationOutbox<'_>,
) -> Result<(), ProcedureError> {
    let session_identifier = match engine_state.reception_sessions[reception_session_index].state {
        Some(state) => state.session_identifier,
        None => return Err(ProcedureError::UnknownSession),
    };

    let client_service_data = reception_client_service_data(engine_state, reception_session_index);

    cancel_reception_session(engine_state, reception_session_index);

    if let Err(error) = queue_cancel_segment_from_block_receiver(management_information_base, engine_state, reception_session_index, reason_code) {
        return Err(error);
    }

    outbox.push(EngineIndication::ReceptionSessionCancellation { session_identifier, reason_code, client_service_data })
}

/// CCSDS 734.1-B-1 - 7.2.3.2 Client Service Data
pub(crate) fn transmission_client_service_data<Address>(engine_state: &EngineState<'_, Address>, transmission_session_index: usize) -> ClientServiceData {
    let (client_service_identifier, length) = match engine_state.transmission_sessions[transmission_session_index].state {
        Some(state) => (state.destination_client_service_identifier, state.block_length as usize),
        None => (0, 0),
    };

    ClientServiceData {
        session_index: transmission_session_index,
        client_service_identifier,
        length,
    }
}

/// CCSDS 734.1-B-1 - 7.2.3.5.2 Reception Cancellation
pub(crate) fn reception_client_service_data<Address>(engine_state: &EngineState<'_, Address>, reception_session_index: usize) -> ClientServiceData {
    let reception_session = &engine_state.reception_sessions[reception_session_index];

    let received_prefix_length = match reception_session.received_scopes.iter().next() {
        Some(scope) if scope.lower_bound == 0 => scope.upper_bound,
        _ => 0,
    };

    let (client_service_identifier, length) = match &reception_session.state {
        Some(state) => (state.client_service_identifier, state.red_part_length.map_or(received_prefix_length, |red_part_length| red_part_length.min(received_prefix_length)) as usize),
        None => (0, 0),
    };

    ClientServiceData {
        session_index: reception_session_index,
        client_service_identifier,
        length,
    }
}

/// RFC 5326 - 6.14 Stop RS Timer
pub(crate) fn is_reception_session_complete<Address>(reception_session: &ReceptionSession<'_, Address>) -> bool {
    match reception_session.state.as_ref() {
        Some(state) => state.cancellation.is_none() && state.block_length.is_some() && (state.red_part_delivered || state.highest_red_part_offset.is_none()) && !reception_session.has_unacknowledged_report_segment(),
        None => false,
    }
}

#[cfg(test)]
pub(crate) mod test {
    use core::time::Duration;

    use crate::function::RandomNumberGenerator;
    use crate::function::licklider_transmission_protocol_authentication::AuthenticationCryptography;
    use crate::function::management_information_base::AuthenticationKey;
    use crate::function::management_information_base::LocalEngineConfigurationInformation;
    use crate::function::management_information_base::ManagementInformationBase;
    use crate::function::management_information_base::RemoteEngineConfigurationInformation;
    use crate::function::service_data_aggregation::ClientDataUnitLength;
    use crate::protocol_data_unit::segment::extension::authentication_extension::Ciphersuite;
    use crate::protocol_data_unit::segment::extension::authentication_extension::HMAC_SHA1_80_AUTHENTICATION_VALUE_LENGTH;

    pub(crate) const LOCAL_ENGINE_IDENTIFIER: u64 = 1;
    pub(crate) const REMOTE_ENGINE_IDENTIFIER: u64 = 2;
    pub(crate) const UNCONFIGURED_ENGINE_IDENTIFIER: u64 = 9;
    pub(crate) const CLIENT_SERVICE_IDENTIFIER: u64 = 1;
    pub(crate) const INITIAL_SERIAL_NUMBER: u64 = 100;
    pub(crate) const ROUND_TRIP: Duration = Duration::from_secs(4);

    #[derive(Debug, Clone, Copy)]
    pub(crate) struct TestManagementInformationBase {
        pub(crate) local_engine_identifier: u64,
        pub(crate) maximum_segment_length: usize,
        pub(crate) retransmission_limit: u64,
        pub(crate) implements_green_part_data: bool,
        pub(crate) use_authentication_when_sending: bool,
        pub(crate) require_authentication_on_incoming_sessions: bool,
        pub(crate) allowable_authentication_ciphersuites: &'static [Ciphersuite],
        pub(crate) service_data_aggregation_aggregation_size: usize,
    }

    impl TestManagementInformationBase {
        pub(crate) fn new(local_engine_identifier: u64) -> Self {
            Self {
                local_engine_identifier,
                maximum_segment_length: 1024,
                retransmission_limit: 2,
                implements_green_part_data: true,
                use_authentication_when_sending: false,
                require_authentication_on_incoming_sessions: false,
                allowable_authentication_ciphersuites: &[Ciphersuite::HmacSha1_80],
                service_data_aggregation_aggregation_size: 1024,
            }
        }
    }

    impl ManagementInformationBase for TestManagementInformationBase {
        type Address = u16;

        fn local_engine_configuration_information(&self) -> LocalEngineConfigurationInformation<'_> {
            LocalEngineConfigurationInformation {
                local_engine_identifier: self.local_engine_identifier,
                checkpoint_retransmission_limit: self.retransmission_limit,
                report_segment_retransmission_limit: self.retransmission_limit,
                reception_problem_limit: self.retransmission_limit + 2,
                cancellation_segment_retransmission_limit: self.retransmission_limit,
                retransmission_cycle_limit: self.retransmission_limit,
                local_queuing_and_processing_delay: Duration::from_secs(1),
                local_operating_schedule: &[],
                service_data_aggregation_aggregation_size: self.service_data_aggregation_aggregation_size,
                service_data_aggregation_aggregation_time: Duration::from_secs(1),
                implements_green_part_data: self.implements_green_part_data,
            }
        }

        fn remote_engine_configuration_information(&self, remote_engine_identifier: u64) -> Option<RemoteEngineConfigurationInformation<'_, Self::Address>> {
            if remote_engine_identifier == UNCONFIGURED_ENGINE_IDENTIFIER {
                return None;
            }

            Some(RemoteEngineConfigurationInformation {
                remote_engine_identifier,
                underlying_communication_protocols_address: remote_engine_identifier as u16,
                maximum_segment_length: self.maximum_segment_length,
                one_way_light_time_outbound: Duration::from_secs(1),
                one_way_light_time_inbound: Duration::from_secs(1),
                remote_queuing_and_processing_delay: Duration::from_secs(1),
                remote_operating_schedule: &[],
                use_authentication_when_sending: self.use_authentication_when_sending,
                allowable_authentication_ciphersuites: self.allowable_authentication_ciphersuites,
                sending_authentication_keys: &AUTHENTICATION_KEYS,
                require_authentication_on_incoming_sessions: self.require_authentication_on_incoming_sessions,
                receiving_authentication_keys: &AUTHENTICATION_KEYS,
            })
        }
    }

    pub(crate) const AUTHENTICATION_KEYS: [AuthenticationKey<'static>; 1] = [AuthenticationKey {
        ciphersuite: Ciphersuite::HmacSha1_80,
        key: &[0x5A, 0xA5],
    }];

    #[derive(Debug, Clone, Copy, Default)]
    pub(crate) struct TestCryptography;

    impl TestCryptography {
        fn authentication_value(key: &[u8], input: &[u8], authentication_value: &mut [u8]) {
            for (index, octet) in authentication_value.iter_mut().enumerate() {
                *octet = index as u8;

                for (input_index, input_octet) in input.iter().enumerate() {
                    *octet = octet.wrapping_mul(31).wrapping_add(*input_octet).wrapping_add(input_index as u8);
                }

                for key_octet in key.iter() {
                    *octet = octet.wrapping_mul(17).wrapping_add(*key_octet);
                }
            }
        }
    }

    impl AuthenticationCryptography for TestCryptography {
        type Error = core::convert::Infallible;

        fn authentication_value_length(&self, ciphersuite: Ciphersuite, _key: &[u8]) -> Option<usize> {
            match ciphersuite {
                Ciphersuite::HmacSha1_80 | Ciphersuite::Null => Some(HMAC_SHA1_80_AUTHENTICATION_VALUE_LENGTH),
                _ => None,
            }
        }

        fn generate(&mut self, _ciphersuite: Ciphersuite, key: &[u8], input: &[u8], authentication_value: &mut [u8]) -> Result<(), Self::Error> {
            Self::authentication_value(key, input, authentication_value);

            Ok(())
        }

        fn verify(&mut self, _ciphersuite: Ciphersuite, key: &[u8], input: &[u8], authentication_value: &[u8]) -> bool {
            let mut expected = [0u8; HMAC_SHA1_80_AUTHENTICATION_VALUE_LENGTH];

            Self::authentication_value(key, input, &mut expected);

            expected[..] == *authentication_value
        }
    }

    #[derive(Debug, Clone, Copy, Default)]
    pub(crate) struct TestClientDataUnitLength;

    impl ClientDataUnitLength for TestClientDataUnitLength {
        fn client_data_unit_length(&self, _client_service_identifier: u64, buffer: &[u8]) -> Option<usize> {
            buffer.first().map(|length| *length as usize + 1)
        }
    }

    #[derive(Debug, Clone, Copy, Default)]
    pub(crate) struct TestRandomNumberGenerator;

    impl RandomNumberGenerator for TestRandomNumberGenerator {
        fn random(&mut self, _minimum: u64, _maximum: u64) -> u64 {
            INITIAL_SERIAL_NUMBER
        }
    }

    macro_rules! test_engine_state {
        ($engine_state:ident, $outbox:ident) => {
            let mut transmission_blocks = [[0u8; 64]; 2];
            let mut transmission_scopes = [[crate::function::scope_list::Scope::default(); 4]; 2];
            let mut transmission_checkpoints = [[None; 4]; 2];
            let mut transmission_report_serial_numbers = [[None; 4]; 2];
            let mut reception_blocks = [[0u8; 64]; 2];
            let mut reception_scopes = [[crate::function::scope_list::Scope::default(); 4]; 2];
            let mut reception_report_segments = [[None; 4]; 2];
            let mut reception_claims = [[crate::protocol_data_unit::segment::report_segment::reception_claim::ReceptionClaim::new(0, 0); 8]; 2];
            let [transmission_block_0, transmission_block_1] = &mut transmission_blocks;
            let [transmission_scopes_0, transmission_scopes_1] = &mut transmission_scopes;
            let [transmission_checkpoints_0, transmission_checkpoints_1] = &mut transmission_checkpoints;
            let [transmission_report_serial_numbers_0, transmission_report_serial_numbers_1] = &mut transmission_report_serial_numbers;
            let [reception_block_0, reception_block_1] = &mut reception_blocks;
            let [reception_scopes_0, reception_scopes_1] = &mut reception_scopes;
            let [reception_report_segments_0, reception_report_segments_1] = &mut reception_report_segments;
            let [reception_claims_0, reception_claims_1] = &mut reception_claims;
            let mut transmission_sessions = [
                crate::function::transmission_session::transmission_session::TransmissionSession::new(transmission_block_0, transmission_scopes_0, transmission_checkpoints_0, transmission_report_serial_numbers_0),
                crate::function::transmission_session::transmission_session::TransmissionSession::new(transmission_block_1, transmission_scopes_1, transmission_checkpoints_1, transmission_report_serial_numbers_1),
            ];
            let mut reception_sessions = [
                crate::function::reception_session::reception_session::ReceptionSession::new(reception_block_0, reception_scopes_0, reception_report_segments_0, reception_claims_0),
                crate::function::reception_session::reception_session::ReceptionSession::new(reception_block_1, reception_scopes_1, reception_report_segments_1, reception_claims_1),
            ];
            let mut queue = [None; 16];
            let mut remote_engines = [None; 4];
            let mut indications = [None; 16];
            #[allow(unused_mut)]
            let mut $engine_state: crate::function::engine_state::engine_state::EngineState<'_, u16> = crate::function::engine_state::engine_state::EngineState::new(&mut transmission_sessions, &mut reception_sessions, &mut queue, &mut remote_engines);
            #[allow(unused_mut, unused_variables)]
            let mut $outbox = crate::function::IndicationOutbox::new(&mut indications);
        };
    }

    pub(crate) use test_engine_state;

    pub(crate) fn client_service_data(length: usize) -> crate::function::ClientServiceData {
        crate::function::ClientServiceData {
            session_index: 0,
            client_service_identifier: CLIENT_SERVICE_IDENTIFIER,
            length,
        }
    }

    pub(crate) fn transmission_session_state(red_part_length: u64, block_length: u64) -> crate::function::transmission_session::TransmissionSessionState {
        crate::function::transmission_session::TransmissionSessionState {
            session_identifier: crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier::new(LOCAL_ENGINE_IDENTIFIER, 1),
            destination_client_service_identifier: CLIENT_SERVICE_IDENTIFIER,
            destination_ltp_engine_identifier: REMOTE_ENGINE_IDENTIFIER,
            block_length,
            red_part_length,
            next_checkpoint_serial_number: INITIAL_SERIAL_NUMBER + 1,
            data_segment_dequeued: true,
            end_of_block_dequeued: false,
            retransmission_cycles: 0,
            cancellation: None,
        }
    }

    pub(crate) fn reception_session_state() -> crate::function::reception_session::ReceptionSessionState<u16> {
        crate::function::reception_session::ReceptionSessionState {
            session_identifier: crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier::new(REMOTE_ENGINE_IDENTIFIER, 1),
            client_service_identifier: CLIENT_SERVICE_IDENTIFIER,
            underlying_communication_protocols_address: None,
            red_part_length: None,
            block_length: None,
            highest_red_part_offset: None,
            lowest_green_part_offset: None,
            last_primary_reception_report_upper_bound: None,
            next_report_serial_number: INITIAL_SERIAL_NUMBER,
            reception_reports_issued: 0,
            red_part_delivered: false,
            cancellation: None,
        }
    }

    #[test]
    fn expires_at_the_expected_arrival_time() {
        let timer = crate::function::Timer {
            transmission_time: Duration::from_secs(1),
            expected_arrival_time: Duration::from_secs(5),
            suspended: false,
        };

        assert!(!timer.is_expired(Duration::from_secs(4)));
        assert!(timer.is_expired(Duration::from_secs(5)));
        assert_eq!(timer.expiration(), Some(Duration::from_secs(5)));
    }

    #[test]
    fn does_not_expire_while_suspended() {
        let timer = crate::function::Timer {
            transmission_time: Duration::from_secs(1),
            expected_arrival_time: Duration::from_secs(5),
            suspended: true,
        };

        assert!(!timer.is_expired(Duration::from_secs(5)));
        assert_eq!(timer.expiration(), None);
    }
}
