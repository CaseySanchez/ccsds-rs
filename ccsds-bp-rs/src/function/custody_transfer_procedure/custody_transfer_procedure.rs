use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::decode_stored_bundle;
use crate::function::destination_is_singleton;
use crate::function::management_information_base::ManagementInformationBase;

/// RFC 5050 - 5.10 Custody Transfer
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CustodyTransferProcedure;

impl CustodyTransferProcedure {
    /// RFC 5050 - 5.10 Custody Transfer
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.10 Custody Transfer
    pub fn decide<Mib: ManagementInformationBase, Neighbor: Copy>(&self, management_information_base: &Mib, state: &BundleProtocolAgentState<'_, Neighbor>, index: usize) -> Result<bool, ProcedureError> {
        let custody_accepted = match state.bundle_state(index) {
            Ok(bundle_state) => bundle_state.retention_constraints.custody_accepted,
            Err(error) => return Err(error),
        };

        match decode_stored_bundle(state, index) {
            Ok(bundle) => Ok(!custody_accepted && destination_is_singleton(&bundle) && management_information_base.accepts_custody(&bundle)),
            Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::custody_transfer_procedure::custody_transfer_procedure::CustodyTransferProcedure;
    use crate::function::test::CUSTODY_TRANSFER_REQUESTED;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::agent_state;

    #[test]
    fn accepts_custody_of_a_singleton_bundle() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON | CUSTODY_TRANSFER_REQUESTED, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(CustodyTransferProcedure::new().decide(&TestManagementInformationBase::new(2), &state, index), Ok(true));
    }

    #[test]
    fn declines_custody_by_policy() {
        agent_state!(state, 1);
        let management_information_base = TestManagementInformationBase {
            accepts_custody: false,
            ..TestManagementInformationBase::new(2)
        };

        let index = TestBundle::new(SINGLETON | CUSTODY_TRANSFER_REQUESTED, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(CustodyTransferProcedure::new().decide(&management_information_base, &state, index), Ok(false));
    }

    #[test]
    fn declines_custody_of_a_non_singleton_bundle() {
        agent_state!(state, 1);
        let index = TestBundle::new(CUSTODY_TRANSFER_REQUESTED, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(CustodyTransferProcedure::new().decide(&TestManagementInformationBase::new(2), &state, index), Ok(false));
    }

    #[test]
    fn declines_custody_already_accepted() {
        agent_state!(state, 1);
        let mut bundle_state = BundleState::new(None, 0);

        bundle_state.retention_constraints.custody_accepted = true;

        let index = TestBundle::new(SINGLETON | CUSTODY_TRANSFER_REQUESTED, b"data").store(&mut state, bundle_state).unwrap();

        assert_eq!(CustodyTransferProcedure::new().decide(&TestManagementInformationBase::new(2), &state, index), Ok(false));
    }

    #[test]
    fn rejects_an_unknown_bundle() {
        agent_state!(state, 1);

        assert_eq!(CustodyTransferProcedure::new().decide(&TestManagementInformationBase::new(2), &state, 0), Err(ProcedureError::UnknownBundle));
    }
}
