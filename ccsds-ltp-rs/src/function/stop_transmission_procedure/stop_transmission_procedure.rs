use crate::function::ProcedureError;
use crate::function::engine_state::engine_state::EngineState;

/// RFC 5326 - 6.4 Stop Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StopTransmissionProcedure;

impl StopTransmissionProcedure {
    /// RFC 5326 - 6.4 Stop Transmission
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.4 Stop Transmission
    pub fn stop<Address: Copy>(&self, engine_state: &mut EngineState<'_, Address>, remote_engine_identifier: u64) -> Result<(), ProcedureError> {
        let mut remote_engine_state = engine_state.remote_engine_state(remote_engine_identifier);

        remote_engine_state.transmission_started = false;

        match engine_state.set_remote_engine_state(remote_engine_state) {
            Ok(()) => Ok(()),
            Err(error) => Err(ProcedureError::from(error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::engine_state::engine_state::EngineState;
    use crate::function::stop_transmission_procedure::stop_transmission_procedure::StopTransmissionProcedure;

    #[test]
    fn stops_transmission_to_the_remote_engine() {
        let mut remote_engines = [None; 1];
        let mut engine_state: EngineState<'_, u16> = EngineState::new(&mut [], &mut [], &mut [], &mut remote_engines);

        assert_eq!(StopTransmissionProcedure::new().stop(&mut engine_state, 2), Ok(()));
        assert!(!engine_state.remote_engine_state(2).transmission_started);
    }
}
