pub use crate::function::RemoteAmsOutbox;
pub use crate::function::RemoteAmsProcedureError;
pub use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::RemoteAmsGatewayState;

use crate::function::assert_petition;
use crate::function::cancel_petition;

/// CCSDS 735.1-B-1 - 4.4.3 Petition Assertion and Cancellation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PetitionProcedure;

impl PetitionProcedure {
    /// CCSDS 735.1-B-1 - 4.4.3 Petition Assertion and Cancellation
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.4.3.2 Asserting a Petition
    pub fn assert<Neighbor: Clone + PartialEq, ManagementInformationBaseError>(&self, remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, Neighbor>, petition_index: usize, outbox: &mut RemoteAmsOutbox<'_, Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBaseError>> {
        assert_petition(remote_ams_gateway_state, petition_index, outbox)
    }

    /// CCSDS 735.1-B-1 - 4.4.3.4 Canceling a Petition
    pub fn cancel<Neighbor: Clone + PartialEq, ManagementInformationBaseError>(&self, remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, Neighbor>, petition_index: usize, outbox: &mut RemoteAmsOutbox<'_, Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBaseError>> {
        cancel_petition(remote_ams_gateway_state, petition_index, outbox)
    }
}

#[cfg(test)]
mod test {
    use crate::function::petition_procedure::petition_procedure::PetitionProcedure;
    use crate::function::remote_ams_gateway_state::DestinationModule;
    use crate::function::remote_ams_gateway_state::SubscriptionSpecification;
    use crate::function::test::RemoteAmsPools;
    use crate::function::test::declare_neighbor;
    use crate::function::test::insert_known_neighbors;
    use crate::function::test::remote_transmission_count;
    use crate::function::test::remote_transmitted;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;

    #[test]
    fn asserts_and_cancels_petitions() {
        let procedure = PetitionProcedure::new();
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, mut outbox) = remote_ams_pools.parts();
        let subscription_specification = SubscriptionSpecification { subject_number: 5, continuum_number: 0, unit_number: 0, role_number: 0 };
        let destination_module = DestinationModule { subscription_specification, unit_number: 0, module_number: 2 };

        insert_known_neighbors(&mut remote_ams_gateway_state);
        declare_neighbor(&mut remote_ams_gateway_state, 0, 2);
        declare_neighbor(&mut remote_ams_gateway_state, 1, 3);

        let petition_index = remote_ams_gateway_state.insert_petition(subscription_specification).unwrap();

        remote_ams_gateway_state.insert_destination_module(destination_module).unwrap();

        assert_eq!(procedure.assert::<u32, ()>(&mut remote_ams_gateway_state, petition_index, &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 2);
        assert_eq!(remote_transmitted(&outbox, 0).1.envelope_header().control_code(), ControlCode::PetitionAssertion);
        assert_eq!(remote_transmitted(&outbox, 1).1.envelope_header().subject_number(), 5);
        assert_eq!(remote_ams_gateway_state.petitions[petition_index].unwrap().source_gateway_set, 0b11);
        assert_eq!(procedure.assert::<u32, ()>(&mut remote_ams_gateway_state, petition_index, &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 2);

        outbox.clear();
        remote_ams_gateway_state.remove_destination_module(&destination_module);

        assert_eq!(procedure.cancel::<u32, ()>(&mut remote_ams_gateway_state, petition_index, &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 2);
        assert_eq!(remote_transmitted(&outbox, 0).1.envelope_header().control_code(), ControlCode::PetitionCancellation);
        assert_eq!(remote_ams_gateway_state.petitions[petition_index].unwrap().source_gateway_set, 0);
    }
}
