use crate::function::AdministrativeRecordRequest;
use crate::function::ProcedureError;
use crate::function::StatusReportKind;
use crate::function::bundle_protocol_agent_state::Delivery;
use crate::function::bundle_protocol_agent_state::RetentionConstraints;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::decode_stored_bundle;
use crate::function::destination_is_singleton;
use crate::function::generate_administrative_record;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::release_custody;
use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;

/// RFC 5050 - 5.13 Bundle Deletion
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BundleDeletionProcedure;

impl BundleDeletionProcedure {
    /// RFC 5050 - 5.13 Bundle Deletion
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.13 Bundle Deletion
    pub fn delete<Mib: ManagementInformationBase, Neighbor: Copy>(
        &self,
        management_information_base: &Mib,
        state: &mut BundleProtocolAgentState<'_, Neighbor>,
        index: usize,
        reason_code: StatusReportReasonCode,
        now: DelayTolerantNetworkingTime,
    ) -> Result<Option<usize>, ProcedureError> {
        let custody_accepted = match state.bundle_state(index) {
            Ok(bundle_state) => bundle_state.retention_constraints.custody_accepted,
            Err(error) => return Err(error),
        };

        let (singleton, request_reporting_of_bundle_deletion) = match decode_stored_bundle(state, index) {
            Ok(bundle) => (destination_is_singleton(&bundle), bundle.primary_bundle_block.bundle_processing_control_flags.request_reporting_of_bundle_deletion()),
            Err(error) => return Err(error),
        };

        let mandatory = custody_accepted && singleton;

        if mandatory {
            match state.bundle_state_mut(index) {
                Ok(bundle_state) => release_custody(bundle_state),
                Err(error) => return Err(error),
            }
        }

        let mut status_report = None;

        if mandatory || request_reporting_of_bundle_deletion {
            let administrative_record_request = AdministrativeRecordRequest::BundleStatusReport {
                status_report_kind: StatusReportKind::Deletion,
                reason_code,
                mandatory,
            };

            status_report = match generate_administrative_record(management_information_base, state, index, administrative_record_request, now) {
                Ok(status_report) => status_report,
                Err(error) => return Err(error),
            };
        }

        let bundle_length = state.stored_bundles[index].length;

        match state.bundle_state_mut(index) {
            Ok(bundle_state) => {
                bundle_state.retention_constraints = RetentionConstraints::default();
                bundle_state.custody_transfer_timer = None;

                if bundle_state.delivery == Delivery::Pending || bundle_state.delivery == Delivery::Deferred {
                    bundle_state.delivery = Delivery::Idle;
                }
            },
            Err(error) => return Err(error),
        }

        state.managed_information.record_deletion(reason_code, bundle_length);
        state.discard_if_unconstrained(index);

        Ok(status_report)
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_deletion_procedure::bundle_deletion_procedure::BundleDeletionProcedure;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::bundle_protocol_agent_state::Delivery;
    use crate::function::decode_stored_bundle;
    use crate::function::test::REPORT_DELETION;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::agent_state;
    use crate::function::test::stored_bundle_count;
    use crate::function::test::time;
    use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
    use crate::protocol_data_unit::administrative_record::administrative_record::AdministrativeRecord;

    fn custodial() -> BundleState<u8> {
        let mut bundle_state = BundleState::new(None, 0);

        bundle_state.retention_constraints.custody_accepted = true;
        bundle_state.retention_constraints.forward_pending = true;
        bundle_state.custody_transfer_timer = Some(10);

        bundle_state
    }

    #[test]
    fn reports_the_deletion_of_a_custodial_bundle() {
        agent_state!(state, 2);
        let management_information_base = TestManagementInformationBase {
            generates_status_reports: false,
            ..TestManagementInformationBase::new(2)
        };

        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, custodial()).unwrap();

        let status_report = BundleDeletionProcedure::new().delete(&management_information_base, &mut state, index, StatusReportReasonCode::LifetimeExpired, time(5)).unwrap().unwrap();
        let bundle = decode_stored_bundle(&state, status_report).unwrap();

        match AdministrativeRecord::decode(bundle.bundle_payload_block().unwrap().block_type_specific_data).unwrap() {
            AdministrativeRecord::BundleStatusReport(bundle_status_report) => {
                assert_eq!(bundle_status_report.reason_code, StatusReportReasonCode::LifetimeExpired);
                assert_eq!(bundle_status_report.time_of_deletion, Some(time(5)));
            },
            _ => panic!(),
        }

        assert_eq!(stored_bundle_count(&state), 1);
        assert_eq!(state.managed_information.expired_deletions, 1);
    }

    #[test]
    fn reports_a_requested_deletion() {
        agent_state!(state, 2);
        let index = TestBundle::new(SINGLETON | REPORT_DELETION, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert!(BundleDeletionProcedure::new().delete(&TestManagementInformationBase::new(2), &mut state, index, StatusReportReasonCode::TransmissionCanceled, time(5)).unwrap().is_some());
    }

    #[test]
    fn deletes_without_a_report() {
        agent_state!(state, 2);
        let mut bundle_state = BundleState::new(None, 0);

        bundle_state.delivery = Delivery::Deferred;

        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, bundle_state).unwrap();
        let bundle_length = state.stored_bundles[index].length as u64;

        assert_eq!(BundleDeletionProcedure::new().delete(&TestManagementInformationBase::new(2), &mut state, index, StatusReportReasonCode::DepletedStorage, time(5)), Ok(None));
        assert_eq!(stored_bundle_count(&state), 0);
        assert_eq!(state.managed_information.no_storage_deletions, 1);
        assert_eq!(state.managed_information.bytes_deleted, bundle_length);
    }

    #[test]
    fn rejects_an_unknown_bundle() {
        agent_state!(state, 1);

        assert_eq!(
            BundleDeletionProcedure::new().delete(&TestManagementInformationBase::new(2), &mut state, 0, StatusReportReasonCode::DepletedStorage, time(5)),
            Err(ProcedureError::UnknownBundle)
        );
    }
}
