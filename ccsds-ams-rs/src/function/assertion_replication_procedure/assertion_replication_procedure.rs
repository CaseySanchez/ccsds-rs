pub use crate::function::RemoteAmsOutbox;
pub use crate::function::RemoteAmsProcedureError;
pub use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::RemoteAmsGatewayState;
pub use crate::protocol_data_unit::remote_ams_protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnit;

use crate::function::RemoteAmsRequest;
use crate::function::assert_petition;
use crate::function::management_information_base::RemoteAmsGatewayManagementInformationBase;
use crate::function::remote_ams_gateway_state::SubscriptionSpecification;
use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::neighbor_bit;
use crate::function::replicate_cancellation;
use crate::function::transmit_petition;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
use crate::service::asynchronous_message_service::CONTINUUM_NUMBER_ALL_CONTINUA;

/// CCSDS 735.1-B-1 - 4.4.6 Assertion Replication
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AssertionReplicationProcedure;

impl AssertionReplicationProcedure {
    /// CCSDS 735.1-B-1 - 4.4.6 Assertion Replication
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.4.6 Assertion Replication
    pub fn replicate<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, ManagementInformationBase::Neighbor>, neighbor: &ManagementInformationBase::Neighbor, remote_ams_protocol_data_unit: &RemoteAmsProtocolDataUnit<'_>, outbox: &mut RemoteAmsOutbox<'_, ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>> {
        let neighbor_index = match remote_ams_gateway_state.known_neighbor_index(neighbor) {
            Some(neighbor_index) => neighbor_index,
            None => return Ok(()),
        };

        let local_continuum_number = management_information_base.local_continuum_number();
        let network_configuration = management_information_base.network_configuration();
        let envelope_header = remote_ams_protocol_data_unit.envelope_header();
        let subscription_specification = SubscriptionSpecification {
            subject_number: envelope_header.subject_number(),
            continuum_number: envelope_header.continuum_number(),
            unit_number: envelope_header.unit_number(),
            role_number: envelope_header.source_identifier_number(),
        };

        let bit = neighbor_bit(neighbor_index);

        let is_member = match remote_ams_gateway_state.petition_index(&subscription_specification) {
            Some(petition_index) => matches!(&remote_ams_gateway_state.petitions[petition_index], Some(petition) if petition.destination_gateway_set & bit != 0),
            None => false,
        };

        if is_member && let Err(remote_ams_procedure_error) = replicate_cancellation(local_continuum_number, network_configuration, remote_ams_gateway_state, neighbor_index, &subscription_specification, outbox) {
            return Err(remote_ams_procedure_error);
        }

        let petition_index = match remote_ams_gateway_state.insert_petition(subscription_specification) {
            Ok(petition_index) => petition_index,
            Err(remote_ams_gateway_state_error) => return Err(RemoteAmsProcedureError::RemoteAmsGatewayStateError(remote_ams_gateway_state_error)),
        };

        let mut destination_gateway_set = 0u64;

        if let Some(petition) = &mut remote_ams_gateway_state.petitions[petition_index] {
            petition.destination_gateway_set |= bit;
            destination_gateway_set |= petition.destination_gateway_set;
        }

        if destination_gateway_set.count_ones() == 1
            && (subscription_specification.continuum_number == local_continuum_number || subscription_specification.continuum_number == CONTINUUM_NUMBER_ALL_CONTINUA)
            && let Err(remote_ams_procedure_error) = outbox.request(RemoteAmsRequest::AssertSubscription(subscription_specification))
        {
            return Err(remote_ams_procedure_error);
        }

        if subscription_specification.subject_number < 0 {
            for assertable_petition_index in 0..remote_ams_gateway_state.petitions.len() {
                if !remote_ams_gateway_state.is_assertable(assertable_petition_index, network_configuration) || remote_ams_gateway_state.assertion_set(assertable_petition_index) & bit == 0 {
                    continue;
                }

                if let Err(remote_ams_procedure_error) = transmit_petition(remote_ams_gateway_state, assertable_petition_index, ControlCode::PetitionAssertion, bit, outbox) {
                    return Err(remote_ams_procedure_error);
                }

                if let Some(petition) = &mut remote_ams_gateway_state.petitions[assertable_petition_index] {
                    petition.source_gateway_set |= bit;
                }
            }
        }

        if remote_ams_gateway_state.is_assertable(petition_index, network_configuration) {
            return assert_petition(remote_ams_gateway_state, petition_index, outbox);
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::RemoteAmsRequest;
    use crate::function::assertion_replication_procedure::assertion_replication_procedure::AssertionReplicationProcedure;
    use crate::function::petition_envelope;
    use crate::function::remote_ams_gateway_state::DestinationModule;
    use crate::function::remote_ams_gateway_state::SubscriptionSpecification;
    use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::declaration_petition_specification;
    use crate::function::test::FIRST_NEIGHBOR;
    use crate::function::test::GATEWAY_MODULE_NUMBER;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::MESH;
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
    fn replicates_declaration_in_mesh() {
        let procedure = AssertionReplicationProcedure::new();
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, mut outbox) = remote_ams_pools.parts();
        let own_declaration = declaration_petition_specification(LOCAL_CONTINUUM_NUMBER);
        let neighbor_declaration = declaration_petition_specification(2);
        let assertion = TestRemoteAmsProtocolDataUnit::new(&petition_envelope(ControlCode::PetitionAssertion, &neighbor_declaration), &[]);

        insert_known_neighbors(&mut remote_ams_gateway_state);
        remote_ams_gateway_state.insert_petition(own_declaration).unwrap();
        remote_ams_gateway_state.insert_destination_module(DestinationModule { subscription_specification: own_declaration, unit_number: 0, module_number: GATEWAY_MODULE_NUMBER }).unwrap();

        assert_eq!(procedure.replicate(&MESH, &mut remote_ams_gateway_state, &70, &assertion.protocol_data_unit(), &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 0);
        assert_eq!(procedure.replicate(&MESH, &mut remote_ams_gateway_state, &FIRST_NEIGHBOR, &assertion.protocol_data_unit(), &mut outbox), Ok(()));
        assert_eq!(remote_requests(&outbox).next(), Some(&RemoteAmsRequest::AssertSubscription(neighbor_declaration)));
        assert_eq!(remote_ams_gateway_state.declared_neighbors(), 0b01);
        assert_eq!(remote_transmission_count(&outbox), 1);

        let (address, remote_ams_protocol_data_unit) = remote_transmitted(&outbox, 0);

        assert_eq!(address, FIRST_NEIGHBOR);
        assert_eq!(remote_ams_protocol_data_unit.envelope_header().subject_number(), -1);

        outbox.clear();

        assert_eq!(procedure.replicate(&MESH, &mut remote_ams_gateway_state, &FIRST_NEIGHBOR, &assertion.protocol_data_unit(), &mut outbox), Ok(()));

        let mut requests = remote_requests(&outbox);

        assert_eq!(requests.next(), Some(&RemoteAmsRequest::CancelSubscription(neighbor_declaration)));
        assert_eq!(requests.next(), Some(&RemoteAmsRequest::AssertSubscription(neighbor_declaration)));
        assert_eq!(remote_transmission_count(&outbox), 1);
        assert_eq!(remote_ams_gateway_state.declared_neighbors(), 0b01);
    }

    #[test]
    fn propagates_assertions_in_tree() {
        let procedure = AssertionReplicationProcedure::new();
        let subscription_specification = SubscriptionSpecification { subject_number: 5, continuum_number: 0, unit_number: 0, role_number: 0 };
        let assertion = TestRemoteAmsProtocolDataUnit::new(&petition_envelope(ControlCode::PetitionAssertion, &subscription_specification), &[]);

        for (management_information_base, transmission_count) in [(TREE, 1), (MESH, 0)] {
            let mut remote_ams_pools = RemoteAmsPools::new();
            let (mut remote_ams_gateway_state, mut outbox) = remote_ams_pools.parts();

            insert_known_neighbors(&mut remote_ams_gateway_state);
            declare_neighbor(&mut remote_ams_gateway_state, 0, 2);
            declare_neighbor(&mut remote_ams_gateway_state, 1, 3);

            assert_eq!(procedure.replicate(&management_information_base, &mut remote_ams_gateway_state, &FIRST_NEIGHBOR, &assertion.protocol_data_unit(), &mut outbox), Ok(()));
            assert_eq!(remote_requests(&outbox).next(), Some(&RemoteAmsRequest::AssertSubscription(subscription_specification)));
            assert_eq!(remote_transmission_count(&outbox), transmission_count);

            if transmission_count == 1 {
                assert_eq!(remote_transmitted(&outbox, 0).0, SECOND_NEIGHBOR);
            }
        }
    }
}
