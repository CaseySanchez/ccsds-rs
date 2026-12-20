use crate::function::IndicationOutbox;
use crate::function::ProcedureError;
use crate::function::cancel_transmission_session_with;
use crate::function::engine_state::QueuedSegment;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;

/// RFC 5326 - 6.7 Retransmit Checkpoint
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetransmitCheckpointProcedure;

impl RetransmitCheckpointProcedure {
    /// RFC 5326 - 6.7 Retransmit Checkpoint
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.7 Retransmit Checkpoint
    pub fn retransmit<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, transmission_session_index: usize, checkpoint_serial_number: u64, outbox: &mut IndicationOutbox<'_>) -> Result<(), ProcedureError> {
        let state = match engine_state.transmission_sessions[transmission_session_index].state {
            Some(state) => state,
            None => return Err(ProcedureError::UnknownSession),
        };

        let checkpoint_index = match engine_state.transmission_sessions[transmission_session_index].checkpoint_index(checkpoint_serial_number) {
            Some(checkpoint_index) => checkpoint_index,
            None => return Err(ProcedureError::UnknownSession),
        };

        let checkpoint_retransmission_limit = management_information_base.local_engine_configuration_information().checkpoint_retransmission_limit;

        let transmission_count = match engine_state.transmission_sessions[transmission_session_index].checkpoints[checkpoint_index] {
            Some(checkpoint) => checkpoint.transmission_count,
            None => return Err(ProcedureError::UnknownSession),
        };

        if transmission_count > checkpoint_retransmission_limit {
            return cancel_transmission_session_with(management_information_base, engine_state, transmission_session_index, ReasonCode::RetransmissionLimitExceeded, outbox);
        }

        let underlying_communication_protocols_address = match management_information_base.remote_engine_configuration_information(state.destination_ltp_engine_identifier) {
            Some(remote_engine_configuration_information) => remote_engine_configuration_information.underlying_communication_protocols_address,
            None => return Err(ProcedureError::UnknownRemoteEngine),
        };

        if let Err(error) = engine_state.enqueue(
            Some(state.destination_ltp_engine_identifier),
            underlying_communication_protocols_address,
            QueuedSegment::CheckpointRetransmission {
                session_number: state.session_identifier.session_number,
                checkpoint_serial_number,
            },
        ) {
            return Err(ProcedureError::from(error));
        }

        if let Some(checkpoint) = engine_state.transmission_sessions[transmission_session_index].checkpoints[checkpoint_index].as_mut() {
            checkpoint.transmission_count += 1;
            checkpoint.timer = None;
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::EngineIndication;
    use crate::function::engine_state::QueuedSegment;
    use crate::function::retransmit_checkpoint_procedure::retransmit_checkpoint_procedure::RetransmitCheckpointProcedure;
    use crate::function::test::INITIAL_SERIAL_NUMBER;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::client_service_data;
    use crate::function::test::test_engine_state;
    use crate::function::test::transmission_session_state;
    use crate::function::transmission_session::Checkpoint;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;

    #[test]
    fn retransmits_the_checkpoint_until_the_limit_is_exceeded() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = RetransmitCheckpointProcedure::new();
        let state = transmission_session_state(4, 4);

        engine_state.transmission_sessions[0].state = Some(state);
        engine_state.transmission_sessions[0].checkpoints[0] = Some(Checkpoint {
            checkpoint_serial_number: INITIAL_SERIAL_NUMBER,
            report_serial_number: 0,
            lower_bound: 0,
            upper_bound: 4,
            segment_type_code: SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock,
            transmission_count: 1,
            timer: None,
        });

        assert_eq!(procedure.retransmit(&management_information_base, &mut engine_state, 0, INITIAL_SERIAL_NUMBER, &mut outbox), Ok(()));
        assert_eq!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::CheckpointRetransmission {
                session_number: 1,
                checkpoint_serial_number: INITIAL_SERIAL_NUMBER,
            }
        );
        assert_eq!(procedure.retransmit(&management_information_base, &mut engine_state, 0, INITIAL_SERIAL_NUMBER, &mut outbox), Ok(()));
        assert_eq!(engine_state.transmission_sessions[0].checkpoints[0].unwrap().transmission_count, 3);
        assert_eq!(procedure.retransmit(&management_information_base, &mut engine_state, 0, INITIAL_SERIAL_NUMBER, &mut outbox), Ok(()));
        assert!(outbox.iter().eq([EngineIndication::TransmissionSessionCancellation {
            session_identifier: state.session_identifier,
            reason_code: ReasonCode::RetransmissionLimitExceeded,
            client_service_data: client_service_data(4),
        }]));
        assert!(engine_state.queue.iter().flatten().all(|queue_entry| matches!(
            queue_entry.queued_segment,
            QueuedSegment::CancelSegment {
                segment_type_code: SegmentTypeCode::CancelSegmentFromBlockSender,
                reason_code: ReasonCode::RetransmissionLimitExceeded,
                ..
            }
        )));
    }
}
