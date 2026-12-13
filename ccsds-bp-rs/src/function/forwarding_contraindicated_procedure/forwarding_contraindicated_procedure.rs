use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::Forwarding;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::custody_transfer_requested;
use crate::function::decode_stored_bundle;

/// RFC 5050 - 5.4.1 Forwarding Contraindicated
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForwardingContraindicatedOutcome {
    ForwardingFailed,
    Waiting { custody_transfer_requested: bool },
}

/// RFC 5050 - 5.4.1 Forwarding Contraindicated
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ForwardingContraindicatedProcedure;

impl ForwardingContraindicatedProcedure {
    /// RFC 5050 - 5.4.1 Forwarding Contraindicated
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.4.1 Forwarding Contraindicated
    pub fn contraindicate<Neighbor: Copy>(&self, state: &mut BundleProtocolAgentState<'_, Neighbor>, index: usize, declare_failure: bool) -> Result<ForwardingContraindicatedOutcome, ProcedureError> {
        if declare_failure {
            return Ok(ForwardingContraindicatedOutcome::ForwardingFailed);
        }

        let custody_transfer_requested = match decode_stored_bundle(state, index) {
            Ok(bundle) => custody_transfer_requested(&bundle),
            Err(error) => return Err(error),
        };

        match state.bundle_state_mut(index) {
            Ok(bundle_state) => bundle_state.forwarding = Forwarding::Contraindicated,
            Err(error) => return Err(error),
        }

        Ok(ForwardingContraindicatedOutcome::Waiting { custody_transfer_requested })
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::bundle_protocol_agent_state::Forwarding;
    use crate::function::forwarding_contraindicated_procedure::forwarding_contraindicated_procedure::ForwardingContraindicatedOutcome;
    use crate::function::forwarding_contraindicated_procedure::forwarding_contraindicated_procedure::ForwardingContraindicatedProcedure;
    use crate::function::test::CUSTODY_TRANSFER_REQUESTED;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::function::test::agent_state;

    #[test]
    fn declares_forwarding_failure() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(ForwardingContraindicatedProcedure::new().contraindicate(&mut state, index, true), Ok(ForwardingContraindicatedOutcome::ForwardingFailed));
    }

    #[test]
    fn waits_for_forwarding_to_cease_to_be_contraindicated() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON | CUSTODY_TRANSFER_REQUESTED, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(
            ForwardingContraindicatedProcedure::new().contraindicate(&mut state, index, false),
            Ok(ForwardingContraindicatedOutcome::Waiting { custody_transfer_requested: true })
        );
        assert_eq!(state.bundle_state(index).unwrap().forwarding, Forwarding::Contraindicated);
    }

    #[test]
    fn rejects_an_unknown_bundle() {
        agent_state!(state, 1);

        assert_eq!(ForwardingContraindicatedProcedure::new().contraindicate(&mut state, 0, false), Err(ProcedureError::UnknownBundle));
    }
}
