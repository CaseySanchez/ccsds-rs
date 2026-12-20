use crate::function::EngineIndication;
use crate::function::IndicationOutbox;
use crate::function::ProcedureError;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::transmission_client_service_data;

/// RFC 5326 - 6.12 Signify Transmission Completion
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SignifyTransmissionCompletionProcedure;

impl SignifyTransmissionCompletionProcedure {
    /// RFC 5326 - 6.12 Signify Transmission Completion
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 7.7 Initial-Transmission Completion
    pub fn signify_end_of_block_transmission<Address: Copy>(&self, engine_state: &mut EngineState<'_, Address>, transmission_session_index: usize, outbox: &mut IndicationOutbox<'_>) -> Result<(), ProcedureError> {
        let state = match engine_state.transmission_sessions[transmission_session_index].state.as_mut() {
            Some(state) => state,
            None => return Err(ProcedureError::UnknownSession),
        };

        if state.end_of_block_dequeued {
            return Ok(());
        }

        state.end_of_block_dequeued = true;

        let session_identifier = state.session_identifier;

        outbox.push(EngineIndication::InitialTransmissionCompletion {
            session_identifier,
            client_service_data: transmission_client_service_data(engine_state, transmission_session_index),
        })
    }

    /// RFC 5326 - 6.12 Signify Transmission Completion
    pub fn signify<Address: Copy>(&self, engine_state: &mut EngineState<'_, Address>, transmission_session_index: usize, outbox: &mut IndicationOutbox<'_>) -> Result<(), ProcedureError> {
        let transmission_session = &mut engine_state.transmission_sessions[transmission_session_index];

        let state = match transmission_session.state {
            Some(state) => state,
            None => return Ok(()),
        };

        if !state.end_of_block_dequeued || state.cancellation.is_some() || (state.red_part_length > 0 && !transmission_session.is_red_part_received()) {
            return Ok(());
        }

        let client_service_data = transmission_client_service_data(engine_state, transmission_session_index);
        let transmission_session = &mut engine_state.transmission_sessions[transmission_session_index];

        if let Err(error) = outbox.push(EngineIndication::TransmissionSessionCompletion {
            session_identifier: state.session_identifier,
            client_service_data,
        }) {
            return Err(error);
        }

        transmission_session.close();

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::EngineIndication;
    use crate::function::scope_list::Scope;
    use crate::function::signify_transmission_completion_procedure::signify_transmission_completion_procedure::SignifyTransmissionCompletionProcedure;
    use crate::function::test::client_service_data;
    use crate::function::test::test_engine_state;
    use crate::function::test::transmission_session_state;

    #[test]
    fn signifies_completion_once_the_block_is_transmitted_and_the_red_part_received() {
        test_engine_state!(engine_state, outbox);

        let procedure = SignifyTransmissionCompletionProcedure::new();
        let session_identifier = transmission_session_state(4, 6).session_identifier;

        engine_state.transmission_sessions[0].state = Some(transmission_session_state(4, 6));

        assert_eq!(procedure.signify(&mut engine_state, 0, &mut outbox), Ok(()));
        assert_eq!(procedure.signify_end_of_block_transmission(&mut engine_state, 0, &mut outbox), Ok(()));
        assert_eq!(procedure.signify_end_of_block_transmission(&mut engine_state, 0, &mut outbox), Ok(()));
        assert_eq!(procedure.signify(&mut engine_state, 0, &mut outbox), Ok(()));
        assert!(engine_state.transmission_sessions[0].state.is_some());

        engine_state.transmission_sessions[0].claimed_scopes.insert(Scope::new(0, 4)).unwrap();

        assert_eq!(procedure.signify(&mut engine_state, 0, &mut outbox), Ok(()));
        assert!(engine_state.transmission_sessions[0].state.is_none());
        assert!(outbox.iter().eq([EngineIndication::InitialTransmissionCompletion { session_identifier, client_service_data: client_service_data(6) }, EngineIndication::TransmissionSessionCompletion { session_identifier, client_service_data: client_service_data(6) }]));
    }

    #[test]
    fn signifies_completion_of_a_fully_green_block() {
        test_engine_state!(engine_state, outbox);

        let procedure = SignifyTransmissionCompletionProcedure::new();

        engine_state.transmission_sessions[0].state = Some(transmission_session_state(0, 6));
        procedure.signify_end_of_block_transmission(&mut engine_state, 0, &mut outbox).unwrap();
        procedure.signify(&mut engine_state, 0, &mut outbox).unwrap();

        assert!(engine_state.transmission_sessions[0].state.is_none());
        assert_eq!(outbox.length, 2);
    }
}
