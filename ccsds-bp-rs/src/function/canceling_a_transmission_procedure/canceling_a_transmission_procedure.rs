use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::service::bundle_protocol_service::LocalBundleIdentifier;

/// RFC 5050 - 5.15 Canceling a Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CancelingATransmissionProcedure;

impl CancelingATransmissionProcedure {
    /// RFC 5050 - 5.15 Canceling a Transmission
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.15 Canceling a Transmission
    pub fn cancel<Neighbor: Copy>(&self, state: &BundleProtocolAgentState<'_, Neighbor>, local_bundle_identifier: LocalBundleIdentifier) -> Option<usize> {
        state.stored_bundles.iter().position(|stored_bundle| match &stored_bundle.state {
            Some(bundle_state) => bundle_state.local_bundle_identifier == Some(local_bundle_identifier),
            None => false,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::canceling_a_transmission_procedure::canceling_a_transmission_procedure::CancelingATransmissionProcedure;
    use crate::function::test::TestBundle;
    use crate::function::test::agent_state;

    #[test]
    fn finds_the_bundle_created_by_a_transmission() {
        agent_state!(state, 2);
        TestBundle::new(0, b"data").store(&mut state, BundleState::new(Some(1), 0)).unwrap();

        let index = TestBundle::new(0, b"data").store(&mut state, BundleState::new(Some(2), 1)).unwrap();

        assert_eq!(CancelingATransmissionProcedure::new().cancel(&state, 2), Some(index));
    }

    #[test]
    fn finds_nothing_for_a_discarded_bundle() {
        agent_state!(state, 1);

        assert_eq!(CancelingATransmissionProcedure::new().cancel(&state, 2), None);
    }
}
