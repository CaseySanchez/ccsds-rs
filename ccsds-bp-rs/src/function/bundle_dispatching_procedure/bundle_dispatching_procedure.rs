use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::decode_stored_bundle;
use crate::function::destination_is_member;
use crate::function::destination_is_singleton;
use crate::function::management_information_base::ManagementInformationBase;

/// RFC 5050 - 5.3 Bundle Dispatching
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchingOutcome {
    pub deliver: bool,
    pub forward: bool,
}

/// RFC 5050 - 5.3 Bundle Dispatching
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BundleDispatchingProcedure;

impl BundleDispatchingProcedure {
    /// RFC 5050 - 5.3 Bundle Dispatching
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.3 Bundle Dispatching
    pub fn dispatch<Mib: ManagementInformationBase, Neighbor: Copy>(
        &self,
        management_information_base: &Mib,
        state: &mut BundleProtocolAgentState<'_, Neighbor>,
        index: usize,
    ) -> Result<DispatchingOutcome, ProcedureError> {
        let (deliver, singleton) = match decode_stored_bundle(state, index) {
            Ok(bundle) => (destination_is_member(management_information_base, &bundle), destination_is_singleton(&bundle)),
            Err(error) => return Err(error),
        };

        let forward = !(deliver && singleton);

        if !forward {
            match state.bundle_state_mut(index) {
                Ok(bundle_state) => bundle_state.retention_constraints.dispatch_pending = false,
                Err(error) => return Err(error),
            }
        }

        Ok(DispatchingOutcome { deliver, forward })
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_dispatching_procedure::bundle_dispatching_procedure::BundleDispatchingProcedure;
    use crate::function::bundle_dispatching_procedure::bundle_dispatching_procedure::DispatchingOutcome;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::agent_state;

    fn bundle_state() -> BundleState<u8> {
        let mut bundle_state = BundleState::new(None, 0);

        bundle_state.retention_constraints.dispatch_pending = true;

        bundle_state
    }

    #[test]
    fn delivers_a_bundle_for_a_singleton_member_endpoint_without_forwarding() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, bundle_state()).unwrap();

        assert_eq!(BundleDispatchingProcedure::new().dispatch(&TestManagementInformationBase::new(3), &mut state, index), Ok(DispatchingOutcome { deliver: true, forward: false }));
        assert!(!state.bundle_state(index).unwrap().retention_constraints.dispatch_pending);
    }

    #[test]
    fn delivers_and_forwards_a_bundle_for_a_non_singleton_member_endpoint() {
        agent_state!(state, 1);
        let index = TestBundle::new(0, b"data").store(&mut state, bundle_state()).unwrap();

        assert_eq!(BundleDispatchingProcedure::new().dispatch(&TestManagementInformationBase::new(3), &mut state, index), Ok(DispatchingOutcome { deliver: true, forward: true }));
        assert!(state.bundle_state(index).unwrap().retention_constraints.dispatch_pending);
    }

    #[test]
    fn forwards_a_bundle_for_another_node() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, bundle_state()).unwrap();

        assert_eq!(BundleDispatchingProcedure::new().dispatch(&TestManagementInformationBase::new(2), &mut state, index), Ok(DispatchingOutcome { deliver: false, forward: true }));
    }

    #[test]
    fn rejects_an_unknown_bundle() {
        agent_state!(state, 1);

        assert_eq!(BundleDispatchingProcedure::new().dispatch(&TestManagementInformationBase::new(2), &mut state, 0), Err(ProcedureError::UnknownBundle));
    }
}
