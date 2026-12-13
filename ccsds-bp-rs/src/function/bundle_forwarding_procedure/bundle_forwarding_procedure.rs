use crate::function::AdministrativeRecordRequest;
use crate::function::ProcedureError;
use crate::function::RouteDecision;
use crate::function::Routing;
use crate::function::StatusReportKind;
use crate::function::bundle_protocol_agent_state::BundleState;
use crate::function::bundle_protocol_agent_state::Forwarding;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::copy_stored_bundle;
use crate::function::custody_transfer_requested;
use crate::function::decode_stored_bundle;
use crate::function::generate_administrative_record;
use crate::function::management_information_base::ManagementInformationBase;
use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;

/// RFC 5050 - 5.4 Bundle Forwarding
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForwardingOutcome<Neighbor> {
    Forward { neighbor: Neighbor, unidirectional: bool, custody_transfer_requested: bool },
    Fragment { maximum_bundle_length: usize },
    Contraindicated { reason_code: StatusReportReasonCode, declare_failure: bool },
}

/// RFC 5050 - 5.4 Bundle Forwarding
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BundleForwardingProcedure;

impl BundleForwardingProcedure {
    /// RFC 5050 - 5.4 Bundle Forwarding
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.4 Bundle Forwarding
    pub fn forward<Mib: ManagementInformationBase, Route: Routing>(
        &self,
        management_information_base: &Mib,
        routing: &mut Route,
        state: &mut BundleProtocolAgentState<'_, Route::Neighbor>,
        index: usize,
        now: DelayTolerantNetworkingTime,
    ) -> Result<ForwardingOutcome<Route::Neighbor>, ProcedureError> {
        match state.bundle_state_mut(index) {
            Ok(bundle_state) => {
                bundle_state.retention_constraints.forward_pending = true;
                bundle_state.retention_constraints.dispatch_pending = false;
            },
            Err(error) => return Err(error),
        }

        let bundle_length = state.stored_bundles[index].length;
        let (outcome, forwarding) = {
            let bundle = match decode_stored_bundle(state, index) {
                Ok(bundle) => bundle,
                Err(error) => return Err(error),
            };

            let extended_class_of_service = bundle.extended_class_of_service_block(management_information_base.extended_class_of_service_block_type_code()).unwrap_or_default();

            match routing.route(&bundle, extended_class_of_service.as_ref(), now) {
                RouteDecision::Forward {
                    neighbor,
                    maximum_bundle_length,
                    unidirectional,
                } => match maximum_bundle_length {
                    Some(maximum_bundle_length) if bundle_length > maximum_bundle_length => {
                        let payload_length = match bundle.bundle_payload_block() {
                            Some(bundle_payload_block) => bundle_payload_block.block_type_specific_data.len(),
                            None => 0,
                        };

                        if !bundle.primary_bundle_block.bundle_processing_control_flags.bundle_must_not_be_fragmented() && management_information_base.fragments_bundles() && payload_length > 1 {
                            (ForwardingOutcome::Fragment { maximum_bundle_length }, Forwarding::Pending)
                        } else {
                            let outcome = ForwardingOutcome::Contraindicated {
                                reason_code: StatusReportReasonCode::NoTimelyContactWithNextNodeOnRoute,
                                declare_failure: false,
                            };

                            (outcome, Forwarding::Contraindicated)
                        }
                    },
                    _ => {
                        let outcome = ForwardingOutcome::Forward {
                            neighbor,
                            unidirectional,
                            custody_transfer_requested: custody_transfer_requested(&bundle),
                        };

                        (outcome, Forwarding::Queued { neighbor, unidirectional })
                    },
                },
                RouteDecision::Contraindicated { reason_code, declare_failure } => (ForwardingOutcome::Contraindicated { reason_code, declare_failure }, Forwarding::Contraindicated),
            }
        };

        match state.bundle_state_mut(index) {
            Ok(bundle_state) => bundle_state.forwarding = forwarding,
            Err(error) => return Err(error),
        }

        Ok(outcome)
    }

    /// CCSDS 734.2-B-1 - C3.3 Bundle Forwarding
    pub fn copy<Neighbor: Copy>(&self, state: &mut BundleProtocolAgentState<'_, Neighbor>, index: usize, neighbor: Neighbor) -> Result<usize, ProcedureError> {
        let bundle_state = match state.bundle_state(index) {
            Ok(bundle_state) => *bundle_state,
            Err(error) => return Err(error),
        };

        let unidirectional = match bundle_state.forwarding {
            Forwarding::Queued { unidirectional, .. } => unidirectional,
            _ => return Err(ProcedureError::UnknownBundle),
        };

        let mut copy_bundle_state = BundleState::new(None, bundle_state.reception_number);

        copy_bundle_state.retention_constraints.forward_pending = true;
        copy_bundle_state.forwarding = Forwarding::Queued { neighbor, unidirectional };

        copy_stored_bundle(state, index, copy_bundle_state)
    }

    /// RFC 5050 - 5.4 Bundle Forwarding
    pub fn conclude<Mib: ManagementInformationBase, Neighbor: Copy>(
        &self,
        management_information_base: &Mib,
        state: &mut BundleProtocolAgentState<'_, Neighbor>,
        index: usize,
        now: DelayTolerantNetworkingTime,
    ) -> Result<Option<usize>, ProcedureError> {
        let bundle_state = match state.bundle_state(index) {
            Ok(bundle_state) => *bundle_state,
            Err(error) => return Err(error),
        };

        let unidirectional = match bundle_state.forwarding {
            Forwarding::Queued { unidirectional, .. } => unidirectional,
            _ => return Err(ProcedureError::UnknownBundle),
        };

        let request_reporting_of_bundle_forwarding = match decode_stored_bundle(state, index) {
            Ok(bundle) => bundle.primary_bundle_block.bundle_processing_control_flags.request_reporting_of_bundle_forwarding(),
            Err(error) => return Err(error),
        };

        let mut status_report = None;

        if request_reporting_of_bundle_forwarding {
            let reason_code = if bundle_state.retention_constraints.custody_accepted && unidirectional {
                StatusReportReasonCode::ForwardedOverUnidirectionalLink
            } else {
                StatusReportReasonCode::NoAdditionalInformation
            };

            let administrative_record_request = AdministrativeRecordRequest::BundleStatusReport {
                status_report_kind: StatusReportKind::Forwarding,
                reason_code,
                mandatory: false,
            };

            status_report = match generate_administrative_record(management_information_base, state, index, administrative_record_request, now) {
                Ok(status_report) => status_report,
                Err(error) => return Err(error),
            };
        }

        match state.bundle_state_mut(index) {
            Ok(bundle_state) => {
                bundle_state.retention_constraints.forward_pending = false;
                bundle_state.forwarding = Forwarding::Idle;
            },
            Err(error) => return Err(error),
        }

        state.discard_if_unconstrained(index);

        Ok(status_report)
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::RouteDecision;
    use crate::function::bundle_forwarding_procedure::bundle_forwarding_procedure::BundleForwardingProcedure;
    use crate::function::bundle_forwarding_procedure::bundle_forwarding_procedure::ForwardingOutcome;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::bundle_protocol_agent_state::Forwarding;
    use crate::function::decode_stored_bundle;
    use crate::function::test::CUSTODY_TRANSFER_REQUESTED;
    use crate::function::test::MUST_NOT_BE_FRAGMENTED;
    use crate::function::test::REPORT_FORWARDING;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestRouting;
    use crate::function::test::agent_state;
    use crate::function::test::forward_to;
    use crate::function::test::stored_bundle_count;
    use crate::function::test::time;
    use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
    use crate::protocol_data_unit::administrative_record::administrative_record::AdministrativeRecord;

    fn bundle_state() -> BundleState<u8> {
        let mut bundle_state = BundleState::new(None, 0);

        bundle_state.retention_constraints.dispatch_pending = true;

        bundle_state
    }

    fn limited(maximum_bundle_length: usize) -> TestRouting {
        TestRouting {
            decision: RouteDecision::Forward {
                neighbor: 7,
                maximum_bundle_length: Some(maximum_bundle_length),
                unidirectional: false,
            },
        }
    }

    #[test]
    fn copies_a_queued_bundle_for_another_neighbor() {
        agent_state!(state, 2);
        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, bundle_state()).unwrap();
        let procedure = BundleForwardingProcedure::new();

        assert_eq!(procedure.copy(&mut state, index, 8), Err(ProcedureError::UnknownBundle));

        procedure.forward(&TestManagementInformationBase::new(2), &mut forward_to(7), &mut state, index, time(0)).unwrap();

        let copy_index = procedure.copy(&mut state, index, 8).unwrap();
        let copy_bundle_state = state.bundle_state(copy_index).unwrap();

        assert_ne!(copy_index, index);
        assert!(copy_bundle_state.retention_constraints.forward_pending);
        assert!(!copy_bundle_state.retention_constraints.custody_accepted);
        assert_eq!(copy_bundle_state.local_bundle_identifier, None);
        assert_eq!(copy_bundle_state.forwarding, Forwarding::Queued { neighbor: 8, unidirectional: false });
        assert_eq!(state.stored_bundles[copy_index].bytes(), state.stored_bundles[index].bytes());
        assert_eq!(procedure.copy(&mut state, index, 9), Err(ProcedureError::BundlePoolFull));
    }

    #[test]
    fn queues_a_bundle_for_the_selected_neighbor() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON | CUSTODY_TRANSFER_REQUESTED, b"data").store(&mut state, bundle_state()).unwrap();

        assert_eq!(
            BundleForwardingProcedure::new().forward(&TestManagementInformationBase::new(2), &mut forward_to(7), &mut state, index, time(0)),
            Ok(ForwardingOutcome::Forward {
                neighbor: 7,
                unidirectional: false,
                custody_transfer_requested: true,
            })
        );

        let bundle_state = state.bundle_state(index).unwrap();

        assert!(bundle_state.retention_constraints.forward_pending);
        assert!(!bundle_state.retention_constraints.dispatch_pending);
        assert_eq!(bundle_state.forwarding, Forwarding::Queued { neighbor: 7, unidirectional: false });
    }

    #[test]
    fn reports_a_contraindication() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, bundle_state()).unwrap();
        let mut routing = TestRouting {
            decision: RouteDecision::Contraindicated {
                reason_code: StatusReportReasonCode::NoKnownRouteToDestinationFromHere,
                declare_failure: true,
            },
        };

        assert_eq!(
            BundleForwardingProcedure::new().forward(&TestManagementInformationBase::new(2), &mut routing, &mut state, index, time(0)),
            Ok(ForwardingOutcome::Contraindicated {
                reason_code: StatusReportReasonCode::NoKnownRouteToDestinationFromHere,
                declare_failure: true,
            })
        );
        assert_eq!(state.bundle_state(index).unwrap().forwarding, Forwarding::Contraindicated);
    }

    #[test]
    fn requests_fragmentation_of_a_bundle_too_long_for_the_route() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, bundle_state()).unwrap();

        assert_eq!(
            BundleForwardingProcedure::new().forward(&TestManagementInformationBase::new(2), &mut limited(10), &mut state, index, time(0)),
            Ok(ForwardingOutcome::Fragment { maximum_bundle_length: 10 })
        );
    }

    #[test]
    fn contraindicates_a_bundle_too_long_that_must_not_be_fragmented() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON | MUST_NOT_BE_FRAGMENTED, b"data").store(&mut state, bundle_state()).unwrap();

        assert_eq!(
            BundleForwardingProcedure::new().forward(&TestManagementInformationBase::new(2), &mut limited(10), &mut state, index, time(0)),
            Ok(ForwardingOutcome::Contraindicated {
                reason_code: StatusReportReasonCode::NoTimelyContactWithNextNodeOnRoute,
                declare_failure: false,
            })
        );
    }

    #[test]
    fn concludes_forwarding_with_a_status_report() {
        agent_state!(state, 2);
        let management_information_base = TestManagementInformationBase::new(2);
        let index = TestBundle::new(SINGLETON | REPORT_FORWARDING, b"data").store(&mut state, bundle_state()).unwrap();
        let mut routing = TestRouting {
            decision: RouteDecision::Forward {
                neighbor: 7,
                maximum_bundle_length: None,
                unidirectional: true,
            },
        };

        BundleForwardingProcedure::new().forward(&management_information_base, &mut routing, &mut state, index, time(0)).unwrap();
        state.bundle_state_mut(index).unwrap().retention_constraints.custody_accepted = true;

        let status_report = BundleForwardingProcedure::new().conclude(&management_information_base, &mut state, index, time(5)).unwrap().unwrap();
        let bundle = decode_stored_bundle(&state, status_report).unwrap();

        match AdministrativeRecord::decode(bundle.bundle_payload_block().unwrap().block_type_specific_data).unwrap() {
            AdministrativeRecord::BundleStatusReport(bundle_status_report) => {
                assert_eq!(bundle_status_report.reason_code, StatusReportReasonCode::ForwardedOverUnidirectionalLink);
                assert_eq!(bundle_status_report.time_of_forwarding, Some(time(5)));
            },
            _ => panic!(),
        }

        let bundle_state = state.bundle_state(index).unwrap();

        assert!(!bundle_state.retention_constraints.forward_pending);
        assert_eq!(bundle_state.forwarding, Forwarding::Idle);
    }

    #[test]
    fn discards_a_bundle_without_constraints_after_concluding() {
        agent_state!(state, 1);
        let management_information_base = TestManagementInformationBase::new(2);
        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, bundle_state()).unwrap();

        BundleForwardingProcedure::new().forward(&management_information_base, &mut forward_to(7), &mut state, index, time(0)).unwrap();

        assert_eq!(BundleForwardingProcedure::new().conclude(&management_information_base, &mut state, index, time(5)), Ok(None));
        assert_eq!(stored_bundle_count(&state), 0);
    }

    #[test]
    fn rejects_concluding_a_bundle_not_queued() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, bundle_state()).unwrap();

        assert_eq!(BundleForwardingProcedure::new().conclude(&TestManagementInformationBase::new(2), &mut state, index, time(5)), Err(ProcedureError::UnknownBundle));
    }
}
