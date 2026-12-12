use crate::function::ProcedureError;
use crate::function::cancel_reception_session;
use crate::function::cancel_transmission_session;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::queue_cancel_segment_from_block_receiver;
use crate::function::queue_cancel_segment_from_block_sender;
use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
use crate::service::licklider_transmission_protocol_service::cancel_reception_request::CancelReceptionRequest;
use crate::service::licklider_transmission_protocol_service::cancel_transmission_request::CancelTransmissionRequest;

/// RFC 5326 - 4.2 Cancellation Request
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CancellationRequestProcedure;

impl CancellationRequestProcedure {
    /// RFC 5326 - 4.2 Cancellation Request
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 4.2 Cancellation Request
    pub fn cancel_transmission<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, cancel_transmission_request: &CancelTransmissionRequest) -> Result<(), ProcedureError> {
        let session_identifier = cancel_transmission_request.session_identifier;

        if session_identifier.session_originator != management_information_base.local_engine_configuration_information().local_engine_identifier {
            return Err(ProcedureError::UnknownSession);
        }

        let transmission_session_index = match engine_state.transmission_session_index(session_identifier.session_number) {
            Some(transmission_session_index) => transmission_session_index,
            None => return Err(ProcedureError::UnknownSession),
        };

        let state = match engine_state.transmission_sessions[transmission_session_index].state {
            Some(state) => state,
            None => return Err(ProcedureError::UnknownSession),
        };

        cancel_transmission_session(engine_state, transmission_session_index);

        if !state.data_segment_dequeued {
            engine_state.transmission_sessions[transmission_session_index].close();

            return Ok(());
        }

        queue_cancel_segment_from_block_sender(management_information_base, engine_state, transmission_session_index, ReasonCode::ClientServiceCanceledSession)
    }

    /// RFC 5326 - 4.2 Cancellation Request
    pub fn cancel_reception<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, cancel_reception_request: &CancelReceptionRequest) -> Result<(), ProcedureError> {
        let reception_session_index = match engine_state.reception_session_index(cancel_reception_request.session_identifier) {
            Some(reception_session_index) => reception_session_index,
            None => return Err(ProcedureError::UnknownSession),
        };

        cancel_reception_session(engine_state, reception_session_index);

        queue_cancel_segment_from_block_receiver(management_information_base, engine_state, reception_session_index, ReasonCode::ClientServiceCanceledSession)
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::cancellation_request_procedure::cancellation_request_procedure::CancellationRequestProcedure;
    use crate::function::engine_state::QueuedSegment;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::UNCONFIGURED_ENGINE_IDENTIFIER;
    use crate::function::test::reception_session_state;
    use crate::function::test::test_engine_state;
    use crate::function::test::transmission_session_state;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
    use crate::service::licklider_transmission_protocol_service::cancel_reception_request::CancelReceptionRequest;
    use crate::service::licklider_transmission_protocol_service::cancel_transmission_request::CancelTransmissionRequest;

    #[test]
    fn closes_a_transmission_session_with_nothing_dequeued() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let mut state = transmission_session_state(40, 40);

        state.data_segment_dequeued = false;
        engine_state.transmission_sessions[0].state = Some(state);

        assert_eq!(CancellationRequestProcedure::new().cancel_transmission(&management_information_base, &mut engine_state, &CancelTransmissionRequest::new(state.session_identifier)), Ok(()));
        assert!(engine_state.transmission_sessions[0].state.is_none());
        assert!(engine_state.queue[0].is_none());
        assert!(outbox.iter().next().is_none());
    }

    #[test]
    fn queues_a_cancel_segment_from_block_sender() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let state = transmission_session_state(40, 40);

        engine_state.transmission_sessions[0].state = Some(state);

        assert_eq!(CancellationRequestProcedure::new().cancel_transmission(&management_information_base, &mut engine_state, &CancelTransmissionRequest::new(state.session_identifier)), Ok(()));
        assert_eq!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::CancelSegment {
                session_identifier: state.session_identifier,
                segment_type_code: SegmentTypeCode::CancelSegmentFromBlockSender,
                reason_code: ReasonCode::ClientServiceCanceledSession,
            }
        );
        assert!(engine_state.transmission_sessions[0].state.unwrap().cancellation.is_some());
    }

    #[test]
    fn rejects_unknown_sessions() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = CancellationRequestProcedure::new();

        assert_eq!(procedure.cancel_transmission(&management_information_base, &mut engine_state, &CancelTransmissionRequest::new(SessionIdentifier::new(LOCAL_ENGINE_IDENTIFIER, 5))), Err(ProcedureError::UnknownSession));
        assert_eq!(procedure.cancel_reception(&management_information_base, &mut engine_state, &CancelReceptionRequest::new(SessionIdentifier::new(UNCONFIGURED_ENGINE_IDENTIFIER, 5))), Err(ProcedureError::UnknownSession));
    }

    #[test]
    fn queues_a_cancel_segment_from_block_receiver() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let state = reception_session_state();

        engine_state.reception_sessions[0].state = Some(state);

        assert_eq!(CancellationRequestProcedure::new().cancel_reception(&management_information_base, &mut engine_state, &CancelReceptionRequest::new(state.session_identifier)), Ok(()));
        assert_eq!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::CancelSegment {
                session_identifier: state.session_identifier,
                segment_type_code: SegmentTypeCode::CancelSegmentFromBlockReceiver,
                reason_code: ReasonCode::ClientServiceCanceledSession,
            }
        );
    }

    #[test]
    fn closes_a_reception_session_without_a_transmission_queue_set() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let mut state = reception_session_state();

        state.session_identifier = SessionIdentifier::new(UNCONFIGURED_ENGINE_IDENTIFIER, 1);
        engine_state.reception_sessions[0].state = Some(state);

        assert_eq!(CancellationRequestProcedure::new().cancel_reception(&management_information_base, &mut engine_state, &CancelReceptionRequest::new(state.session_identifier)), Ok(()));
        assert!(engine_state.reception_sessions[0].state.is_none());
        assert!(engine_state.queue[0].is_none());
    }
}
