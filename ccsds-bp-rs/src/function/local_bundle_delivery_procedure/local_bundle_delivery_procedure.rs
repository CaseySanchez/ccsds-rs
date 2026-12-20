use crate::function::AdministrativeRecordRequest;
use crate::function::ProcedureError;
use crate::function::StatusReportKind;
use crate::function::bundle_protocol_agent_state::Delivery;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::custody_transfer_requested;
use crate::function::decode_slot;
use crate::function::decode_stored_bundle;
use crate::function::destination_is_singleton;
use crate::function::generate_administrative_record;
use crate::function::management_information_base::ManagementInformationBase;
use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
use crate::protocol_data_unit::administrative_record::RecordTypeCode;
use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
use crate::protocol_data_unit::administrative_record::administrative_record::AdministrativeRecord;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
use crate::service::bundle_protocol_service::DeliveryFailureAction;
use crate::service::bundle_protocol_service::HeaderInformation;
use crate::service::bundle_protocol_service::RegistrationState;
use crate::service::bundle_protocol_service::bundle_delivery_indication::BundleDeliveryIndication;

/// RFC 5050 - 5.7 Local Bundle Delivery
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryOutcome {
    Reassemble,
    CustodySignal,
    AggregateCustodySignal,
    Pending,
    Deferred,
    Abandoned,
}

/// RFC 5050 - 5.7 Local Bundle Delivery
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeliveredOutcome {
    pub status_report: Option<usize>,
    pub custody_signal: Option<usize>,
}

/// RFC 5050 - 5.7 Local Bundle Delivery
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LocalBundleDeliveryProcedure;

impl LocalBundleDeliveryProcedure {
    /// RFC 5050 - 5.7 Local Bundle Delivery
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.7 Local Bundle Delivery
    pub fn deliver<Mib: ManagementInformationBase, Neighbor: Copy>(&self, management_information_base: &Mib, state: &mut BundleProtocolAgentState<'_, Neighbor>, index: usize) -> Result<DeliveryOutcome, ProcedureError> {
        let (fragment, record_type_code, destination) = match decode_stored_bundle(state, index) {
            Ok(bundle) => {
                let flags = bundle.primary_bundle_block.bundle_processing_control_flags;

                let record_type_code = match bundle.bundle_payload_block() {
                    Some(bundle_payload_block) if flags.application_data_unit_is_an_administrative_record() => match AdministrativeRecord::decode(bundle_payload_block.block_type_specific_data) {
                        Ok(record) => Some(record.record_type_code()),
                        Err(_) => None,
                    },
                    _ => None,
                };

                let destination = match bundle.primary_bundle_block.destination_endpoint_identifier() {
                    Ok(destination) => InterplanetaryNetworkEndpointIdentifier::from_endpoint_identifier(&destination).ok(),
                    Err(_) => None,
                };

                (flags.bundle_is_a_fragment(), record_type_code, destination)
            },
            Err(error) => return Err(error),
        };

        if fragment {
            return Ok(DeliveryOutcome::Reassemble);
        }

        if record_type_code == Some(RecordTypeCode::CustodySignal) {
            return Ok(DeliveryOutcome::CustodySignal);
        }

        if record_type_code == Some(RecordTypeCode::AggregateCustodySignal) && management_information_base.aggregate_custody_signals_enabled() {
            return Ok(DeliveryOutcome::AggregateCustodySignal);
        }

        let registration = match destination {
            Some(destination) => state.registration(&destination).copied(),
            None => None,
        };

        let (delivery, outcome) = match registration {
            Some(registration) => match (registration.registration_state, registration.delivery_failure_action) {
                (RegistrationState::Active, _) => (Delivery::Pending, DeliveryOutcome::Pending),
                (RegistrationState::Passive, DeliveryFailureAction::Defer) => (Delivery::Deferred, DeliveryOutcome::Deferred),
                (RegistrationState::Passive, DeliveryFailureAction::Abandon) => (Delivery::Abandoned, DeliveryOutcome::Abandoned),
            },
            None => (Delivery::Abandoned, DeliveryOutcome::Abandoned),
        };

        match state.bundle_state_mut(index) {
            Ok(bundle_state) => bundle_state.delivery = delivery,
            Err(error) => return Err(error),
        }

        if outcome == DeliveryOutcome::Abandoned {
            let bundle_length = state.stored_bundles[index].length;

            state.managed_information.abandoned_delivery.add(bundle_length);
            state.discard_if_unconstrained(index);
        }

        Ok(outcome)
    }

    /// RFC 5050 - 5.7 Local Bundle Delivery
    pub fn indication<'a, Neighbor: Copy>(&self, state: &'a BundleProtocolAgentState<'_, Neighbor>, index: usize, now: DelayTolerantNetworkingTime) -> Result<BundleDeliveryIndication<'a, &'a [u8]>, ProcedureError> {
        let bundle = match decode_slot(state.stored_bundles, index) {
            Ok(bundle) => bundle,
            Err(error) => return Err(error),
        };

        let primary_bundle_block = bundle.primary_bundle_block;

        let source_endpoint_identifier = match primary_bundle_block.source_endpoint_identifier() {
            Ok(source_endpoint_identifier) => source_endpoint_identifier,
            Err(error) => return Err(ProcedureError::PrimaryBundleBlockError(error)),
        };

        let destination_endpoint_identifier = match primary_bundle_block.destination_endpoint_identifier() {
            Ok(destination_endpoint_identifier) => destination_endpoint_identifier,
            Err(error) => return Err(ProcedureError::PrimaryBundleBlockError(error)),
        };

        let expiration_time = primary_bundle_block.creation_timestamp.time.saturating_add(primary_bundle_block.lifetime);
        let header_information = HeaderInformation {
            source_endpoint_identifier,
            destination_endpoint_identifier,
            creation_timestamp: primary_bundle_block.creation_timestamp,
            remaining_time_to_live: expiration_time.saturating_sub(now.seconds),
            time_of_delivery: now,
            application_data_unit_is_an_administrative_record: primary_bundle_block.bundle_processing_control_flags.application_data_unit_is_an_administrative_record(),
            acknowledgement_by_application_is_requested: primary_bundle_block.bundle_processing_control_flags.acknowledgement_by_application_is_requested(),
        };

        let application_data_unit = match bundle.bundle_payload_block() {
            Some(bundle_payload_block) => bundle_payload_block.block_type_specific_data,
            None => &[][..],
        };

        Ok(BundleDeliveryIndication::new(header_information, application_data_unit))
    }

    /// RFC 5050 - 5.7 Local Bundle Delivery
    pub fn delivered<Mib: ManagementInformationBase, Neighbor: Copy>(
        &self,
        management_information_base: &Mib,
        state: &mut BundleProtocolAgentState<'_, Neighbor>,
        index: usize,
        now: DelayTolerantNetworkingTime,
    ) -> Result<DeliveredOutcome, ProcedureError> {
        let (request_reporting_of_bundle_delivery, custodial_delivery) = match decode_stored_bundle(state, index) {
            Ok(bundle) => (bundle.primary_bundle_block.bundle_processing_control_flags.request_reporting_of_bundle_delivery(), custody_transfer_requested(&bundle) && destination_is_singleton(&bundle)),
            Err(error) => return Err(error),
        };

        let mut status_report = None;

        if request_reporting_of_bundle_delivery {
            let administrative_record_request = AdministrativeRecordRequest::BundleStatusReport {
                status_report_kind: StatusReportKind::Delivery,
                reason_code: StatusReportReasonCode::NoAdditionalInformation,
                mandatory: false,
            };

            status_report = match generate_administrative_record(management_information_base, state, index, administrative_record_request, now) {
                Ok(status_report) => status_report,
                Err(error) => return Err(error),
            };
        }

        let mut custody_signal = None;

        if custodial_delivery {
            let administrative_record_request = AdministrativeRecordRequest::CustodySignal {
                custody_transfer_succeeded: true,
                reason_code: CustodySignalReasonCode::NoAdditionalInformation,
            };

            custody_signal = match generate_administrative_record(management_information_base, state, index, administrative_record_request, now) {
                Ok(custody_signal) => custody_signal,
                Err(error) => return Err(error),
            };
        }

        match state.bundle_state_mut(index) {
            Ok(bundle_state) => bundle_state.delivery = Delivery::Delivered,
            Err(error) => return Err(error),
        }

        state.discard_if_unconstrained(index);

        Ok(DeliveredOutcome { status_report, custody_signal })
    }
}

#[cfg(test)]
mod test {
    use crate::function::AdministrativeRecordRequest;
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::bundle_protocol_agent_state::Delivery;
    use crate::function::bundle_protocol_agent_state::Registration;
    use crate::function::generate_administrative_record;
    use crate::function::local_bundle_delivery_procedure::local_bundle_delivery_procedure::DeliveryOutcome;
    use crate::function::local_bundle_delivery_procedure::local_bundle_delivery_procedure::LocalBundleDeliveryProcedure;
    use crate::function::test::BUNDLE_IS_A_FRAGMENT;
    use crate::function::test::CUSTODY_TRANSFER_REQUESTED;
    use crate::function::test::REPORT_DELIVERY;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::agent_state;
    use crate::function::test::endpoint_identifier;
    use crate::function::test::stored_bundle_count;
    use crate::function::test::time;
    use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
    use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
    use crate::service::bundle_protocol_service::DeliveryFailureAction;
    use crate::service::bundle_protocol_service::RegistrationState;

    fn registration(registration_state: RegistrationState, delivery_failure_action: DeliveryFailureAction) -> Option<Registration> {
        Some(Registration {
            endpoint_identifier: InterplanetaryNetworkEndpointIdentifier::new(3, 1).unwrap(),
            registration_state,
            delivery_failure_action,
        })
    }

    #[test]
    fn marks_a_bundle_pending_for_an_active_registration() {
        agent_state!(state, 1);
        state.registrations[0] = registration(RegistrationState::Active, DeliveryFailureAction::Abandon);

        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(LocalBundleDeliveryProcedure::new().deliver(&TestManagementInformationBase::new(3), &mut state, index), Ok(DeliveryOutcome::Pending));
        assert_eq!(state.bundle_state(index).unwrap().delivery, Delivery::Pending);
    }

    #[test]
    fn defers_delivery_for_a_passive_registration() {
        agent_state!(state, 1);
        state.registrations[0] = registration(RegistrationState::Passive, DeliveryFailureAction::Defer);

        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(LocalBundleDeliveryProcedure::new().deliver(&TestManagementInformationBase::new(3), &mut state, index), Ok(DeliveryOutcome::Deferred));
        assert_eq!(stored_bundle_count(&state), 1);
    }

    #[test]
    fn abandons_delivery_for_a_passive_registration() {
        agent_state!(state, 1);
        state.registrations[0] = registration(RegistrationState::Passive, DeliveryFailureAction::Abandon);

        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(LocalBundleDeliveryProcedure::new().deliver(&TestManagementInformationBase::new(3), &mut state, index), Ok(DeliveryOutcome::Abandoned));
        assert_eq!(stored_bundle_count(&state), 0);
        assert_eq!(state.managed_information.abandoned_delivery.bundles, 1);
    }

    #[test]
    fn abandons_delivery_without_a_registration() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(LocalBundleDeliveryProcedure::new().deliver(&TestManagementInformationBase::new(3), &mut state, index), Ok(DeliveryOutcome::Abandoned));
    }

    #[test]
    fn requests_reassembly_of_a_fragment() {
        agent_state!(state, 1);
        let mut test_bundle = TestBundle::new(SINGLETON | BUNDLE_IS_A_FRAGMENT, b"data");

        test_bundle.fragment = Some((0, 8));

        let index = test_bundle.store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(LocalBundleDeliveryProcedure::new().deliver(&TestManagementInformationBase::new(3), &mut state, index), Ok(DeliveryOutcome::Reassemble));
    }

    #[test]
    fn identifies_a_custody_signal() {
        agent_state!(state, 2);
        let subject = TestBundle::new(SINGLETON, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();
        let administrative_record_request = AdministrativeRecordRequest::CustodySignal {
            custody_transfer_succeeded: true,
            reason_code: CustodySignalReasonCode::NoAdditionalInformation,
        };

        let custody_signal = generate_administrative_record(&TestManagementInformationBase::new(3), &mut state, subject, administrative_record_request, time(5)).unwrap().unwrap();

        assert_eq!(LocalBundleDeliveryProcedure::new().deliver(&TestManagementInformationBase::new(3), &mut state, custody_signal), Ok(DeliveryOutcome::CustodySignal));
    }

    #[test]
    fn builds_the_delivery_indication() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        let indication = LocalBundleDeliveryProcedure::new().indication(&state, index, time(600)).unwrap();

        assert_eq!(indication.application_data_unit, b"data");
        assert_eq!(indication.header_information.source_endpoint_identifier, endpoint_identifier(b"ipn:1.1"));
        assert_eq!(indication.header_information.destination_endpoint_identifier, endpoint_identifier(b"ipn:3.1"));
        assert_eq!(indication.header_information.remaining_time_to_live, 500);
        assert_eq!(indication.header_information.time_of_delivery, time(600));
    }

    #[test]
    fn reports_delivery_and_custodial_delivery() {
        agent_state!(state, 3);
        let mut bundle_state = BundleState::new(None, 0);

        bundle_state.delivery = Delivery::Pending;

        let index = TestBundle::new(SINGLETON | CUSTODY_TRANSFER_REQUESTED | REPORT_DELIVERY, b"data").store(&mut state, bundle_state).unwrap();

        let outcome = LocalBundleDeliveryProcedure::new().delivered(&TestManagementInformationBase::new(3), &mut state, index, time(5)).unwrap();

        assert!(outcome.status_report.is_some());
        assert!(outcome.custody_signal.is_some());
        assert_eq!(stored_bundle_count(&state), 2);
    }

    #[test]
    fn rejects_an_unknown_bundle() {
        agent_state!(state, 1);

        assert_eq!(LocalBundleDeliveryProcedure::new().deliver(&TestManagementInformationBase::new(3), &mut state, 0), Err(ProcedureError::UnknownBundle));
    }
}
