use crate::function::AdministrativeRecordRequest;
use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::Forwarding;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::custody_signal_reason_code;
use crate::function::custody_transfer_requested;
use crate::function::decode_stored_bundle;
use crate::function::destination_is_member;
use crate::function::destination_is_singleton;
use crate::function::generate_administrative_record;
use crate::function::management_information_base::ManagementInformationBase;
use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;

/// RFC 5050 - 5.4.2 Forwarding Failed
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForwardingFailedOutcome {
    pub custody_signal: Option<usize>,
    pub delete: bool,
}

/// RFC 5050 - 5.4.2 Forwarding Failed
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ForwardingFailedProcedure;

impl ForwardingFailedProcedure {
    /// RFC 5050 - 5.4.2 Forwarding Failed
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.4.2 Forwarding Failed
    pub fn fail<Mib: ManagementInformationBase, Neighbor: Copy>(
        &self,
        management_information_base: &Mib,
        state: &mut BundleProtocolAgentState<'_, Neighbor>,
        index: usize,
        reason_code: StatusReportReasonCode,
        now: DelayTolerantNetworkingTime,
    ) -> Result<ForwardingFailedOutcome, ProcedureError> {
        let (custody_transfer_requested, singleton, member) = match decode_stored_bundle(state, index) {
            Ok(bundle) => (custody_transfer_requested(&bundle), destination_is_singleton(&bundle), destination_is_member(management_information_base, &bundle)),
            Err(error) => return Err(error),
        };

        let bundle_length = state.stored_bundles[index].length;

        state.managed_information.failed_forwards.add(bundle_length);

        let mut custody_signal = None;

        if custody_transfer_requested && singleton {
            let administrative_record_request = AdministrativeRecordRequest::CustodySignal {
                custody_transfer_succeeded: false,
                reason_code: custody_signal_reason_code(reason_code),
            };

            custody_signal = match generate_administrative_record(management_information_base, state, index, administrative_record_request, now) {
                Ok(custody_signal) => custody_signal,
                Err(error) => return Err(error),
            };
        }

        if member {
            match state.bundle_state_mut(index) {
                Ok(bundle_state) => {
                    bundle_state.retention_constraints.forward_pending = false;
                    bundle_state.forwarding = Forwarding::Idle;
                },
                Err(error) => return Err(error),
            }

            state.discard_if_unconstrained(index);
        }

        Ok(ForwardingFailedOutcome { custody_signal, delete: !member })
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::decode_stored_bundle;
    use crate::function::forwarding_failed_procedure::forwarding_failed_procedure::ForwardingFailedOutcome;
    use crate::function::forwarding_failed_procedure::forwarding_failed_procedure::ForwardingFailedProcedure;
    use crate::function::test::CUSTODY_TRANSFER_REQUESTED;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::agent_state;
    use crate::function::test::endpoint_identifier;
    use crate::function::test::stored_bundle_count;
    use crate::function::test::time;
    use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
    use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
    use crate::protocol_data_unit::administrative_record::administrative_record::AdministrativeRecord;

    fn forward_pending() -> BundleState<u8> {
        let mut bundle_state = BundleState::new(None, 0);

        bundle_state.retention_constraints.forward_pending = true;

        bundle_state
    }

    #[test]
    fn signals_custody_transfer_failure_and_requests_deletion() {
        agent_state!(state, 2);
        let index = TestBundle::new(SINGLETON | CUSTODY_TRANSFER_REQUESTED, b"data").store(&mut state, forward_pending()).unwrap();

        let outcome = ForwardingFailedProcedure::new().fail(&TestManagementInformationBase::new(2), &mut state, index, StatusReportReasonCode::NoKnownRouteToDestinationFromHere, time(5)).unwrap();

        assert!(outcome.delete);

        let bundle = decode_stored_bundle(&state, outcome.custody_signal.unwrap()).unwrap();

        assert_eq!(bundle.primary_bundle_block.destination_endpoint_identifier(), Ok(endpoint_identifier(b"ipn:1.0")));

        match AdministrativeRecord::decode(bundle.bundle_payload_block().unwrap().block_type_specific_data).unwrap() {
            AdministrativeRecord::CustodySignal(custody_signal) => {
                assert!(!custody_signal.custody_transfer_succeeded);
                assert_eq!(custody_signal.reason_code, CustodySignalReasonCode::NoKnownRouteToDestinationFromHere);
            },
            _ => panic!(),
        }

        assert_eq!(state.managed_information.failed_forwards.bundles, 1);
    }

    #[test]
    fn removes_forward_pending_for_a_member_destination() {
        agent_state!(state, 1);
        let index = TestBundle::new(0, b"data").store(&mut state, forward_pending()).unwrap();

        assert_eq!(
            ForwardingFailedProcedure::new().fail(&TestManagementInformationBase::new(3), &mut state, index, StatusReportReasonCode::NoKnownRouteToDestinationFromHere, time(5)),
            Ok(ForwardingFailedOutcome { custody_signal: None, delete: false })
        );
        assert_eq!(stored_bundle_count(&state), 0);
    }

    #[test]
    fn rejects_an_unknown_bundle() {
        agent_state!(state, 1);

        assert_eq!(
            ForwardingFailedProcedure::new().fail(&TestManagementInformationBase::new(3), &mut state, 0, StatusReportReasonCode::NoKnownRouteToDestinationFromHere, time(5)),
            Err(ProcedureError::UnknownBundle)
        );
    }
}
