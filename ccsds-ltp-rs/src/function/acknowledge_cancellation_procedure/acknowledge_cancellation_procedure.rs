use crate::function::EngineIndication;
use crate::function::IndicationOutbox;
use crate::function::ProcedureError;
use crate::function::cancel_reception_session;
use crate::function::cancel_transmission_session;
use crate::function::engine_state::QueuedSegment;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::reception_client_service_data;
use crate::function::transmission_client_service_data;
use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

/// RFC 5326 - 6.17 Acknowledge Cancellation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AcknowledgeCancellationProcedure;

impl AcknowledgeCancellationProcedure {
    /// RFC 5326 - 6.17 Acknowledge Cancellation
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.17 Acknowledge Cancellation
    pub fn acknowledge_cancel_segment_from_block_sender<Mib: ManagementInformationBase>(
        &self,
        management_information_base: &Mib,
        engine_state: &mut EngineState<'_, Mib::Address>,
        session_identifier: SessionIdentifier,
        reason_code: ReasonCode,
        outbox: &mut IndicationOutbox<'_>,
    ) -> Result<(), ProcedureError> {
        if let Some(remote_engine_configuration_information) = management_information_base.remote_engine_configuration_information(session_identifier.session_originator)
            && let Err(error) = engine_state.enqueue(
                Some(session_identifier.session_originator),
                remote_engine_configuration_information.underlying_communication_protocols_address,
                QueuedSegment::CancelAcknowledgmentSegment {
                    session_identifier,
                    segment_type_code: SegmentTypeCode::CancelAcknowledgmentSegmentToBlockSender,
                },
            )
        {
            return Err(ProcedureError::from(error));
        }

        let reception_session_index = match engine_state.reception_session_index(session_identifier) {
            Some(reception_session_index) => reception_session_index,
            None => return Ok(()),
        };

        let client_service_data = reception_client_service_data(engine_state, reception_session_index);

        cancel_reception_session(engine_state, reception_session_index);
        engine_state.reception_sessions[reception_session_index].close();

        outbox.push(EngineIndication::ReceptionSessionCancellation { session_identifier, reason_code, client_service_data })
    }

    /// RFC 5326 - 6.17 Acknowledge Cancellation
    pub fn acknowledge_cancel_segment_from_block_receiver<Mib: ManagementInformationBase>(
        &self,
        management_information_base: &Mib,
        engine_state: &mut EngineState<'_, Mib::Address>,
        session_identifier: SessionIdentifier,
        reason_code: ReasonCode,
        underlying_communication_protocols_address: Mib::Address,
        outbox: &mut IndicationOutbox<'_>,
    ) -> Result<(), ProcedureError> {
        let transmission_session_index = if session_identifier.session_originator == management_information_base.local_engine_configuration_information().local_engine_identifier {
            engine_state.transmission_session_index(session_identifier.session_number)
        } else {
            None
        };

        let destination_ltp_engine_identifier = transmission_session_index.and_then(|transmission_session_index| engine_state.transmission_sessions[transmission_session_index].state).map(|state| state.destination_ltp_engine_identifier);

        let (remote_engine_identifier, address) = match destination_ltp_engine_identifier.and_then(|destination_ltp_engine_identifier| management_information_base.remote_engine_configuration_information(destination_ltp_engine_identifier)) {
            Some(remote_engine_configuration_information) => (Some(remote_engine_configuration_information.remote_engine_identifier), remote_engine_configuration_information.underlying_communication_protocols_address),
            None => (None, underlying_communication_protocols_address),
        };

        if let Err(error) = engine_state.enqueue(
            remote_engine_identifier,
            address,
            QueuedSegment::CancelAcknowledgmentSegment {
                session_identifier,
                segment_type_code: SegmentTypeCode::CancelAcknowledgmentSegmentToBlockReceiver,
            },
        ) {
            return Err(ProcedureError::from(error));
        }

        let transmission_session_index = match transmission_session_index {
            Some(transmission_session_index) => transmission_session_index,
            None => return Ok(()),
        };

        let client_service_data = transmission_client_service_data(engine_state, transmission_session_index);

        cancel_transmission_session(engine_state, transmission_session_index);
        engine_state.transmission_sessions[transmission_session_index].close();

        outbox.push(EngineIndication::TransmissionSessionCancellation { session_identifier, reason_code, client_service_data })
    }
}

#[cfg(test)]
mod test {
    use crate::function::EngineIndication;
    use crate::function::acknowledge_cancellation_procedure::acknowledge_cancellation_procedure::AcknowledgeCancellationProcedure;
    use crate::function::engine_state::QueuedSegment;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::UNCONFIGURED_ENGINE_IDENTIFIER;
    use crate::function::test::client_service_data;
    use crate::function::test::reception_session_state;
    use crate::function::test::test_engine_state;
    use crate::function::test::transmission_session_state;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    #[test]
    fn acknowledges_a_cancel_segment_from_block_sender() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let state = reception_session_state();
        let procedure = AcknowledgeCancellationProcedure::new();

        engine_state.reception_sessions[0].state = Some(state);

        assert_eq!(procedure.acknowledge_cancel_segment_from_block_sender(&management_information_base, &mut engine_state, state.session_identifier, ReasonCode::ClientServiceCanceledSession, &mut outbox), Ok(()));
        assert_eq!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::CancelAcknowledgmentSegment {
                session_identifier: state.session_identifier,
                segment_type_code: SegmentTypeCode::CancelAcknowledgmentSegmentToBlockSender,
            }
        );
        assert!(engine_state.reception_sessions[0].state.is_none());
        assert!(outbox.iter().eq([EngineIndication::ReceptionSessionCancellation {
            session_identifier: state.session_identifier,
            reason_code: ReasonCode::ClientServiceCanceledSession,
            client_service_data: client_service_data(0),
        }]));

        outbox.clear();

        assert_eq!(procedure.acknowledge_cancel_segment_from_block_sender(&management_information_base, &mut engine_state, state.session_identifier, ReasonCode::ClientServiceCanceledSession, &mut outbox), Ok(()));
        assert!(engine_state.queue[1].is_some());
        assert!(outbox.iter().next().is_none());
    }

    #[test]
    fn does_not_acknowledge_without_a_transmission_queue_set() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let session_identifier = SessionIdentifier::new(UNCONFIGURED_ENGINE_IDENTIFIER, 1);

        assert_eq!(AcknowledgeCancellationProcedure::new().acknowledge_cancel_segment_from_block_sender(&management_information_base, &mut engine_state, session_identifier, ReasonCode::ClientServiceCanceledSession, &mut outbox), Ok(()));
        assert!(engine_state.queue[0].is_none());
    }

    #[test]
    fn acknowledges_a_cancel_segment_from_block_receiver() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let state = transmission_session_state(40, 40);
        let procedure = AcknowledgeCancellationProcedure::new();

        engine_state.transmission_sessions[0].state = Some(state);

        assert_eq!(procedure.acknowledge_cancel_segment_from_block_receiver(&management_information_base, &mut engine_state, state.session_identifier, ReasonCode::Miscolored, 7, &mut outbox), Ok(()));
        assert_eq!(engine_state.queue[0].unwrap().underlying_communication_protocols_address, 2);
        assert_eq!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::CancelAcknowledgmentSegment {
                session_identifier: state.session_identifier,
                segment_type_code: SegmentTypeCode::CancelAcknowledgmentSegmentToBlockReceiver,
            }
        );
        assert!(engine_state.transmission_sessions[0].state.is_none());
        assert!(outbox.iter().eq([EngineIndication::TransmissionSessionCancellation {
            session_identifier: state.session_identifier,
            reason_code: ReasonCode::Miscolored,
            client_service_data: client_service_data(40),
        }]));

        outbox.clear();

        assert_eq!(procedure.acknowledge_cancel_segment_from_block_receiver(&management_information_base, &mut engine_state, state.session_identifier, ReasonCode::Miscolored, 7, &mut outbox), Ok(()));
        assert_eq!(engine_state.queue[1].unwrap().underlying_communication_protocols_address, 7);
        assert_eq!(engine_state.queue[1].unwrap().remote_engine_identifier, None);
        assert!(outbox.iter().next().is_none());
    }
}
