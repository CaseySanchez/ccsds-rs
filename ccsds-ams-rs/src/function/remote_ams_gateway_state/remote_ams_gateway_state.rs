pub use crate::function::remote_ams_gateway_state::DestinationModule;
pub use crate::function::remote_ams_gateway_state::KnownNeighbor;
pub use crate::function::remote_ams_gateway_state::NetworkConfiguration;
pub use crate::function::remote_ams_gateway_state::NotedModuleRole;
pub use crate::function::remote_ams_gateway_state::Petition;
pub use crate::function::remote_ams_gateway_state::RemoteAmsGatewayStateError;
pub use crate::function::remote_ams_gateway_state::SubscriptionSpecification;

use crate::function::module_state::NotedAssertion;
use crate::function::remote_ams_gateway_state::NUMBER_OF_NEIGHBORS_MAXIMUM;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::CONTINUUM_NUMBER_MAXIMUM;
use crate::service::asynchronous_message_service::CONTINUUM_NUMBER_ALL_CONTINUA;
use crate::service::asynchronous_message_service::ROLE_NUMBER_ALL_ROLES;
use crate::service::asynchronous_message_service::UNIT_NUMBER_ROOT_UNIT;

/// CCSDS 735.1-B-1 - 4.4.1 Overview
pub fn pseudo_subject_number(continuum_number: u16) -> i16 {
    let masked_continuum_number = continuum_number & CONTINUUM_NUMBER_MAXIMUM;

    match i16::try_from(masked_continuum_number) {
        Ok(subject_number) => -subject_number,
        Err(_) => unreachable!(),
    }
}

/// CCSDS 735.1-B-1 - 4.4.2.1 Initial Declaration
pub fn declaration_petition_specification(continuum_number: u16) -> SubscriptionSpecification {
    SubscriptionSpecification {
        subject_number: pseudo_subject_number(continuum_number),
        continuum_number: CONTINUUM_NUMBER_ALL_CONTINUA,
        unit_number: UNIT_NUMBER_ROOT_UNIT,
        role_number: ROLE_NUMBER_ALL_ROLES,
    }
}

/// CCSDS 735.1-B-1 - 4.4.1 Overview
pub fn neighbor_bit(neighbor_index: usize) -> u64 {
    match u32::try_from(neighbor_index) {
        Ok(shift) => 1u64.checked_shl(shift).unwrap_or(0),
        Err(_) => 0,
    }
}

/// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
pub struct RemoteAmsGatewayState<'s, Neighbor> {
    pub unit_number: u16,
    pub module_number: u8,
    pub known_neighbors: &'s mut [Option<KnownNeighbor<Neighbor>>],
    pub petitions: &'s mut [Option<Petition>],
    pub destination_modules: &'s mut [Option<DestinationModule>],
    pub noted_modules: &'s mut [Option<NotedModuleRole>],
    pub noted_invitations: &'s mut [Option<NotedAssertion>],
}

impl<'s, Neighbor: PartialEq> RemoteAmsGatewayState<'s, Neighbor> {
    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    pub fn new(unit_number: u16, module_number: u8, known_neighbors: &'s mut [Option<KnownNeighbor<Neighbor>>], petitions: &'s mut [Option<Petition>], destination_modules: &'s mut [Option<DestinationModule>], noted_modules: &'s mut [Option<NotedModuleRole>], noted_invitations: &'s mut [Option<NotedAssertion>]) -> Result<Self, RemoteAmsGatewayStateError> {
        if known_neighbors.len() > NUMBER_OF_NEIGHBORS_MAXIMUM {
            return Err(RemoteAmsGatewayStateError::InvalidNumberOfNeighbors);
        }

        Ok(Self {
            unit_number,
            module_number,
            known_neighbors,
            petitions,
            destination_modules,
            noted_modules,
            noted_invitations,
        })
    }

    /// CCSDS 735.1-B-1 - 4.4.2.1 Initial Declaration
    pub fn known_neighbor_index(&self, neighbor: &Neighbor) -> Option<usize> {
        self.known_neighbors.iter().position(|entry| matches!(entry, Some(known_neighbor) if known_neighbor.neighbor == *neighbor))
    }

    /// CCSDS 735.1-B-1 - 4.4.2.2 Subsequent Declaration Activity
    pub fn insert_known_neighbor(&mut self, known_neighbor: KnownNeighbor<Neighbor>) -> Result<usize, RemoteAmsGatewayStateError> {
        let index = match self.known_neighbor_index(&known_neighbor.neighbor) {
            Some(index) => Some(index),
            None => self.known_neighbors.iter().position(|entry| entry.is_none()),
        };

        match index {
            Some(index) => {
                self.known_neighbors[index] = Some(known_neighbor);

                Ok(index)
            },
            None => Err(RemoteAmsGatewayStateError::NeighborPoolFull),
        }
    }

    /// CCSDS 735.1-B-1 - 4.4.2.2 Subsequent Declaration Activity
    pub fn remove_known_neighbor(&mut self, neighbor_index: usize) {
        let bit = neighbor_bit(neighbor_index);

        if let Some(entry) = self.known_neighbors.get_mut(neighbor_index) {
            *entry = None;
        }

        for petition in self.petitions.iter_mut().flatten() {
            petition.source_gateway_set &= !bit;
            petition.destination_gateway_set &= !bit;
        }

        self.release_petitions();
    }

    /// CCSDS 735.1-B-1 - 4.4.1 Overview
    pub fn petition_index(&self, subscription_specification: &SubscriptionSpecification) -> Option<usize> {
        self.petitions.iter().position(|entry| matches!(entry, Some(petition) if petition.subscription_specification == *subscription_specification))
    }

    /// CCSDS 735.1-B-1 - 4.4.1 Overview
    pub fn insert_petition(&mut self, subscription_specification: SubscriptionSpecification) -> Result<usize, RemoteAmsGatewayStateError> {
        if let Some(index) = self.petition_index(&subscription_specification) {
            return Ok(index);
        }

        match self.petitions.iter().position(|entry| entry.is_none()) {
            Some(index) => {
                self.petitions[index] = Some(Petition {
                    subscription_specification,
                    source_gateway_set: 0,
                    destination_gateway_set: 0,
                });

                Ok(index)
            },
            None => Err(RemoteAmsGatewayStateError::PetitionPoolFull),
        }
    }

    /// CCSDS 735.1-B-1 - 4.4.1 Overview
    pub fn release_petitions(&mut self) {
        for index in 0..self.petitions.len() {
            let released = match &self.petitions[index] {
                Some(petition) => petition.source_gateway_set == 0 && petition.destination_gateway_set == 0 && !self.has_destination_modules(&petition.subscription_specification),
                None => false,
            };

            if released {
                self.petitions[index] = None;
            }
        }
    }

    /// CCSDS 735.1-B-1 - 4.4.1 Overview
    pub fn has_destination_modules(&self, subscription_specification: &SubscriptionSpecification) -> bool {
        self.destination_modules.iter().flatten().any(|destination_module| destination_module.subscription_specification == *subscription_specification)
    }

    /// CCSDS 735.1-B-1 - 4.4.4 Assertion Reporting
    pub fn insert_destination_module(&mut self, destination_module: DestinationModule) -> Result<(), RemoteAmsGatewayStateError> {
        if self.destination_modules.iter().flatten().any(|entry| *entry == destination_module) {
            return Ok(());
        }

        match self.destination_modules.iter_mut().find(|entry| entry.is_none()) {
            Some(entry) => {
                *entry = Some(destination_module);

                Ok(())
            },
            None => Err(RemoteAmsGatewayStateError::DestinationModulePoolFull),
        }
    }

    /// CCSDS 735.1-B-1 - 4.4.5 Cancellation Reporting
    pub fn remove_destination_module(&mut self, destination_module: &DestinationModule) {
        for entry in self.destination_modules.iter_mut() {
            if entry.as_ref() == Some(destination_module) {
                *entry = None;
            }
        }
    }

    /// CCSDS 735.1-B-1 - 4.4.1 Overview
    pub fn is_assertable(&self, petition_index: usize, network_configuration: NetworkConfiguration) -> bool {
        match self.petitions.get(petition_index) {
            Some(Some(petition)) => {
                let destination_module_set_is_non_empty = self.has_destination_modules(&petition.subscription_specification);

                match network_configuration {
                    NetworkConfiguration::Mesh => destination_module_set_is_non_empty,
                    NetworkConfiguration::Tree => destination_module_set_is_non_empty || petition.destination_gateway_set != 0,
                }
            },
            _ => false,
        }
    }

    /// CCSDS 735.1-B-1 - 4.4.2.3.1 Derived Definitions
    pub fn declared_neighbors(&self) -> u64 {
        let mut declared_neighbors = 0u64;

        for (index, entry) in self.known_neighbors.iter().enumerate() {
            if let Some(known_neighbor) = entry
                && let Some(petition_index) = self.petition_index(&declaration_petition_specification(known_neighbor.continuum_number))
                && let Some(petition) = &self.petitions[petition_index]
            {
                declared_neighbors |= petition.destination_gateway_set & neighbor_bit(index);
            }
        }

        declared_neighbors
    }

    /// CCSDS 735.1-B-1 - 4.4.2.3.2 Derived Definitions
    pub fn conduit(&self, continuum_number: u16) -> Option<usize> {
        let petition = match self.petition_index(&declaration_petition_specification(continuum_number)) {
            Some(petition_index) => self.petitions[petition_index].as_ref(),
            None => None,
        };

        match petition {
            Some(petition) if petition.destination_gateway_set.count_ones() == 1 => (0..self.known_neighbors.len()).find(|index| petition.destination_gateway_set & neighbor_bit(*index) != 0),
            _ => None,
        }
    }

    /// CCSDS 735.1-B-1 - 4.4.3.1 Computing the Assertion Set
    pub fn assertion_set(&self, petition_index: usize) -> u64 {
        let petition = match self.petitions.get(petition_index) {
            Some(Some(petition)) => petition,
            _ => return 0,
        };

        let mut assertion_set = if petition.subscription_specification.continuum_number == CONTINUUM_NUMBER_ALL_CONTINUA {
            self.declared_neighbors()
        } else {
            match self.conduit(petition.subscription_specification.continuum_number) {
                Some(index) => neighbor_bit(index),
                None => 0,
            }
        };

        assertion_set &= !petition.source_gateway_set;

        if !self.has_destination_modules(&petition.subscription_specification) && petition.destination_gateway_set.count_ones() == 1 {
            assertion_set &= !petition.destination_gateway_set;
        }

        assertion_set
    }

    /// CCSDS 735.1-B-1 - 4.4.3.3 Computing the Cancellation Set
    pub fn cancellation_set(&self, petition_index: usize) -> u64 {
        match self.petitions.get(petition_index) {
            Some(Some(petition)) if petition.destination_gateway_set == 0 => petition.source_gateway_set,
            Some(Some(petition)) if petition.destination_gateway_set.count_ones() == 1 && petition.destination_gateway_set & petition.source_gateway_set != 0 => petition.destination_gateway_set,
            _ => 0,
        }
    }

    /// CCSDS 735.1-B-1 - 4.4.9 Forwarding of Published Messages via RAMS
    pub fn note_module(&mut self, noted_module_role: NotedModuleRole) -> Result<(), RemoteAmsGatewayStateError> {
        let index = match self.noted_modules.iter().position(|entry| matches!(entry, Some(noted) if noted.unit_number == noted_module_role.unit_number && noted.module_number == noted_module_role.module_number)) {
            Some(index) => Some(index),
            None => self.noted_modules.iter().position(|entry| entry.is_none()),
        };

        match index {
            Some(index) => {
                self.noted_modules[index] = Some(noted_module_role);

                Ok(())
            },
            None => Err(RemoteAmsGatewayStateError::NotedModulePoolFull),
        }
    }

    /// CCSDS 735.1-B-1 - 4.4.9 Forwarding of Published Messages via RAMS
    pub fn forget_module(&mut self, unit_number: u16, module_number: u8) {
        for entry in self.noted_modules.iter_mut() {
            if matches!(entry, Some(noted) if noted.unit_number == unit_number && noted.module_number == module_number) {
                *entry = None;
            }
        }

        for entry in self.noted_invitations.iter_mut() {
            if matches!(entry, Some(noted) if noted.asserting_unit_number == unit_number && noted.asserting_module_number == module_number) {
                *entry = None;
            }
        }
    }

    /// CCSDS 735.1-B-1 - 4.4.9 Forwarding of Published Messages via RAMS
    pub fn role_number(&self, unit_number: u16, module_number: u8) -> Option<u8> {
        self.noted_modules.iter().flatten().find(|noted| noted.unit_number == unit_number && noted.module_number == module_number).map(|noted| noted.role_number)
    }

    /// CCSDS 735.1-B-1 - 4.4.10.3 Forwarding from Neighbors
    pub fn note_invitation(&mut self, noted_invitation: NotedAssertion) -> Result<(), RemoteAmsGatewayStateError> {
        let index = match self.noted_invitations.iter().position(|entry| matches!(entry, Some(noted) if is_same_invitation(noted, &noted_invitation))) {
            Some(index) => Some(index),
            None => self.noted_invitations.iter().position(|entry| entry.is_none()),
        };

        match index {
            Some(index) => {
                self.noted_invitations[index] = Some(noted_invitation);

                Ok(())
            },
            None => Err(RemoteAmsGatewayStateError::NotedInvitationPoolFull),
        }
    }

    /// CCSDS 735.1-B-1 - 4.4.10.3 Forwarding from Neighbors
    pub fn forget_invitation(&mut self, noted_invitation: &NotedAssertion) {
        for entry in self.noted_invitations.iter_mut() {
            if matches!(entry, Some(noted) if is_same_invitation(noted, noted_invitation)) {
                *entry = None;
            }
        }
    }
}

/// CCSDS 735.1-B-1 - 4.4.10.3 Forwarding from Neighbors
fn is_same_invitation(first: &NotedAssertion, second: &NotedAssertion) -> bool {
    first.asserting_unit_number == second.asserting_unit_number && first.asserting_module_number == second.asserting_module_number && first.subject_number == second.subject_number && first.continuum_number == second.continuum_number && first.unit_number == second.unit_number && first.role_number == second.role_number
}

#[cfg(test)]
mod test {
    use crate::function::module_state::NotedAssertion;
    use crate::function::remote_ams_gateway_state::DestinationModule;
    use crate::function::remote_ams_gateway_state::KnownNeighbor;
    use crate::function::remote_ams_gateway_state::NetworkConfiguration;
    use crate::function::remote_ams_gateway_state::NotedModuleRole;
    use crate::function::remote_ams_gateway_state::RemoteAmsGatewayStateError;
    use crate::function::remote_ams_gateway_state::SubscriptionSpecification;
    use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::RemoteAmsGatewayState;
    use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::declaration_petition_specification;
    use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::neighbor_bit;
    use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::pseudo_subject_number;
    use crate::function::test::RemoteAmsPools;
    use crate::function::test::declare_neighbor;
    use crate::function::test::insert_known_neighbors;
    use crate::function::test::noted_assertion;

    const SUBSCRIPTION_SPECIFICATION: SubscriptionSpecification = SubscriptionSpecification { subject_number: 5, continuum_number: 0, unit_number: 0, role_number: 0 };
    const DESTINATION_MODULE: DestinationModule = DestinationModule { subscription_specification: SUBSCRIPTION_SPECIFICATION, unit_number: 0, module_number: 2 };

    #[test]
    fn derives_pseudo_subjects_and_neighbor_bits() {
        assert_eq!(pseudo_subject_number(1), -1);
        assert_eq!(pseudo_subject_number(0x7FFF), -0x7FFF);
        assert_eq!(declaration_petition_specification(2), SubscriptionSpecification { subject_number: -2, continuum_number: 0, unit_number: 0, role_number: 0 });
        assert_eq!(neighbor_bit(0), 1);
        assert_eq!(neighbor_bit(63), 1 << 63);
        assert_eq!(neighbor_bit(64), 0);
    }

    #[test]
    fn rejects_too_many_neighbors() {
        let mut known_neighbors: [Option<KnownNeighbor<u32>>; 65] = [const { None }; 65];

        assert_eq!(RemoteAmsGatewayState::new(0, 9, &mut known_neighbors, &mut [], &mut [], &mut [], &mut []).err(), Some(RemoteAmsGatewayStateError::InvalidNumberOfNeighbors));
    }

    #[test]
    fn determines_declared_neighbors_and_conduits() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, _) = remote_ams_pools.parts();

        insert_known_neighbors(&mut remote_ams_gateway_state);
        declare_neighbor(&mut remote_ams_gateway_state, 0, 2);

        assert_eq!(remote_ams_gateway_state.declared_neighbors(), 0b01);
        assert_eq!(remote_ams_gateway_state.conduit(2), Some(0));
        assert_eq!(remote_ams_gateway_state.conduit(3), None);

        declare_neighbor(&mut remote_ams_gateway_state, 1, 2);

        assert_eq!(remote_ams_gateway_state.declared_neighbors(), 0b01);
        assert_eq!(remote_ams_gateway_state.conduit(2), None);
    }

    #[test]
    fn computes_assertion_and_cancellation_sets() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, _) = remote_ams_pools.parts();

        insert_known_neighbors(&mut remote_ams_gateway_state);
        declare_neighbor(&mut remote_ams_gateway_state, 0, 2);
        declare_neighbor(&mut remote_ams_gateway_state, 1, 3);

        let petition_index = remote_ams_gateway_state.insert_petition(SUBSCRIPTION_SPECIFICATION).unwrap();

        remote_ams_gateway_state.insert_destination_module(DESTINATION_MODULE).unwrap();

        assert_eq!(remote_ams_gateway_state.assertion_set(petition_index), 0b11);

        remote_ams_gateway_state.petitions[petition_index].as_mut().unwrap().source_gateway_set = 0b01;

        assert_eq!(remote_ams_gateway_state.assertion_set(petition_index), 0b10);

        remote_ams_gateway_state.remove_destination_module(&DESTINATION_MODULE);
        remote_ams_gateway_state.petitions[petition_index].as_mut().unwrap().source_gateway_set = 0;
        remote_ams_gateway_state.petitions[petition_index].as_mut().unwrap().destination_gateway_set = 0b10;

        assert_eq!(remote_ams_gateway_state.assertion_set(petition_index), 0b01);

        let cases = [(0b00, 0b11, 0b11), (0b10, 0b10, 0b10), (0b10, 0b01, 0b00), (0b11, 0b11, 0b00)];

        for (destination_gateway_set, source_gateway_set, cancellation_set) in cases {
            let petition = remote_ams_gateway_state.petitions[petition_index].as_mut().unwrap();

            petition.destination_gateway_set = destination_gateway_set;
            petition.source_gateway_set = source_gateway_set;

            assert_eq!(remote_ams_gateway_state.cancellation_set(petition_index), cancellation_set);
        }

        let conduit_petition_index = remote_ams_gateway_state.insert_petition(SubscriptionSpecification { continuum_number: 3, ..SUBSCRIPTION_SPECIFICATION }).unwrap();

        remote_ams_gateway_state.insert_destination_module(DestinationModule { subscription_specification: SubscriptionSpecification { continuum_number: 3, ..SUBSCRIPTION_SPECIFICATION }, ..DESTINATION_MODULE }).unwrap();

        assert_eq!(remote_ams_gateway_state.assertion_set(conduit_petition_index), 0b10);
    }

    #[test]
    fn evaluates_assertability() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, _) = remote_ams_pools.parts();
        let petition_index = remote_ams_gateway_state.insert_petition(SUBSCRIPTION_SPECIFICATION).unwrap();

        assert!(!remote_ams_gateway_state.is_assertable(petition_index, NetworkConfiguration::Mesh));
        assert!(!remote_ams_gateway_state.is_assertable(petition_index, NetworkConfiguration::Tree));

        remote_ams_gateway_state.petitions[petition_index].as_mut().unwrap().destination_gateway_set = 0b01;

        assert!(!remote_ams_gateway_state.is_assertable(petition_index, NetworkConfiguration::Mesh));
        assert!(remote_ams_gateway_state.is_assertable(petition_index, NetworkConfiguration::Tree));

        remote_ams_gateway_state.insert_destination_module(DESTINATION_MODULE).unwrap();

        assert!(remote_ams_gateway_state.is_assertable(petition_index, NetworkConfiguration::Mesh));
    }

    #[test]
    fn removes_known_neighbor_from_petitions() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, _) = remote_ams_pools.parts();

        insert_known_neighbors(&mut remote_ams_gateway_state);
        declare_neighbor(&mut remote_ams_gateway_state, 0, 2);

        let petition_index = remote_ams_gateway_state.insert_petition(SUBSCRIPTION_SPECIFICATION).unwrap();

        remote_ams_gateway_state.insert_destination_module(DESTINATION_MODULE).unwrap();
        remote_ams_gateway_state.petitions[petition_index].as_mut().unwrap().source_gateway_set = 0b11;
        remote_ams_gateway_state.remove_known_neighbor(0);

        assert_eq!(remote_ams_gateway_state.known_neighbor_index(&40), None);
        assert_eq!(remote_ams_gateway_state.petition_index(&declaration_petition_specification(2)), None);
        assert_eq!(remote_ams_gateway_state.petitions[petition_index].unwrap().source_gateway_set, 0b10);
    }

    #[test]
    fn notes_modules_and_invitations() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, _) = remote_ams_pools.parts();

        for module_number in 1..=4 {
            assert_eq!(remote_ams_gateway_state.note_module(NotedModuleRole { unit_number: 0, module_number, role_number: 3 }), Ok(()));
        }

        assert_eq!(remote_ams_gateway_state.note_module(NotedModuleRole { unit_number: 0, module_number: 5, role_number: 3 }), Err(RemoteAmsGatewayStateError::NotedModulePoolFull));
        assert_eq!(remote_ams_gateway_state.note_module(NotedModuleRole { unit_number: 0, module_number: 2, role_number: 4 }), Ok(()));
        assert_eq!(remote_ams_gateway_state.role_number(0, 2), Some(4));
        assert_eq!(remote_ams_gateway_state.note_invitation(noted_assertion(2, 5)), Ok(()));
        assert_eq!(remote_ams_gateway_state.note_invitation(noted_assertion(2, 5)), Ok(()));
        assert_eq!(remote_ams_gateway_state.noted_invitations.iter().flatten().count(), 1);

        remote_ams_gateway_state.forget_invitation(&NotedAssertion { priority: 0, ..noted_assertion(2, 5) });

        assert_eq!(remote_ams_gateway_state.noted_invitations.iter().flatten().count(), 0);
        assert_eq!(remote_ams_gateway_state.note_invitation(noted_assertion(2, 5)), Ok(()));

        remote_ams_gateway_state.forget_module(0, 2);

        assert_eq!(remote_ams_gateway_state.role_number(0, 2), None);
        assert_eq!(remote_ams_gateway_state.noted_invitations.iter().flatten().count(), 0);
    }
}
