use crate::function::ProcedureError;
use crate::function::engine_state::QueuedSegment;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;

/// RFC 5326 - 6.16 Retransmit Cancellation Segment
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetransmitCancellationSegmentProcedure;

impl RetransmitCancellationSegmentProcedure {
    /// RFC 5326 - 6.16 Retransmit Cancellation Segment
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.16 Retransmit Cancellation Segment
    pub fn retransmit_from_block_sender<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, transmission_session_index: usize) -> Result<(), ProcedureError> {
        let state = match engine_state.transmission_sessions[transmission_session_index].state {
            Some(state) => state,
            None => return Err(ProcedureError::UnknownSession),
        };

        let cancellation = match state.cancellation {
            Some(cancellation) => cancellation,
            None => return Err(ProcedureError::UnknownSession),
        };

        let cancellation_segment_retransmission_limit = management_information_base.local_engine_configuration_information().cancellation_segment_retransmission_limit;
        let remote_engine_configuration_information = management_information_base.remote_engine_configuration_information(state.destination_ltp_engine_identifier);

        if cancellation.transmission_count > cancellation_segment_retransmission_limit || remote_engine_configuration_information.is_none() {
            engine_state.transmission_sessions[transmission_session_index].close();

            return Ok(());
        }

        if let Some(remote_engine_configuration_information) = remote_engine_configuration_information
            && let Err(error) = engine_state.enqueue(
                Some(state.destination_ltp_engine_identifier),
                remote_engine_configuration_information.underlying_communication_protocols_address,
                QueuedSegment::CancelSegment {
                    session_identifier: state.session_identifier,
                    segment_type_code: cancellation.segment_type_code,
                    reason_code: cancellation.reason_code,
                },
            )
        {
            return Err(ProcedureError::from(error));
        }

        if let Some(state) = engine_state.transmission_sessions[transmission_session_index].state.as_mut()
            && let Some(cancellation) = state.cancellation.as_mut()
        {
            cancellation.transmission_count += 1;
            cancellation.timer = None;
        }

        Ok(())
    }

    /// RFC 5326 - 6.16 Retransmit Cancellation Segment
    pub fn retransmit_from_block_receiver<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, reception_session_index: usize) -> Result<(), ProcedureError> {
        let state = match engine_state.reception_sessions[reception_session_index].state {
            Some(state) => state,
            None => return Err(ProcedureError::UnknownSession),
        };

        let cancellation = match state.cancellation {
            Some(cancellation) => cancellation,
            None => return Err(ProcedureError::UnknownSession),
        };

        let remote_engine_identifier = state.session_identifier.session_originator;
        let cancellation_segment_retransmission_limit = management_information_base.local_engine_configuration_information().cancellation_segment_retransmission_limit;
        let remote_engine_configuration_information = management_information_base.remote_engine_configuration_information(remote_engine_identifier);

        if cancellation.transmission_count > cancellation_segment_retransmission_limit || remote_engine_configuration_information.is_none() {
            engine_state.reception_sessions[reception_session_index].close();

            return Ok(());
        }

        if let Some(remote_engine_configuration_information) = remote_engine_configuration_information
            && let Err(error) = engine_state.enqueue(
                Some(remote_engine_identifier),
                remote_engine_configuration_information.underlying_communication_protocols_address,
                QueuedSegment::CancelSegment {
                    session_identifier: state.session_identifier,
                    segment_type_code: cancellation.segment_type_code,
                    reason_code: cancellation.reason_code,
                },
            )
        {
            return Err(ProcedureError::from(error));
        }

        if let Some(state) = engine_state.reception_sessions[reception_session_index].state.as_mut()
            && let Some(cancellation) = state.cancellation.as_mut()
        {
            cancellation.transmission_count += 1;
            cancellation.timer = None;
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::Cancellation;
    use crate::function::engine_state::QueuedSegment;
    use crate::function::retransmit_cancellation_segment_procedure::retransmit_cancellation_segment_procedure::RetransmitCancellationSegmentProcedure;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::reception_session_state;
    use crate::function::test::test_engine_state;
    use crate::function::test::transmission_session_state;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;

    fn cancellation(segment_type_code: SegmentTypeCode, transmission_count: u64) -> Cancellation {
        Cancellation {
            segment_type_code,
            reason_code: ReasonCode::ClientServiceCanceledSession,
            transmission_count,
            timer: None,
        }
    }

    #[test]
    fn requeues_the_cancel_segment_from_block_sender() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let mut state = transmission_session_state(40, 40);

        state.cancellation = Some(cancellation(SegmentTypeCode::CancelSegmentFromBlockSender, 1));
        engine_state.transmission_sessions[0].state = Some(state);

        assert_eq!(RetransmitCancellationSegmentProcedure::new().retransmit_from_block_sender(&management_information_base, &mut engine_state, 0), Ok(()));
        assert_eq!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::CancelSegment {
                session_identifier: state.session_identifier,
                segment_type_code: SegmentTypeCode::CancelSegmentFromBlockSender,
                reason_code: ReasonCode::ClientServiceCanceledSession,
            }
        );
        assert_eq!(engine_state.transmission_sessions[0].state.unwrap().cancellation.unwrap().transmission_count, 2);
        assert!(outbox.iter().next().is_none());
    }

    #[test]
    fn closes_the_transmission_session_when_the_limit_is_exceeded() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let mut state = transmission_session_state(40, 40);

        state.cancellation = Some(cancellation(SegmentTypeCode::CancelSegmentFromBlockSender, 3));
        engine_state.transmission_sessions[0].state = Some(state);

        assert_eq!(RetransmitCancellationSegmentProcedure::new().retransmit_from_block_sender(&management_information_base, &mut engine_state, 0), Ok(()));
        assert!(engine_state.queue[0].is_none());
        assert!(engine_state.transmission_sessions[0].state.is_none());
        assert!(outbox.iter().next().is_none());
    }

    #[test]
    fn requeues_the_cancel_segment_from_block_receiver() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let mut state = reception_session_state();

        state.cancellation = Some(cancellation(SegmentTypeCode::CancelSegmentFromBlockReceiver, 2));
        engine_state.reception_sessions[0].state = Some(state);

        assert_eq!(RetransmitCancellationSegmentProcedure::new().retransmit_from_block_receiver(&management_information_base, &mut engine_state, 0), Ok(()));
        assert!(engine_state.queue[0].is_some());
        assert_eq!(engine_state.reception_sessions[0].state.unwrap().cancellation.unwrap().transmission_count, 3);
        assert!(outbox.iter().next().is_none());
    }

    #[test]
    fn closes_the_reception_session_when_the_limit_is_exceeded() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let mut state = reception_session_state();

        state.cancellation = Some(cancellation(SegmentTypeCode::CancelSegmentFromBlockReceiver, 3));
        engine_state.reception_sessions[0].state = Some(state);

        assert_eq!(RetransmitCancellationSegmentProcedure::new().retransmit_from_block_receiver(&management_information_base, &mut engine_state, 0), Ok(()));
        assert!(engine_state.reception_sessions[0].state.is_none());
        assert!(outbox.iter().next().is_none());
    }
}
