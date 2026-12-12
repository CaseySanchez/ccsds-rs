pub use crate::function::RemoteAmsOutbox;
pub use crate::function::RemoteAmsProcedureError;
pub use crate::function::remote_ams_gateway_state::KnownNeighbor;
pub use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::RemoteAmsGatewayState;

use crate::function::RemoteAmsRequest;
use crate::function::management_information_base::RemoteAmsGatewayManagementInformationBase;
use crate::function::remote_ams_gateway_state::DestinationModule;
use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::declaration_petition_specification;
use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::neighbor_bit;
use crate::function::transmit_petition;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;

/// CCSDS 735.1-B-1 - 4.4.2 Declaration and Retraction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DeclarationProcedure;

impl DeclarationProcedure {
    /// CCSDS 735.1-B-1 - 4.4.2 Declaration and Retraction
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.4.2.1 Initial Declaration
    pub fn declare<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, ManagementInformationBase::Neighbor>, outbox: &mut RemoteAmsOutbox<'_, ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>> {
        for known_neighbor in management_information_base.known_neighbors() {
            if let Err(remote_ams_gateway_state_error) = remote_ams_gateway_state.insert_known_neighbor(known_neighbor.clone()) {
                return Err(RemoteAmsProcedureError::RemoteAmsGatewayStateError(remote_ams_gateway_state_error));
            }
        }

        let subscription_specification = declaration_petition_specification(management_information_base.local_continuum_number());

        if let Err(remote_ams_procedure_error) = outbox.request(RemoteAmsRequest::AssertSubscription(subscription_specification)) {
            return Err(remote_ams_procedure_error);
        }

        if let Err(remote_ams_gateway_state_error) = remote_ams_gateway_state.insert_petition(subscription_specification) {
            return Err(RemoteAmsProcedureError::RemoteAmsGatewayStateError(remote_ams_gateway_state_error));
        }

        let destination_module = DestinationModule {
            subscription_specification,
            unit_number: remote_ams_gateway_state.unit_number,
            module_number: remote_ams_gateway_state.module_number,
        };

        if let Err(remote_ams_gateway_state_error) = remote_ams_gateway_state.insert_destination_module(destination_module) {
            return Err(RemoteAmsProcedureError::RemoteAmsGatewayStateError(remote_ams_gateway_state_error));
        }

        for neighbor_index in 0..remote_ams_gateway_state.known_neighbors.len() {
            if remote_ams_gateway_state.known_neighbors[neighbor_index].is_some()
                && let Err(remote_ams_procedure_error) = declare_to(management_information_base, remote_ams_gateway_state, neighbor_index, outbox)
            {
                return Err(remote_ams_procedure_error);
            }
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 4.4.2.2.1 Subsequent Declaration Activity
    pub fn insert_neighbor<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, ManagementInformationBase::Neighbor>, known_neighbor: KnownNeighbor<ManagementInformationBase::Neighbor>, outbox: &mut RemoteAmsOutbox<'_, ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>> {
        let neighbor_index = match remote_ams_gateway_state.insert_known_neighbor(known_neighbor) {
            Ok(neighbor_index) => neighbor_index,
            Err(remote_ams_gateway_state_error) => return Err(RemoteAmsProcedureError::RemoteAmsGatewayStateError(remote_ams_gateway_state_error)),
        };

        declare_to(management_information_base, remote_ams_gateway_state, neighbor_index, outbox)
    }

    /// CCSDS 735.1-B-1 - 4.4.2.2.2 Subsequent Declaration Activity
    pub fn remove_neighbor<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, ManagementInformationBase::Neighbor>, neighbor: &ManagementInformationBase::Neighbor, outbox: &mut RemoteAmsOutbox<'_, ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>> {
        let neighbor_index = match remote_ams_gateway_state.known_neighbor_index(neighbor) {
            Some(neighbor_index) => neighbor_index,
            None => return Ok(()),
        };

        if let Err(remote_ams_procedure_error) = retract_from(management_information_base, remote_ams_gateway_state, neighbor_index, outbox) {
            return Err(remote_ams_procedure_error);
        }

        remote_ams_gateway_state.remove_known_neighbor(neighbor_index);

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 4.4.2.2.3 Subsequent Declaration Activity
    pub fn terminate<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, ManagementInformationBase::Neighbor>, outbox: &mut RemoteAmsOutbox<'_, ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>> {
        let destination_module = DestinationModule {
            subscription_specification: declaration_petition_specification(management_information_base.local_continuum_number()),
            unit_number: remote_ams_gateway_state.unit_number,
            module_number: remote_ams_gateway_state.module_number,
        };

        remote_ams_gateway_state.remove_destination_module(&destination_module);

        for neighbor_index in 0..remote_ams_gateway_state.known_neighbors.len() {
            if remote_ams_gateway_state.known_neighbors[neighbor_index].is_some()
                && let Err(remote_ams_procedure_error) = retract_from(management_information_base, remote_ams_gateway_state, neighbor_index, outbox)
            {
                return Err(remote_ams_procedure_error);
            }
        }

        remote_ams_gateway_state.release_petitions();

        Ok(())
    }
}

/// CCSDS 735.1-B-1 - 4.4.2.1.5 Initial Declaration
fn declare_to<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase>(management_information_base: &ManagementInformationBase, remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, ManagementInformationBase::Neighbor>, neighbor_index: usize, outbox: &mut RemoteAmsOutbox<'_, ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>> {
    let petition_index = match remote_ams_gateway_state.insert_petition(declaration_petition_specification(management_information_base.local_continuum_number())) {
        Ok(petition_index) => petition_index,
        Err(remote_ams_gateway_state_error) => return Err(RemoteAmsProcedureError::RemoteAmsGatewayStateError(remote_ams_gateway_state_error)),
    };

    let bit = neighbor_bit(neighbor_index);

    if let Err(remote_ams_procedure_error) = transmit_petition(remote_ams_gateway_state, petition_index, ControlCode::PetitionAssertion, bit, outbox) {
        return Err(remote_ams_procedure_error);
    }

    if let Some(petition) = &mut remote_ams_gateway_state.petitions[petition_index] {
        petition.source_gateway_set |= bit;
    }

    Ok(())
}

/// CCSDS 735.1-B-1 - 4.4.2.1.4 Initial Declaration
fn retract_from<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase>(management_information_base: &ManagementInformationBase, remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, ManagementInformationBase::Neighbor>, neighbor_index: usize, outbox: &mut RemoteAmsOutbox<'_, ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>> {
    let petition_index = match remote_ams_gateway_state.petition_index(&declaration_petition_specification(management_information_base.local_continuum_number())) {
        Some(petition_index) => petition_index,
        None => return Ok(()),
    };

    let bit = neighbor_bit(neighbor_index);

    if let Err(remote_ams_procedure_error) = transmit_petition(remote_ams_gateway_state, petition_index, ControlCode::PetitionCancellation, bit, outbox) {
        return Err(remote_ams_procedure_error);
    }

    if let Some(petition) = &mut remote_ams_gateway_state.petitions[petition_index] {
        petition.source_gateway_set &= !bit;
    }

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::function::RemoteAmsRequest;
    use crate::function::declaration_procedure::declaration_procedure::DeclarationProcedure;
    use crate::function::remote_ams_gateway_state::KnownNeighbor;
    use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::declaration_petition_specification;
    use crate::function::test::FIRST_NEIGHBOR;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::MESH;
    use crate::function::test::RemoteAmsPools;
    use crate::function::test::SECOND_NEIGHBOR;
    use crate::function::test::remote_requests;
    use crate::function::test::remote_transmission_count;
    use crate::function::test::remote_transmitted;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;

    #[test]
    fn declares_to_known_neighbors() {
        let procedure = DeclarationProcedure::new();
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, mut outbox) = remote_ams_pools.parts();
        let declaration_petition = declaration_petition_specification(LOCAL_CONTINUUM_NUMBER);

        assert_eq!(procedure.declare(&MESH, &mut remote_ams_gateway_state, &mut outbox), Ok(()));
        assert_eq!(remote_requests(&outbox).next(), Some(&RemoteAmsRequest::AssertSubscription(declaration_petition)));
        assert!(remote_ams_gateway_state.has_destination_modules(&declaration_petition));
        assert_eq!(remote_transmission_count(&outbox), 2);

        for (index, neighbor) in [FIRST_NEIGHBOR, SECOND_NEIGHBOR].iter().enumerate() {
            let (address, remote_ams_protocol_data_unit) = remote_transmitted(&outbox, index);

            assert_eq!(address, *neighbor);
            assert_eq!(remote_ams_protocol_data_unit.validate(), Ok(()));
            assert_eq!(remote_ams_protocol_data_unit.envelope_header().control_code(), ControlCode::PetitionAssertion);
            assert_eq!(remote_ams_protocol_data_unit.envelope_header().subject_number(), -1);
            assert_eq!(remote_ams_protocol_data_unit.envelope_header().continuum_number(), 0);
        }

        let petition_index = remote_ams_gateway_state.petition_index(&declaration_petition).unwrap();

        assert_eq!(remote_ams_gateway_state.petitions[petition_index].unwrap().source_gateway_set, 0b11);
    }

    #[test]
    fn inserts_removes_and_terminates() {
        let procedure = DeclarationProcedure::new();
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, mut outbox) = remote_ams_pools.parts();
        let declaration_petition = declaration_petition_specification(LOCAL_CONTINUUM_NUMBER);

        assert_eq!(procedure.declare(&MESH, &mut remote_ams_gateway_state, &mut outbox), Ok(()));

        outbox.clear();

        assert_eq!(procedure.insert_neighbor(&MESH, &mut remote_ams_gateway_state, KnownNeighbor { neighbor: 60, continuum_number: 4 }, &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 1);
        assert_eq!(remote_transmitted(&outbox, 0).0, 60);

        let petition_index = remote_ams_gateway_state.petition_index(&declaration_petition).unwrap();

        assert_eq!(remote_ams_gateway_state.petitions[petition_index].unwrap().source_gateway_set, 0b111);

        outbox.clear();

        assert_eq!(procedure.remove_neighbor(&MESH, &mut remote_ams_gateway_state, &FIRST_NEIGHBOR, &mut outbox), Ok(()));
        assert_eq!(procedure.remove_neighbor(&MESH, &mut remote_ams_gateway_state, &70, &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 1);

        let (address, remote_ams_protocol_data_unit) = remote_transmitted(&outbox, 0);

        assert_eq!(address, FIRST_NEIGHBOR);
        assert_eq!(remote_ams_protocol_data_unit.envelope_header().control_code(), ControlCode::PetitionCancellation);
        assert_eq!(remote_ams_gateway_state.known_neighbor_index(&FIRST_NEIGHBOR), None);
        assert_eq!(remote_ams_gateway_state.petitions[petition_index].unwrap().source_gateway_set, 0b110);

        outbox.clear();

        assert_eq!(procedure.terminate(&MESH, &mut remote_ams_gateway_state, &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 2);
        assert_eq!(remote_transmitted(&outbox, 0).0, SECOND_NEIGHBOR);
        assert_eq!(remote_transmitted(&outbox, 1).0, 60);
        assert_eq!(remote_ams_gateway_state.petition_index(&declaration_petition), None);
    }
}
