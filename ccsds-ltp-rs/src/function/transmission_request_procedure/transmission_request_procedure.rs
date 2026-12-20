use crate::function::EngineIndication;
use crate::function::IndicationOutbox;
use crate::function::ProcedureError;
use crate::function::RandomNumberGenerator;
use crate::function::SESSION_NUMBER_MAXIMUM;
use crate::function::SESSION_NUMBER_MINIMUM;
use crate::function::engine_state::QueuedSegment;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::initial_serial_number;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::scope_list::Scope;
use crate::function::transmission_session::TransmissionSessionState;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;

/// RFC 5326 - 4.1 Transmission Request
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TransmissionRequestProcedure;

impl TransmissionRequestProcedure {
    /// RFC 5326 - 4.1 Transmission Request
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 4.1 Transmission Request
    pub fn request<Mib: ManagementInformationBase, Random: RandomNumberGenerator, ClientServiceData: AsRef<[u8]>>(
        &self,
        management_information_base: &Mib,
        random_number_generator: &mut Random,
        engine_state: &mut EngineState<'_, Mib::Address>,
        transmission_request: &TransmissionRequest<ClientServiceData>,
        outbox: &mut IndicationOutbox<'_>,
    ) -> Result<SessionIdentifier, ProcedureError> {
        let local_engine_configuration_information = management_information_base.local_engine_configuration_information();
        let block_length = transmission_request.client_service_data_to_send.as_ref().len();
        let red_part_length = transmission_request.length_of_the_red_part_of_the_data;

        if block_length == 0 {
            return Err(ProcedureError::EmptyBlock);
        }

        if !local_engine_configuration_information.implements_green_part_data && red_part_length != block_length {
            return Err(ProcedureError::GreenPartDataNotImplemented);
        }

        let remote_engine_configuration_information = match management_information_base.remote_engine_configuration_information(transmission_request.destination_ltp_engine_identifier) {
            Some(remote_engine_configuration_information) => remote_engine_configuration_information,
            None => return Err(ProcedureError::UnknownRemoteEngine),
        };

        let session_number = engine_state.next_session_number;

        if !(SESSION_NUMBER_MINIMUM..=SESSION_NUMBER_MAXIMUM).contains(&session_number) {
            return Err(ProcedureError::SessionNumbersExhausted);
        }

        let transmission_session_index = match engine_state.transmission_sessions.iter().position(|transmission_session| transmission_session.state.is_none() && transmission_session.block.len() >= block_length) {
            Some(transmission_session_index) => transmission_session_index,
            None => {
                if engine_state.transmission_sessions.iter().any(|transmission_session| transmission_session.state.is_none()) {
                    return Err(ProcedureError::BlockTooLarge);
                }

                return Err(ProcedureError::TransmissionSessionPoolFull);
            },
        };

        let free_queue_entries = engine_state.queue.iter().filter(|queue_entry| queue_entry.is_none()).count();
        let required_queue_entries = usize::from(red_part_length > 0) + usize::from(red_part_length < block_length);

        if free_queue_entries < required_queue_entries {
            return Err(ProcedureError::QueueFull);
        }

        let session_identifier = SessionIdentifier::new(local_engine_configuration_information.local_engine_identifier, session_number);
        let checkpoint_serial_number = initial_serial_number(random_number_generator);
        let block_length = block_length as u64;
        let red_part_length = red_part_length as u64;
        let transmission_session = &mut engine_state.transmission_sessions[transmission_session_index];

        transmission_session.close();
        transmission_session.block[..transmission_request.client_service_data_to_send.as_ref().len()].copy_from_slice(transmission_request.client_service_data_to_send.as_ref());
        transmission_session.state = Some(TransmissionSessionState {
            session_identifier,
            destination_client_service_identifier: transmission_request.destination_client_service_identifier,
            destination_ltp_engine_identifier: transmission_request.destination_ltp_engine_identifier,
            block_length,
            red_part_length,
            next_checkpoint_serial_number: checkpoint_serial_number + u64::from(red_part_length > 0),
            data_segment_dequeued: false,
            end_of_block_dequeued: false,
            retransmission_cycles: 0,
            cancellation: None,
        });
        engine_state.next_session_number = session_number + 1;

        let remote_engine_identifier = Some(transmission_request.destination_ltp_engine_identifier);
        let underlying_communication_protocols_address = remote_engine_configuration_information.underlying_communication_protocols_address;

        if red_part_length > 0 {
            let final_segment_type_code = if red_part_length == block_length {
                SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock
            } else {
                SegmentTypeCode::RedDataCheckpointEndOfRedPart
            };

            if let Err(error) = engine_state.enqueue(
                remote_engine_identifier,
                underlying_communication_protocols_address,
                QueuedSegment::DataSegment {
                    session_number,
                    scope: Scope::new(0, red_part_length),
                    final_segment_type_code,
                    checkpoint_serial_number: Some(checkpoint_serial_number),
                    report_serial_number: Some(0),
                },
            ) {
                return Err(ProcedureError::from(error));
            }
        }

        if red_part_length < block_length
            && let Err(error) = engine_state.enqueue(
                remote_engine_identifier,
                underlying_communication_protocols_address,
                QueuedSegment::DataSegment {
                    session_number,
                    scope: Scope::new(red_part_length, block_length),
                    final_segment_type_code: SegmentTypeCode::GreenDataEndOfBlock,
                    checkpoint_serial_number: None,
                    report_serial_number: None,
                },
            )
        {
            return Err(ProcedureError::from(error));
        }

        if let Err(error) = outbox.push(EngineIndication::TransmissionSessionStart { session_identifier }) {
            return Err(error);
        }

        Ok(session_identifier)
    }
}

#[cfg(test)]
mod test {
    use crate::function::EngineIndication;
    use crate::function::ProcedureError;
    use crate::function::engine_state::QueuedSegment;
    use crate::function::scope_list::Scope;
    use crate::function::test::CLIENT_SERVICE_IDENTIFIER;
    use crate::function::test::INITIAL_SERIAL_NUMBER;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestRandomNumberGenerator;
    use crate::function::test::UNCONFIGURED_ENGINE_IDENTIFIER;
    use crate::function::test::test_engine_state;
    use crate::function::transmission_request_procedure::transmission_request_procedure::TransmissionRequestProcedure;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
    use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;

    #[test]
    fn queues_the_red_part_and_green_part() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let data = [1u8, 2, 3, 4];
        let transmission_request = TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &data, 3).unwrap();

        assert_eq!(
            TransmissionRequestProcedure::new().request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &transmission_request, &mut outbox),
            Ok(SessionIdentifier::new(LOCAL_ENGINE_IDENTIFIER, 1))
        );
        assert_eq!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::DataSegment {
                session_number: 1,
                scope: Scope::new(0, 3),
                final_segment_type_code: SegmentTypeCode::RedDataCheckpointEndOfRedPart,
                checkpoint_serial_number: Some(INITIAL_SERIAL_NUMBER),
                report_serial_number: Some(0),
            }
        );
        assert_eq!(
            engine_state.queue[1].unwrap().queued_segment,
            QueuedSegment::DataSegment {
                session_number: 1,
                scope: Scope::new(3, 4),
                final_segment_type_code: SegmentTypeCode::GreenDataEndOfBlock,
                checkpoint_serial_number: None,
                report_serial_number: None,
            }
        );
        assert_eq!(&engine_state.transmission_sessions[0].block[..4], &data);
        assert_eq!(engine_state.transmission_sessions[0].state.unwrap().next_checkpoint_serial_number, INITIAL_SERIAL_NUMBER + 1);
        assert_eq!(engine_state.next_session_number, 2);
        assert!(outbox.iter().eq([EngineIndication::TransmissionSessionStart {
            session_identifier: SessionIdentifier::new(LOCAL_ENGINE_IDENTIFIER, 1),
        }]));
    }

    #[test]
    fn queues_a_fully_red_block() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let transmission_request = TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &[1, 2], 2).unwrap();

        TransmissionRequestProcedure::new().request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &transmission_request, &mut outbox).unwrap();

        assert!(matches!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::DataSegment {
                final_segment_type_code: SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock,
                ..
            }
        ));
        assert!(engine_state.queue[1].is_none());
    }

    #[test]
    fn rejects_invalid_requests() {
        test_engine_state!(engine_state, outbox);

        let mut management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = TransmissionRequestProcedure::new();
        let large = [0u8; 65];

        assert_eq!(
            procedure.request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &TransmissionRequest::new(1, REMOTE_ENGINE_IDENTIFIER, &[], 0).unwrap(), &mut outbox),
            Err(ProcedureError::EmptyBlock)
        );
        assert_eq!(
            procedure.request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &TransmissionRequest::new(1, UNCONFIGURED_ENGINE_IDENTIFIER, &[1], 1).unwrap(), &mut outbox),
            Err(ProcedureError::UnknownRemoteEngine)
        );
        assert_eq!(
            procedure.request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &TransmissionRequest::new(1, REMOTE_ENGINE_IDENTIFIER, &large, 65).unwrap(), &mut outbox),
            Err(ProcedureError::BlockTooLarge)
        );

        management_information_base.implements_green_part_data = false;

        assert_eq!(
            procedure.request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &TransmissionRequest::new(1, REMOTE_ENGINE_IDENTIFIER, &[1, 2], 1).unwrap(), &mut outbox),
            Err(ProcedureError::GreenPartDataNotImplemented)
        );

        engine_state.next_session_number = 1 << 32;

        assert_eq!(
            procedure.request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &TransmissionRequest::new(1, REMOTE_ENGINE_IDENTIFIER, &[1], 1).unwrap(), &mut outbox),
            Err(ProcedureError::SessionNumbersExhausted)
        );

        engine_state.next_session_number = 1;

        for _ in 0..2 {
            procedure.request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &TransmissionRequest::new(1, REMOTE_ENGINE_IDENTIFIER, &[1], 1).unwrap(), &mut outbox).unwrap();
        }

        assert_eq!(
            procedure.request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &TransmissionRequest::new(1, REMOTE_ENGINE_IDENTIFIER, &[1], 1).unwrap(), &mut outbox),
            Err(ProcedureError::TransmissionSessionPoolFull)
        );
    }
}
