pub use crate::function::RemoteAmsOutbox;
pub use crate::function::RemoteAmsProcedureError;
pub use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::RemoteAmsGatewayState;
pub use crate::service::asynchronous_message_service::cancel_subscription_indication::CancelSubscriptionIndication;

use crate::function::cancel_petition;
use crate::function::management_information_base::RemoteAmsGatewayManagementInformationBase;
use crate::function::remote_ams_gateway_state::DestinationModule;
use crate::function::remote_ams_gateway_state::SubscriptionSpecification;

/// CCSDS 735.1-B-1 - 4.4.5 Cancellation Reporting
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CancellationReportingProcedure;

impl CancellationReportingProcedure {
    /// CCSDS 735.1-B-1 - 4.4.5 Cancellation Reporting
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.4.5 Cancellation Reporting
    pub fn report<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, ManagementInformationBase::Neighbor>, cancel_subscription_indication: &CancelSubscriptionIndication, outbox: &mut RemoteAmsOutbox<'_, ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>> {
        let own_cancellation = cancel_subscription_indication.unit_number_of_unsubscribing_module == remote_ams_gateway_state.unit_number && cancel_subscription_indication.module_number_of_unsubscribing_module == remote_ams_gateway_state.module_number;

        if own_cancellation || cancel_subscription_indication.continuum_number_of_publishers == management_information_base.local_continuum_number() {
            return Ok(());
        }

        let subscription_specification = SubscriptionSpecification {
            subject_number: cancel_subscription_indication.subject_number,
            continuum_number: cancel_subscription_indication.continuum_number_of_publishers,
            unit_number: cancel_subscription_indication.unit_number_of_publishers,
            role_number: cancel_subscription_indication.role_number_of_publishers,
        };

        let destination_module = DestinationModule {
            subscription_specification,
            unit_number: cancel_subscription_indication.unit_number_of_unsubscribing_module,
            module_number: cancel_subscription_indication.module_number_of_unsubscribing_module,
        };

        remote_ams_gateway_state.remove_destination_module(&destination_module);

        if let Some(petition_index) = remote_ams_gateway_state.petition_index(&subscription_specification)
            && !remote_ams_gateway_state.is_assertable(petition_index, management_information_base.network_configuration())
            && let Err(remote_ams_procedure_error) = cancel_petition(remote_ams_gateway_state, petition_index, outbox)
        {
            return Err(remote_ams_procedure_error);
        }

        remote_ams_gateway_state.release_petitions();

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::cancellation_reporting_procedure::cancellation_reporting_procedure::CancellationReportingProcedure;
    use crate::function::remote_ams_gateway_state::DestinationModule;
    use crate::function::remote_ams_gateway_state::SubscriptionSpecification;
    use crate::function::test::FIRST_NEIGHBOR;
    use crate::function::test::GATEWAY_MODULE_NUMBER;
    use crate::function::test::MESH;
    use crate::function::test::RemoteAmsPools;
    use crate::function::test::declare_neighbor;
    use crate::function::test::insert_known_neighbors;
    use crate::function::test::remote_transmission_count;
    use crate::function::test::remote_transmitted;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
    use crate::service::asynchronous_message_service::cancel_subscription_indication::CancelSubscriptionIndication;

    #[test]
    fn reports_cancellations_outside_local_continuum() {
        let procedure = CancellationReportingProcedure::new();
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, mut outbox) = remote_ams_pools.parts();
        let subscription_specification = SubscriptionSpecification { subject_number: 5, continuum_number: 0, unit_number: 0, role_number: 0 };
        let own_cancellation = CancelSubscriptionIndication::new(GATEWAY_MODULE_NUMBER, 0, 5, 0, 0, 0).unwrap();
        let remote_cancellation = CancelSubscriptionIndication::new(2, 0, 5, 0, 0, 0).unwrap();

        insert_known_neighbors(&mut remote_ams_gateway_state);
        declare_neighbor(&mut remote_ams_gateway_state, 0, 2);

        let petition_index = remote_ams_gateway_state.insert_petition(subscription_specification).unwrap();

        remote_ams_gateway_state.insert_destination_module(DestinationModule { subscription_specification, unit_number: 0, module_number: 2 }).unwrap();
        remote_ams_gateway_state.petitions[petition_index].as_mut().unwrap().source_gateway_set = 0b01;

        assert_eq!(procedure.report(&MESH, &mut remote_ams_gateway_state, &own_cancellation, &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 0);
        assert_eq!(procedure.report(&MESH, &mut remote_ams_gateway_state, &remote_cancellation, &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 1);

        let (address, remote_ams_protocol_data_unit) = remote_transmitted(&outbox, 0);

        assert_eq!(address, FIRST_NEIGHBOR);
        assert_eq!(remote_ams_protocol_data_unit.envelope_header().control_code(), ControlCode::PetitionCancellation);
        assert_eq!(remote_ams_gateway_state.petition_index(&subscription_specification), None);
    }
}
