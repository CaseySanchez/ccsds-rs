use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::release_custody;

/// RFC 5050 - 5.11 Custody Transfer Success
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CustodyTransferSuccessProcedure;

impl CustodyTransferSuccessProcedure {
    /// RFC 5050 - 5.11 Custody Transfer Success
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.11 Custody Transfer Success
    pub fn succeed<Neighbor: Copy>(&self, state: &mut BundleProtocolAgentState<'_, Neighbor>, index: usize) -> Result<(), ProcedureError> {
        match state.bundle_state_mut(index) {
            Ok(bundle_state) => release_custody(bundle_state),
            Err(error) => return Err(error),
        }

        state.discard_if_unconstrained(index);

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::custody_transfer_success_procedure::custody_transfer_success_procedure::CustodyTransferSuccessProcedure;
    use crate::function::test::TestBundle;
    use crate::function::test::agent_state;
    use crate::function::test::stored_bundle_count;

    #[test]
    fn releases_custody() {
        agent_state!(state, 1);
        let mut bundle_state = BundleState::new(None, 0);

        bundle_state.retention_constraints.custody_accepted = true;
        bundle_state.custody_transfer_timer = Some(10);

        let index = TestBundle::new(0, b"data").store(&mut state, bundle_state).unwrap();

        CustodyTransferSuccessProcedure::new().succeed(&mut state, index).unwrap();

        assert_eq!(stored_bundle_count(&state), 0);
    }

    #[test]
    fn rejects_an_unknown_bundle() {
        agent_state!(state, 1);

        assert_eq!(CustodyTransferSuccessProcedure::new().succeed(&mut state, 0), Err(ProcedureError::UnknownBundle));
    }
}
