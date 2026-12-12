use crate::function::IndicationOutbox;
use crate::function::ProcedureError;
use crate::function::cancel_reception_session_with;
use crate::function::cancel_transmission_session_with;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;

/// RFC 5326 - 6.22 Handling System Error Conditions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HandlingSystemErrorConditionsProcedure;

impl HandlingSystemErrorConditionsProcedure {
    /// RFC 5326 - 6.22 Handling System Error Conditions
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.22 Handling System Error Conditions
    pub fn handle_transmission_session<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, transmission_session_index: usize, outbox: &mut IndicationOutbox<'_>) -> Result<(), ProcedureError> {
        cancel_transmission_session_with(management_information_base, engine_state, transmission_session_index, ReasonCode::SystemErrorCondition, outbox)
    }

    /// RFC 5326 - 6.22 Handling System Error Conditions
    pub fn handle_reception_session<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, reception_session_index: usize, outbox: &mut IndicationOutbox<'_>) -> Result<(), ProcedureError> {
        cancel_reception_session_with(management_information_base, engine_state, reception_session_index, ReasonCode::SystemErrorCondition, outbox)
    }
}

#[cfg(test)]
mod test {
    use crate::function::EngineIndication;
    use crate::function::engine_state::QueuedSegment;
    use crate::function::handling_system_error_conditions_procedure::handling_system_error_conditions_procedure::HandlingSystemErrorConditionsProcedure;
    use crate::function::test::client_service_data;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::reception_session_state;
    use crate::function::test::test_engine_state;
    use crate::function::test::transmission_session_state;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;

    #[test]
    fn queues_a_cancel_segment_from_block_sender() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let state = transmission_session_state(40, 40);

        engine_state.transmission_sessions[0].state = Some(state);

        assert_eq!(HandlingSystemErrorConditionsProcedure::new().handle_transmission_session(&management_information_base, &mut engine_state, 0, &mut outbox), Ok(()));
        assert_eq!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::CancelSegment {
                session_identifier: state.session_identifier,
                segment_type_code: SegmentTypeCode::CancelSegmentFromBlockSender,
                reason_code: ReasonCode::SystemErrorCondition,
            }
        );
        assert!(outbox.iter().eq([EngineIndication::TransmissionSessionCancellation {
            session_identifier: state.session_identifier,
            reason_code: ReasonCode::SystemErrorCondition,
            client_service_data: client_service_data(40),
        }]));
    }

    #[test]
    fn queues_a_cancel_segment_from_block_receiver() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let state = reception_session_state();

        engine_state.reception_sessions[0].state = Some(state);

        assert_eq!(HandlingSystemErrorConditionsProcedure::new().handle_reception_session(&management_information_base, &mut engine_state, 0, &mut outbox), Ok(()));
        assert_eq!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::CancelSegment {
                session_identifier: state.session_identifier,
                segment_type_code: SegmentTypeCode::CancelSegmentFromBlockReceiver,
                reason_code: ReasonCode::SystemErrorCondition,
            }
        );
        assert!(outbox.iter().eq([EngineIndication::ReceptionSessionCancellation {
            session_identifier: state.session_identifier,
            reason_code: ReasonCode::SystemErrorCondition,
            client_service_data: client_service_data(0),
        }]));
    }
}
