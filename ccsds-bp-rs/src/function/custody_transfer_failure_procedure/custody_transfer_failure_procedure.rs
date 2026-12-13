use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::Forwarding;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::decode_stored_bundle;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::release_custody;
use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;

/// RFC 5050 - 5.12 Custody Transfer Failure
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustodyTransferFailureOutcome {
    Released,
    Reforward,
}

/// RFC 5050 - 5.12 Custody Transfer Failure
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CustodyTransferFailureProcedure;

impl CustodyTransferFailureProcedure {
    /// RFC 5050 - 5.12 Custody Transfer Failure
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.12 Custody Transfer Failure
    pub fn fail<Mib: ManagementInformationBase, Neighbor: Copy>(
        &self,
        management_information_base: &Mib,
        state: &mut BundleProtocolAgentState<'_, Neighbor>,
        index: usize,
        reason_code: Option<CustodySignalReasonCode>,
    ) -> Result<CustodyTransferFailureOutcome, ProcedureError> {
        let critical = match decode_stored_bundle(state, index) {
            Ok(bundle) => match bundle.extended_class_of_service_block(management_information_base.extended_class_of_service_block_type_code()) {
                Ok(Some(extended_class_of_service)) => extended_class_of_service.critical(),
                _ => false,
            },
            Err(error) => return Err(error),
        };

        let bundle_length = state.stored_bundles[index].length;

        state.managed_information.failed_custody_transfers.add(bundle_length);

        if critical || reason_code == Some(CustodySignalReasonCode::RedundantReception) {
            match state.bundle_state_mut(index) {
                Ok(bundle_state) => release_custody(bundle_state),
                Err(error) => return Err(error),
            }

            state.discard_if_unconstrained(index);

            return Ok(CustodyTransferFailureOutcome::Released);
        }

        match state.bundle_state_mut(index) {
            Ok(bundle_state) => {
                bundle_state.custody_transfer_timer = None;
                bundle_state.forwarding = Forwarding::Pending;
            },
            Err(error) => return Err(error),
        }

        Ok(CustodyTransferFailureOutcome::Reforward)
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::bundle_protocol_agent_state::Forwarding;
    use crate::function::custody_transfer_failure_procedure::custody_transfer_failure_procedure::CustodyTransferFailureOutcome;
    use crate::function::custody_transfer_failure_procedure::custody_transfer_failure_procedure::CustodyTransferFailureProcedure;
    use crate::function::test::TestBundle;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::agent_state;
    use crate::function::test::stored_bundle_count;
    use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;

    fn custodial() -> BundleState<u8> {
        let mut bundle_state = BundleState::new(None, 0);

        bundle_state.retention_constraints.custody_accepted = true;
        bundle_state.custody_transfer_timer = Some(10);

        bundle_state
    }

    #[test]
    fn releases_custody_after_redundant_reception() {
        agent_state!(state, 1);
        let index = TestBundle::new(0, b"data").store(&mut state, custodial()).unwrap();

        assert_eq!(
            CustodyTransferFailureProcedure::new().fail(&TestManagementInformationBase::new(2), &mut state, index, Some(CustodySignalReasonCode::RedundantReception)),
            Ok(CustodyTransferFailureOutcome::Released)
        );
        assert_eq!(stored_bundle_count(&state), 0);
        assert_eq!(state.managed_information.failed_custody_transfers.bundles, 1);
    }

    #[test]
    fn reforwards_after_timer_expiration() {
        agent_state!(state, 1);
        let index = TestBundle::new(0, b"data").store(&mut state, custodial()).unwrap();

        assert_eq!(CustodyTransferFailureProcedure::new().fail(&TestManagementInformationBase::new(2), &mut state, index, None), Ok(CustodyTransferFailureOutcome::Reforward));

        let bundle_state = state.bundle_state(index).unwrap();

        assert!(bundle_state.retention_constraints.custody_accepted);
        assert_eq!(bundle_state.custody_transfer_timer, None);
        assert_eq!(bundle_state.forwarding, Forwarding::Pending);
    }

    #[test]
    fn rejects_an_unknown_bundle() {
        agent_state!(state, 1);

        assert_eq!(CustodyTransferFailureProcedure::new().fail(&TestManagementInformationBase::new(2), &mut state, 0, None), Err(ProcedureError::UnknownBundle));
    }
}
