use crate::function::EngineIndication;
use crate::function::IndicationOutbox;
use crate::function::ProcedureError;
use crate::function::RandomNumberGenerator;
use crate::function::cancel_reception_session_with;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::initial_serial_number;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::queue_cancel_segment_from_block_receiver;
use crate::function::reception_session::ReceptionSessionState;
use crate::function::scope_list::Scope;
use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
use crate::protocol_data_unit::segment::data_segment::data_segment::DataSegment;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

/// RFC 5326 - 8.2 Receiver
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataSegmentReception {
    Discarded,
    Miscolored { reception_session_index: usize },
    GreenPart { reception_session_index: usize },
    RedPart { reception_session_index: usize },
}

/// RFC 5326 - 6 Internal Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DataSegmentReceptionProcedure;

impl DataSegmentReceptionProcedure {
    /// RFC 5326 - 6 Internal Procedures
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6 Internal Procedures
    #[allow(clippy::too_many_arguments)]
    pub fn receive<Mib: ManagementInformationBase, Random: RandomNumberGenerator>(
        &self,
        management_information_base: &Mib,
        random_number_generator: &mut Random,
        engine_state: &mut EngineState<'_, Mib::Address>,
        client_service_identifiers: &[u64],
        segment_type_code: SegmentTypeCode,
        session_identifier: SessionIdentifier,
        data_segment: &DataSegment<'_>,
        underlying_communication_protocols_address: Mib::Address,
        outbox: &mut IndicationOutbox<'_>,
    ) -> Result<DataSegmentReception, ProcedureError> {
        let reception_session_index = match engine_state.reception_session_index(session_identifier) {
            Some(reception_session_index) => reception_session_index,
            None => {
                let client_service_exists = client_service_identifiers.contains(&data_segment.client_service_identifier);
                let implements_green_part_data = management_information_base.local_engine_configuration_information().implements_green_part_data;

                if client_service_exists && segment_type_code.is_green_data() && !implements_green_part_data {
                    return Ok(DataSegmentReception::Discarded);
                }

                let reception_session_index = match engine_state.reception_sessions.iter().position(|reception_session| reception_session.state.is_none()) {
                    Some(reception_session_index) => reception_session_index,
                    None => return Err(ProcedureError::ReceptionSessionPoolFull),
                };

                let reception_session = &mut engine_state.reception_sessions[reception_session_index];

                reception_session.close();
                reception_session.state = Some(ReceptionSessionState {
                    session_identifier,
                    client_service_identifier: data_segment.client_service_identifier,
                    underlying_communication_protocols_address: Some(underlying_communication_protocols_address),
                    red_part_length: None,
                    block_length: None,
                    highest_red_part_offset: None,
                    lowest_green_part_offset: None,
                    last_primary_reception_report_upper_bound: None,
                    next_report_serial_number: initial_serial_number(random_number_generator),
                    reception_reports_issued: 0,
                    red_part_delivered: false,
                    cancellation: None,
                });

                if !client_service_exists {
                    if let Err(error) = queue_cancel_segment_from_block_receiver(management_information_base, engine_state, reception_session_index, ReasonCode::UnreachableClientService) {
                        return Err(error);
                    }

                    return Ok(DataSegmentReception::Discarded);
                }

                if let Err(error) = outbox.push(EngineIndication::ReceptionSessionStart { session_identifier }) {
                    return Err(error);
                }

                reception_session_index
            },
        };

        let state = match engine_state.reception_sessions[reception_session_index].state {
            Some(state) => state,
            None => return Ok(DataSegmentReception::Discarded),
        };

        if state.cancellation.is_some() {
            return Ok(DataSegmentReception::Discarded);
        }

        if segment_type_code.is_green_data() && !management_information_base.local_engine_configuration_information().implements_green_part_data {
            return Ok(DataSegmentReception::Discarded);
        }

        let offset = data_segment.offset;

        let miscolored = if segment_type_code.is_red_data() {
            state.lowest_green_part_offset.is_some_and(|lowest_green_part_offset| offset > lowest_green_part_offset)
        } else {
            state.highest_red_part_offset.is_some_and(|highest_red_part_offset| offset < highest_red_part_offset)
        };

        if miscolored {
            return Ok(DataSegmentReception::Miscolored { reception_session_index });
        }

        let upper_bound = match offset.checked_add(data_segment.length()) {
            Some(upper_bound) => upper_bound,
            None => return Ok(DataSegmentReception::Discarded),
        };

        let reception_session = &mut engine_state.reception_sessions[reception_session_index];

        if segment_type_code.is_green_data() {
            if let Some(state) = reception_session.state.as_mut() {
                state.lowest_green_part_offset = Some(state.lowest_green_part_offset.map_or(offset, |lowest_green_part_offset| lowest_green_part_offset.min(offset)));

                if segment_type_code.is_end_of_block() {
                    state.block_length = Some(upper_bound);
                }
            }

            return Ok(DataSegmentReception::GreenPart { reception_session_index });
        }

        let data_start = offset as usize;
        let data_end = upper_bound as usize;

        let stored = match reception_session.block.get_mut(data_start..data_end) {
            Some(block) => {
                block.copy_from_slice(data_segment.client_service_data);

                reception_session.received_scopes.insert(Scope::new(offset, upper_bound)).is_ok()
            },
            None => false,
        };

        if !stored {
            if let Err(error) = cancel_reception_session_with(management_information_base, engine_state, reception_session_index, ReasonCode::SystemErrorCondition, outbox) {
                return Err(error);
            }

            return Ok(DataSegmentReception::Discarded);
        }

        if let Some(state) = engine_state.reception_sessions[reception_session_index].state.as_mut() {
            state.highest_red_part_offset = Some(state.highest_red_part_offset.map_or(offset, |highest_red_part_offset| highest_red_part_offset.max(offset)));

            if segment_type_code.is_end_of_red_part() {
                state.red_part_length = Some(upper_bound);
            }

            if segment_type_code.is_end_of_block() {
                state.block_length = Some(upper_bound);
            }
        }

        Ok(DataSegmentReception::RedPart { reception_session_index })
    }
}

#[cfg(test)]
mod test {
    use crate::function::EngineIndication;
    use crate::function::ProcedureError;
    use crate::function::data_segment_reception_procedure::data_segment_reception_procedure::DataSegmentReception;
    use crate::function::data_segment_reception_procedure::data_segment_reception_procedure::DataSegmentReceptionProcedure;
    use crate::function::engine_state::QueuedSegment;
    use crate::function::test::CLIENT_SERVICE_IDENTIFIER;
    use crate::function::test::INITIAL_SERIAL_NUMBER;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestRandomNumberGenerator;
    use crate::function::test::UNCONFIGURED_ENGINE_IDENTIFIER;
    use crate::function::test::client_service_data;
    use crate::function::test::test_engine_state;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::data_segment::data_segment::DataSegment;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    const SESSION_IDENTIFIER: SessionIdentifier = SessionIdentifier {
        session_originator: REMOTE_ENGINE_IDENTIFIER,
        session_number: 1,
    };

    #[test]
    fn stores_red_part_data_and_reports_green_part_data() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = DataSegmentReceptionProcedure::new();
        let red = DataSegment::new(CLIENT_SERVICE_IDENTIFIER, 0, Some(5), Some(0), &[1, 2, 3]);
        let green = DataSegment::new(CLIENT_SERVICE_IDENTIFIER, 3, None, None, &[4]);

        assert_eq!(
            procedure.receive(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &[CLIENT_SERVICE_IDENTIFIER], SegmentTypeCode::RedDataCheckpointEndOfRedPart, SESSION_IDENTIFIER, &red, 2, &mut outbox),
            Ok(DataSegmentReception::RedPart { reception_session_index: 0 })
        );
        assert_eq!(
            procedure.receive(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &[CLIENT_SERVICE_IDENTIFIER], SegmentTypeCode::GreenDataEndOfBlock, SESSION_IDENTIFIER, &green, 2, &mut outbox),
            Ok(DataSegmentReception::GreenPart { reception_session_index: 0 })
        );

        let reception_session = &engine_state.reception_sessions[0];
        let state = reception_session.state.unwrap();

        assert_eq!(&reception_session.block[..3], &[1, 2, 3]);
        assert!(reception_session.is_red_part_received());
        assert_eq!(state.red_part_length, Some(3));
        assert_eq!(state.block_length, Some(4));
        assert_eq!(state.next_report_serial_number, INITIAL_SERIAL_NUMBER);
        assert!(outbox.iter().eq([EngineIndication::ReceptionSessionStart { session_identifier: SESSION_IDENTIFIER }]));
    }

    #[test]
    fn detects_miscolored_segments() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = DataSegmentReceptionProcedure::new();

        procedure
            .receive(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &[CLIENT_SERVICE_IDENTIFIER], SegmentTypeCode::GreenData, SESSION_IDENTIFIER, &DataSegment::new(CLIENT_SERVICE_IDENTIFIER, 5, None, None, &[1]), 2, &mut outbox)
            .unwrap();

        assert_eq!(
            procedure.receive(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &[CLIENT_SERVICE_IDENTIFIER], SegmentTypeCode::RedData, SESSION_IDENTIFIER, &DataSegment::new(CLIENT_SERVICE_IDENTIFIER, 6, None, None, &[1]), 2, &mut outbox),
            Ok(DataSegmentReception::Miscolored { reception_session_index: 0 })
        );
    }

    #[test]
    fn cancels_sessions_for_unreachable_client_services() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = DataSegmentReceptionProcedure::new();
        let data_segment = DataSegment::new(7, 0, None, None, &[1]);

        assert_eq!(procedure.receive(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &[CLIENT_SERVICE_IDENTIFIER], SegmentTypeCode::RedData, SESSION_IDENTIFIER, &data_segment, 2, &mut outbox), Ok(DataSegmentReception::Discarded));
        assert_eq!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::CancelSegment {
                session_identifier: SESSION_IDENTIFIER,
                segment_type_code: SegmentTypeCode::CancelSegmentFromBlockReceiver,
                reason_code: ReasonCode::UnreachableClientService,
            }
        );
        assert_eq!(procedure.receive(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &[CLIENT_SERVICE_IDENTIFIER], SegmentTypeCode::RedData, SESSION_IDENTIFIER, &data_segment, 2, &mut outbox), Ok(DataSegmentReception::Discarded));
        assert_eq!(outbox.length, 0);

        let receive_only_session = SessionIdentifier::new(UNCONFIGURED_ENGINE_IDENTIFIER, 1);

        assert_eq!(procedure.receive(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &[CLIENT_SERVICE_IDENTIFIER], SegmentTypeCode::RedData, receive_only_session, &data_segment, 9, &mut outbox), Ok(DataSegmentReception::Discarded));
        assert!(engine_state.reception_session_index(receive_only_session).is_none());
    }

    #[test]
    fn discards_green_part_data_when_green_part_data_is_not_implemented() {
        test_engine_state!(engine_state, outbox);

        let mut management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);

        management_information_base.implements_green_part_data = false;

        assert_eq!(
            DataSegmentReceptionProcedure::new().receive(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &[CLIENT_SERVICE_IDENTIFIER], SegmentTypeCode::GreenData, SESSION_IDENTIFIER, &DataSegment::new(CLIENT_SERVICE_IDENTIFIER, 0, None, None, &[1]), 2, &mut outbox),
            Ok(DataSegmentReception::Discarded)
        );
        assert!(engine_state.reception_sessions[0].state.is_none());
    }

    #[test]
    fn cancels_the_session_when_the_block_buffer_is_too_small() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);

        assert_eq!(
            DataSegmentReceptionProcedure::new().receive(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &[CLIENT_SERVICE_IDENTIFIER], SegmentTypeCode::RedData, SESSION_IDENTIFIER, &DataSegment::new(CLIENT_SERVICE_IDENTIFIER, 64, None, None, &[1]), 2, &mut outbox),
            Ok(DataSegmentReception::Discarded)
        );
        assert!(outbox.iter().any(|indication| indication
            == EngineIndication::ReceptionSessionCancellation {
                session_identifier: SESSION_IDENTIFIER,
                reason_code: ReasonCode::SystemErrorCondition,
                client_service_data: client_service_data(0),
            }));
    }

    #[test]
    fn rejects_a_full_reception_session_pool() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = DataSegmentReceptionProcedure::new();
        let data_segment = DataSegment::new(CLIENT_SERVICE_IDENTIFIER, 0, None, None, &[1]);

        for session_number in 1..=2 {
            procedure.receive(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &[CLIENT_SERVICE_IDENTIFIER], SegmentTypeCode::RedData, SessionIdentifier::new(2, session_number), &data_segment, 2, &mut outbox).unwrap();
        }

        assert_eq!(
            procedure.receive(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &[CLIENT_SERVICE_IDENTIFIER], SegmentTypeCode::RedData, SessionIdentifier::new(2, 3), &data_segment, 2, &mut outbox),
            Err(ProcedureError::ReceptionSessionPoolFull)
        );
    }
}
