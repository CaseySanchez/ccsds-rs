use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

/// RFC 5326 - 6.18 Stop Cancel Timer
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StopCancelTimerProcedure;

impl StopCancelTimerProcedure {
    /// RFC 5326 - 6.18 Stop Cancel Timer
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.18 Stop Cancel Timer
    pub fn stop_to_block_sender<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, session_identifier: SessionIdentifier) -> bool {
        if session_identifier.session_originator != management_information_base.local_engine_configuration_information().local_engine_identifier {
            return false;
        }

        let transmission_session_index = match engine_state.transmission_session_index(session_identifier.session_number) {
            Some(transmission_session_index) => transmission_session_index,
            None => return false,
        };

        match engine_state.transmission_sessions[transmission_session_index].state {
            Some(state) if state.cancellation.is_some() => {
                engine_state.transmission_sessions[transmission_session_index].close();

                true
            },
            _ => false,
        }
    }

    /// RFC 5326 - 6.18 Stop Cancel Timer
    pub fn stop_to_block_receiver<Address: Copy>(&self, engine_state: &mut EngineState<'_, Address>, session_identifier: SessionIdentifier) -> bool {
        let reception_session_index = match engine_state.reception_session_index(session_identifier) {
            Some(reception_session_index) => reception_session_index,
            None => return false,
        };

        match engine_state.reception_sessions[reception_session_index].state {
            Some(state) if state.cancellation.is_some() => {
                engine_state.reception_sessions[reception_session_index].close();

                true
            },
            _ => false,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::Cancellation;
    use crate::function::stop_cancel_timer_procedure::stop_cancel_timer_procedure::StopCancelTimerProcedure;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::reception_session_state;
    use crate::function::test::test_engine_state;
    use crate::function::test::transmission_session_state;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;

    fn cancellation(segment_type_code: SegmentTypeCode) -> Cancellation {
        Cancellation {
            segment_type_code,
            reason_code: ReasonCode::ClientServiceCanceledSession,
            transmission_count: 1,
            timer: None,
        }
    }

    #[test]
    fn closes_a_canceled_transmission_session() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let mut state = transmission_session_state(40, 40);

        engine_state.transmission_sessions[0].state = Some(state);

        assert!(!StopCancelTimerProcedure::new().stop_to_block_sender(&management_information_base, &mut engine_state, state.session_identifier));
        assert!(engine_state.transmission_sessions[0].state.is_some());

        state.cancellation = Some(cancellation(SegmentTypeCode::CancelSegmentFromBlockSender));
        engine_state.transmission_sessions[0].state = Some(state);

        assert!(StopCancelTimerProcedure::new().stop_to_block_sender(&management_information_base, &mut engine_state, state.session_identifier));
        assert!(engine_state.transmission_sessions[0].state.is_none());
        assert!(outbox.iter().next().is_none());
    }

    #[test]
    fn closes_a_canceled_reception_session() {
        test_engine_state!(engine_state, outbox);

        let mut state = reception_session_state();

        state.cancellation = Some(cancellation(SegmentTypeCode::CancelSegmentFromBlockReceiver));
        engine_state.reception_sessions[0].state = Some(state);

        assert!(StopCancelTimerProcedure::new().stop_to_block_receiver(&mut engine_state, state.session_identifier));
        assert!(engine_state.reception_sessions[0].state.is_none());
        assert!(outbox.iter().next().is_none());
    }
}
