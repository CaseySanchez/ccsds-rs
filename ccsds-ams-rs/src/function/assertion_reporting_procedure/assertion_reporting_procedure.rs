pub use crate::function::RemoteAmsOutbox;
pub use crate::function::RemoteAmsProcedureError;
pub use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::RemoteAmsGatewayState;
pub use crate::service::asynchronous_message_service::assert_subscription_indication::AssertSubscriptionIndication;

use crate::function::assert_petition;
use crate::function::management_information_base::RemoteAmsGatewayManagementInformationBase;
use crate::function::remote_ams_gateway_state::DestinationModule;
use crate::function::remote_ams_gateway_state::SubscriptionSpecification;

/// CCSDS 735.1-B-1 - 4.4.4 Assertion Reporting
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AssertionReportingProcedure;

impl AssertionReportingProcedure {
    /// CCSDS 735.1-B-1 - 4.4.4 Assertion Reporting
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.4.4 Assertion Reporting
    pub fn report<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, ManagementInformationBase::Neighbor>, assert_subscription_indication: &AssertSubscriptionIndication, outbox: &mut RemoteAmsOutbox<'_, ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>> {
        let own_assertion = assert_subscription_indication.unit_number_of_subscribing_module == remote_ams_gateway_state.unit_number && assert_subscription_indication.module_number_of_subscribing_module == remote_ams_gateway_state.module_number;

        if own_assertion || assert_subscription_indication.continuum_number_of_publishers == management_information_base.local_continuum_number() {
            return Ok(());
        }

        let subscription_specification = SubscriptionSpecification {
            subject_number: assert_subscription_indication.subject_number,
            continuum_number: assert_subscription_indication.continuum_number_of_publishers,
            unit_number: assert_subscription_indication.unit_number_of_publishers,
            role_number: assert_subscription_indication.role_number_of_publishers,
        };

        let petition_index = match remote_ams_gateway_state.insert_petition(subscription_specification) {
            Ok(petition_index) => petition_index,
            Err(remote_ams_gateway_state_error) => return Err(RemoteAmsProcedureError::RemoteAmsGatewayStateError(remote_ams_gateway_state_error)),
        };

        let destination_module = DestinationModule {
            subscription_specification,
            unit_number: assert_subscription_indication.unit_number_of_subscribing_module,
            module_number: assert_subscription_indication.module_number_of_subscribing_module,
        };

        if let Err(remote_ams_gateway_state_error) = remote_ams_gateway_state.insert_destination_module(destination_module) {
            return Err(RemoteAmsProcedureError::RemoteAmsGatewayStateError(remote_ams_gateway_state_error));
        }

        assert_petition(remote_ams_gateway_state, petition_index, outbox)
    }
}

#[cfg(test)]
mod test {
    use crate::function::assertion_reporting_procedure::assertion_reporting_procedure::AssertionReportingProcedure;
    use crate::function::remote_ams_gateway_state::SubscriptionSpecification;
    use crate::function::test::BEST_EFFORT;
    use crate::function::test::FIRST_NEIGHBOR;
    use crate::function::test::GATEWAY_MODULE_NUMBER;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::MESH;
    use crate::function::test::RemoteAmsPools;
    use crate::function::test::declare_neighbor;
    use crate::function::test::insert_known_neighbors;
    use crate::function::test::remote_transmission_count;
    use crate::function::test::remote_transmitted;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
    use crate::service::asynchronous_message_service::assert_subscription_indication::AssertSubscriptionIndication;

    #[test]
    fn reports_assertions_outside_local_continuum() {
        let procedure = AssertionReportingProcedure::new();
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, mut outbox) = remote_ams_pools.parts();
        let own_assertion = AssertSubscriptionIndication::new(GATEWAY_MODULE_NUMBER, 0, 5, BEST_EFFORT, 8, 0, 0, 0, 0).unwrap();
        let local_assertion = AssertSubscriptionIndication::new(2, 0, 5, BEST_EFFORT, 8, 0, LOCAL_CONTINUUM_NUMBER, 0, 0).unwrap();
        let remote_assertion = AssertSubscriptionIndication::new(2, 0, 5, BEST_EFFORT, 8, 0, 0, 0, 0).unwrap();
        let subscription_specification = SubscriptionSpecification { subject_number: 5, continuum_number: 0, unit_number: 0, role_number: 0 };

        insert_known_neighbors(&mut remote_ams_gateway_state);
        declare_neighbor(&mut remote_ams_gateway_state, 0, 2);

        assert_eq!(procedure.report(&MESH, &mut remote_ams_gateway_state, &own_assertion, &mut outbox), Ok(()));
        assert_eq!(procedure.report(&MESH, &mut remote_ams_gateway_state, &local_assertion, &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 0);
        assert!(!remote_ams_gateway_state.has_destination_modules(&subscription_specification));
        assert_eq!(procedure.report(&MESH, &mut remote_ams_gateway_state, &remote_assertion, &mut outbox), Ok(()));
        assert!(remote_ams_gateway_state.has_destination_modules(&subscription_specification));
        assert_eq!(remote_transmission_count(&outbox), 1);

        let (address, remote_ams_protocol_data_unit) = remote_transmitted(&outbox, 0);

        assert_eq!(address, FIRST_NEIGHBOR);
        assert_eq!(remote_ams_protocol_data_unit.envelope_header().control_code(), ControlCode::PetitionAssertion);
        assert_eq!(remote_ams_protocol_data_unit.envelope_header().subject_number(), 5);
    }
}
