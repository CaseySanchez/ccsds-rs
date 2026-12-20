use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::decode_slot;
use crate::function::is_expired;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;

/// RFC 5050 - 5.5 Bundle Expiration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BundleExpirationProcedure;

impl BundleExpirationProcedure {
    /// RFC 5050 - 5.5 Bundle Expiration
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.5 Bundle Expiration
    pub fn expire<Neighbor>(&self, state: &BundleProtocolAgentState<'_, Neighbor>, now: DelayTolerantNetworkingTime) -> Option<usize> {
        (0..state.stored_bundles.len()).find(|index| match decode_slot(state.stored_bundles, *index) {
            Ok(bundle) => is_expired(&bundle, now),
            Err(_) => false,
        })
    }

    /// RFC 5050 - 5.5 Bundle Expiration
    pub fn next_expiration<Neighbor>(&self, state: &BundleProtocolAgentState<'_, Neighbor>) -> Option<u64> {
        (0..state.stored_bundles.len())
            .filter_map(|index| match decode_slot(state.stored_bundles, index) {
                Ok(bundle) => bundle.primary_bundle_block.creation_timestamp.time.saturating_add(bundle.primary_bundle_block.lifetime).checked_add(1),
                Err(_) => None,
            })
            .min()
    }
}

#[cfg(test)]
mod test {
    use crate::function::bundle_expiration_procedure::bundle_expiration_procedure::BundleExpirationProcedure;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::test::TestBundle;
    use crate::function::test::agent_state;
    use crate::function::test::time;

    #[test]
    fn finds_a_bundle_past_its_lifetime() {
        agent_state!(state, 2);
        let index = TestBundle::new(0, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(BundleExpirationProcedure::new().expire(&state, time(1100)), None);
        assert_eq!(BundleExpirationProcedure::new().expire(&state, time(1101)), Some(index));
    }

    #[test]
    fn reports_the_earliest_expiration() {
        agent_state!(state, 2);

        assert_eq!(BundleExpirationProcedure::new().next_expiration(&state), None);

        TestBundle::new(0, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(BundleExpirationProcedure::new().next_expiration(&state), Some(1101));
        assert_eq!(BundleExpirationProcedure::new().expire(&state, time(1101)), Some(0));
    }
}
