use crate::function::engine_state::engine_state::EngineState;

/// RFC 5326 - 6.20 Close Session
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CloseSessionProcedure;

impl CloseSessionProcedure {
    /// RFC 5326 - 6.20 Close Session
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.20 Close Session
    pub fn close_transmission_session<Address: Copy>(&self, engine_state: &mut EngineState<'_, Address>, transmission_session_index: usize) {
        engine_state.transmission_sessions[transmission_session_index].close();
    }

    /// RFC 5326 - 6.20 Close Session
    pub fn close_reception_session<Address: Copy>(&self, engine_state: &mut EngineState<'_, Address>, reception_session_index: usize) {
        engine_state.reception_sessions[reception_session_index].close();
    }
}

#[cfg(test)]
mod test {
    use crate::function::close_session_procedure::close_session_procedure::CloseSessionProcedure;
    use crate::function::test::reception_session_state;
    use crate::function::test::test_engine_state;
    use crate::function::test::transmission_session_state;

    #[test]
    fn deletes_the_session_state_records() {
        test_engine_state!(engine_state, outbox);

        engine_state.transmission_sessions[0].state = Some(transmission_session_state(40, 40));
        engine_state.reception_sessions[0].state = Some(reception_session_state());

        CloseSessionProcedure::new().close_transmission_session(&mut engine_state, 0);
        CloseSessionProcedure::new().close_reception_session(&mut engine_state, 0);

        assert!(engine_state.transmission_sessions[0].state.is_none());
        assert!(engine_state.reception_sessions[0].state.is_none());
        assert!(outbox.iter().next().is_none());
    }
}
