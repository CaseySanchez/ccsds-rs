use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::release_custody;

/// RFC 5050 - 5.10.2 Custody Release
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CustodyReleaseProcedure;

impl CustodyReleaseProcedure {
    /// RFC 5050 - 5.10.2 Custody Release
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.10.2 Custody Release
    pub fn release<Neighbor: Copy>(&self, state: &mut BundleProtocolAgentState<'_, Neighbor>, index: usize) -> Result<(), ProcedureError> {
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
    use crate::function::custody_release_procedure::custody_release_procedure::CustodyReleaseProcedure;
    use crate::function::test::TestBundle;
    use crate::function::test::agent_state;
    use crate::function::test::stored_bundle_count;

    #[test]
    fn releases_custody_and_destroys_the_timer() {
        agent_state!(state, 1);
        let mut bundle_state = BundleState::new(None, 0);

        bundle_state.retention_constraints.custody_accepted = true;
        bundle_state.retention_constraints.forward_pending = true;
        bundle_state.custody_transfer_timer = Some(10);

        let index = TestBundle::new(0, b"data").store(&mut state, bundle_state).unwrap();

        CustodyReleaseProcedure::new().release(&mut state, index).unwrap();

        let bundle_state = state.bundle_state(index).unwrap();

        assert!(!bundle_state.retention_constraints.custody_accepted);
        assert_eq!(bundle_state.custody_transfer_timer, None);
    }

    #[test]
    fn discards_a_bundle_without_constraints() {
        agent_state!(state, 1);
        let mut bundle_state = BundleState::new(None, 0);

        bundle_state.retention_constraints.custody_accepted = true;

        let index = TestBundle::new(0, b"data").store(&mut state, bundle_state).unwrap();

        CustodyReleaseProcedure::new().release(&mut state, index).unwrap();

        assert_eq!(stored_bundle_count(&state), 0);
    }

    #[test]
    fn rejects_an_unknown_bundle() {
        agent_state!(state, 1);

        assert_eq!(CustodyReleaseProcedure::new().release(&mut state, 0), Err(ProcedureError::UnknownBundle));
    }
}
