pub use crate::function::RemoteAmsOutbox;
pub use crate::function::RemoteAmsProcedureError;
pub use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::RemoteAmsGatewayState;
pub use crate::protocol_data_unit::remote_ams_protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnit;

use crate::function::management_information_base::RemoteAmsGatewayManagementInformationBase;
use crate::function::remote_ams_gateway_state::SubscriptionSpecification;
use crate::function::replicate_cancellation;

/// CCSDS 735.1-B-1 - 4.4.7 Cancellation Replication
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CancellationReplicationProcedure;

impl CancellationReplicationProcedure {
    /// CCSDS 735.1-B-1 - 4.4.7 Cancellation Replication
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.4.7 Cancellation Replication
    pub fn replicate<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, ManagementInformationBase::Neighbor>, neighbor: &ManagementInformationBase::Neighbor, remote_ams_protocol_data_unit: &RemoteAmsProtocolDataUnit<'_>, outbox: &mut RemoteAmsOutbox<'_, ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>> {
        let neighbor_index = match remote_ams_gateway_state.known_neighbor_index(neighbor) {
            Some(neighbor_index) => neighbor_index,
            None => return Ok(()),
        };

        let envelope_header = remote_ams_protocol_data_unit.envelope_header();
        let subscription_specification = SubscriptionSpecification {
            subject_number: envelope_header.subject_number(),
            continuum_number: envelope_header.continuum_number(),
            unit_number: envelope_header.unit_number(),
            role_number: envelope_header.source_identifier_number(),
        };

        replicate_cancellation(management_information_base.local_continuum_number(), management_information_base.network_configuration(), remote_ams_gateway_state, neighbor_index, &subscription_specification, outbox)
    }
}

#[cfg(test)]
mod test {
    use crate::function::RemoteAmsRequest;
    use crate::function::cancellation_replication_procedure::cancellation_replication_procedure::CancellationReplicationProcedure;
    use crate::function::petition_envelope;
    use crate::function::remote_ams_gateway_state::SubscriptionSpecification;
    use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::declaration_petition_specification;
    use crate::function::test::FIRST_NEIGHBOR;
    use crate::function::test::RemoteAmsPools;
    use crate::function::test::SECOND_NEIGHBOR;
    use crate::function::test::TREE;
    use crate::function::test::TestRemoteAmsProtocolDataUnit;
    use crate::function::test::declare_neighbor;
    use crate::function::test::insert_known_neighbors;
    use crate::function::test::remote_requests;
    use crate::function::test::remote_transmission_count;
    use crate::function::test::remote_transmitted;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;

    #[test]
    fn replicates_cancellation_and_retraction() {
        let procedure = CancellationReplicationProcedure::new();
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, mut outbox) = remote_ams_pools.parts();
        let subscription_specification = SubscriptionSpecification { subject_number: 5, continuum_number: 0, unit_number: 0, role_number: 0 };
        let cancellation = TestRemoteAmsProtocolDataUnit::new(&petition_envelope(ControlCode::PetitionCancellation, &subscription_specification), &[]);
        let retraction = TestRemoteAmsProtocolDataUnit::new(&petition_envelope(ControlCode::PetitionCancellation, &declaration_petition_specification(2)), &[]);

        insert_known_neighbors(&mut remote_ams_gateway_state);
        declare_neighbor(&mut remote_ams_gateway_state, 0, 2);
        declare_neighbor(&mut remote_ams_gateway_state, 1, 3);

        let petition_index = remote_ams_gateway_state.insert_petition(subscription_specification).unwrap();
        let petition = remote_ams_gateway_state.petitions[petition_index].as_mut().unwrap();

        petition.destination_gateway_set = 0b01;
        petition.source_gateway_set = 0b10;

        assert_eq!(procedure.replicate(&TREE, &mut remote_ams_gateway_state, &FIRST_NEIGHBOR, &cancellation.protocol_data_unit(), &mut outbox), Ok(()));
        assert_eq!(remote_requests(&outbox).next(), Some(&RemoteAmsRequest::CancelSubscription(subscription_specification)));
        assert_eq!(remote_transmission_count(&outbox), 1);

        let (address, remote_ams_protocol_data_unit) = remote_transmitted(&outbox, 0);

        assert_eq!(address, SECOND_NEIGHBOR);
        assert_eq!(remote_ams_protocol_data_unit.envelope_header().control_code(), ControlCode::PetitionCancellation);
        assert_eq!(remote_ams_gateway_state.petition_index(&subscription_specification), None);

        outbox.clear();

        assert_eq!(procedure.replicate(&TREE, &mut remote_ams_gateway_state, &FIRST_NEIGHBOR, &retraction.protocol_data_unit(), &mut outbox), Ok(()));
        assert_eq!(remote_requests(&outbox).next(), Some(&RemoteAmsRequest::CancelSubscription(declaration_petition_specification(2))));
        assert_eq!(remote_ams_gateway_state.declared_neighbors(), 0b10);
        assert_eq!(remote_ams_gateway_state.petition_index(&declaration_petition_specification(2)), None);
    }
}
