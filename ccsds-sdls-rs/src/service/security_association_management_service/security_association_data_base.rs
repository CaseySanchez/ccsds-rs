pub use crate::service::security_association_management_service::SecurityAssociationDataBaseError;
pub use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;
pub use crate::service::security_association_management_service::security_association::SecurityAssociation;

use crate::function::sequence_number_octets;
use crate::service::security_association_management_service::LENGTH_SEQUENCE_NUMBER_MAXIMUM;
use crate::service::security_association_management_service::SecurityAssociationContext;
use crate::service::security_association_management_service::SecurityAssociationState;

/// CCSDS 355.0-B-2 - 4.2.2.2.2 SA Uniqueness on Virtual Channels and MAPs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Sending,
    Receiving,
}

/// CCSDS 355.0-B-2 - 4.2.1 General
pub struct SecurityAssociationDataBase<'p, 'c, Parameters: SpaceDataLinkSecurityParameters> {
    pub end: End,
    pub security_associations: &'p mut [Option<SecurityAssociation<'c, Parameters>>],
    pub security_association_contexts: &'p mut [Option<(u16, SecurityAssociationContext<Parameters>)>],
}

impl<'p, 'c, Parameters: SpaceDataLinkSecurityParameters> SecurityAssociationDataBase<'p, 'c, Parameters> {
    /// CCSDS 355.0-B-2 - 4.2.1 General
    pub fn new(end: End, security_associations: &'p mut [Option<SecurityAssociation<'c, Parameters>>], security_association_contexts: &'p mut [Option<(u16, SecurityAssociationContext<Parameters>)>]) -> Self {
        Self { end, security_associations, security_association_contexts }
    }

    /// CCSDS 355.0-B-2 - 4.2.2.1 General
    pub fn insert(&mut self, security_association: SecurityAssociation<'c, Parameters>) -> Result<(), SecurityAssociationDataBaseError> {
        if let Err(security_association_error) = security_association.validate() {
            return Err(SecurityAssociationDataBaseError::SecurityAssociationError(security_association_error));
        }

        if security_association.state == SecurityAssociationState::Operational {
            return Err(SecurityAssociationDataBaseError::InvalidSecurityAssociationState);
        }

        if self.security_association(security_association.security_parameter_index).is_some() {
            return Err(SecurityAssociationDataBaseError::DuplicateSecurityParameterIndex);
        }

        match self.security_associations.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => {
                *slot = Some(security_association);

                Ok(())
            },
            None => Err(SecurityAssociationDataBaseError::PoolFull),
        }
    }

    /// CCSDS 355.0-B-2 - 4.2.2.1 General
    pub fn remove(&mut self, security_parameter_index: u16) -> Result<SecurityAssociation<'c, Parameters>, SecurityAssociationDataBaseError> {
        self.remove_contexts(security_parameter_index);

        match self.security_associations.iter_mut().find(|slot| matches!(slot, Some(security_association) if security_association.security_parameter_index == security_parameter_index)) {
            Some(slot) => match slot.take() {
                Some(security_association) => Ok(security_association),
                None => Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
            },
            None => Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
        }
    }

    /// CCSDS 355.1-B-1 - 3.3.3.1.3.4 Execution of Start SA
    pub fn start(&mut self, security_parameter_index: u16, security_association_contexts: &[SecurityAssociationContext<Parameters>]) -> Result<(), SecurityAssociationDataBaseError> {
        if let Err(security_association_data_base_error) = self.check_state(security_parameter_index, SecurityAssociationState::Keyed) {
            return Err(security_association_data_base_error);
        }

        if security_association_contexts.is_empty() {
            return Err(SecurityAssociationDataBaseError::EmptySecurityAssociationContext);
        }

        if self.end == End::Sending && self.security_association_contexts.iter().flatten().any(|(other_security_parameter_index, other_context)| *other_security_parameter_index != security_parameter_index && security_association_contexts.iter().any(|context| context.overlaps(other_context))) {
            return Err(SecurityAssociationDataBaseError::ConflictingActiveSecurityAssociation);
        }

        if self.security_association_contexts.iter().filter(|slot| slot.is_none()).count() < security_association_contexts.len() {
            return Err(SecurityAssociationDataBaseError::PoolFull);
        }

        for context in security_association_contexts.iter() {
            if let Some(slot) = self.security_association_contexts.iter_mut().find(|slot| slot.is_none()) {
                *slot = Some((security_parameter_index, *context));
            }
        }

        self.transition(security_parameter_index, SecurityAssociationState::Operational);

        Ok(())
    }

    /// CCSDS 355.1-B-1 - 3.3.3.2.3.4 Execution of Stop SA
    pub fn stop(&mut self, security_parameter_index: u16) -> Result<(), SecurityAssociationDataBaseError> {
        if let Err(security_association_data_base_error) = self.check_state(security_parameter_index, SecurityAssociationState::Operational) {
            return Err(security_association_data_base_error);
        }

        self.remove_contexts(security_parameter_index);
        self.transition(security_parameter_index, SecurityAssociationState::Keyed);

        Ok(())
    }

    /// CCSDS 355.1-B-1 - 3.3.3.3.3.4 Execution of Rekey SA
    pub fn rekey(&mut self, security_parameter_index: u16, encryption_key_identifier: Option<Parameters::KeyIdentifier>, authentication_key_identifier: Option<Parameters::KeyIdentifier>, anti_replay_sequence_number: &[u8], initialization_vector: Option<&[u8]>) -> Result<(), SecurityAssociationDataBaseError> {
        if let Err(security_association_data_base_error) = self.check_state(security_parameter_index, SecurityAssociationState::Unkeyed) {
            return Err(security_association_data_base_error);
        }

        let security_association = match self.security_association_mut(security_parameter_index) {
            Some(security_association) => security_association,
            None => return Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
        };

        if let Some(initialization_vector) = initialization_vector
            && initialization_vector.len() != security_association.length_initialization_vector
        {
            return Err(SecurityAssociationDataBaseError::InvalidLength);
        }

        let previous_state = security_association.state;

        if let Some(authentication) = &mut security_association.authentication {
            authentication.authentication_key_identifier = authentication_key_identifier;
        }

        if let Some(encryption) = &mut security_association.encryption {
            encryption.encryption_key_identifier = encryption_key_identifier;
        }

        security_association.state = SecurityAssociationState::Keyed;

        if let Err(security_association_error) = security_association.validate() {
            if let Some(authentication) = &mut security_association.authentication {
                authentication.authentication_key_identifier = None;
            }

            if let Some(encryption) = &mut security_association.encryption {
                encryption.encryption_key_identifier = None;
            }

            security_association.state = previous_state;

            return Err(SecurityAssociationDataBaseError::SecurityAssociationError(security_association_error));
        }

        security_association.state = previous_state;

        if let Some(initialization_vector) = initialization_vector {
            security_association.managed_initialization_vector_mut().copy_from_slice(initialization_vector);
        }

        if security_association.service_type.authentication()
            && let Err(security_association_data_base_error) = write_anti_replay_sequence_number(security_association, anti_replay_sequence_number)
        {
            return Err(security_association_data_base_error);
        }

        self.transition(security_parameter_index, SecurityAssociationState::Keyed);

        Ok(())
    }

    /// CCSDS 355.1-B-1 - 3.3.3.4.3.4 Execution of Expire SA
    pub fn expire(&mut self, security_parameter_index: u16) -> Result<(), SecurityAssociationDataBaseError> {
        if let Err(security_association_data_base_error) = self.check_state(security_parameter_index, SecurityAssociationState::Keyed) {
            return Err(security_association_data_base_error);
        }

        if let Some(security_association) = self.security_association_mut(security_parameter_index) {
            if let Some(authentication) = &mut security_association.authentication {
                authentication.authentication_key_identifier = None;
            }

            if let Some(encryption) = &mut security_association.encryption {
                encryption.encryption_key_identifier = None;
            }
        }

        self.transition(security_parameter_index, SecurityAssociationState::Unkeyed);

        Ok(())
    }

    /// CCSDS 355.1-B-1 - 3.3.3.5.3.4 Execution of Create SA
    pub fn create(&mut self, mut security_association: SecurityAssociation<'c, Parameters>) -> Result<(), SecurityAssociationDataBaseError> {
        security_association.state = SecurityAssociationState::Unkeyed;
        security_association.previous_state = Some(SecurityAssociationState::Null);

        self.insert(security_association)
    }

    /// CCSDS 355.1-B-1 - 3.3.3.6.3.4 Execution of Delete SA Request (Recipient)
    pub fn delete(&mut self, security_parameter_index: u16) -> Result<SecurityAssociation<'c, Parameters>, SecurityAssociationDataBaseError> {
        if let Err(security_association_data_base_error) = self.check_state(security_parameter_index, SecurityAssociationState::Unkeyed) {
            return Err(security_association_data_base_error);
        }

        self.remove(security_parameter_index)
    }

    /// CCSDS 355.1-B-1 - 3.3.3.7.3.4 Execution of Set ARSN
    pub fn set_anti_replay_sequence_number(&mut self, security_parameter_index: u16, anti_replay_sequence_number: &[u8]) -> Result<(), SecurityAssociationDataBaseError> {
        match self.security_association_mut(security_parameter_index) {
            Some(security_association) if security_association.service_type.authentication() => write_anti_replay_sequence_number(security_association, anti_replay_sequence_number),
            Some(_) => Err(SecurityAssociationDataBaseError::InvalidSecurityAssociationServiceType),
            None => Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
        }
    }

    /// CCSDS 355.1-B-1 - 3.3.3.8.3.4 Execution of Set ARSNW
    pub fn set_anti_replay_sequence_number_window(&mut self, security_parameter_index: u16, anti_replay_sequence_number_window: &[u8]) -> Result<(), SecurityAssociationDataBaseError> {
        if anti_replay_sequence_number_window.len() > LENGTH_SEQUENCE_NUMBER_MAXIMUM {
            return Err(SecurityAssociationDataBaseError::InvalidLength);
        }

        let sequence_window = anti_replay_sequence_number_window.iter().fold(0u64, |sequence_window, octet| (sequence_window << 8) | u64::from(*octet));

        match self.security_association_mut(security_parameter_index) {
            Some(security_association) => match &mut security_association.authentication {
                Some(authentication) => {
                    authentication.sequence_window = sequence_window;

                    Ok(())
                },
                None => Err(SecurityAssociationDataBaseError::InvalidSecurityAssociationServiceType),
            },
            None => Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
        }
    }

    /// CCSDS 355.1-B-1 - 5.5.1.10.3 SA Status Request Reply PDU
    pub fn status(&self, security_parameter_index: u16) -> Result<u8, SecurityAssociationDataBaseError> {
        match self.security_association(security_parameter_index) {
            Some(security_association) => match security_association.previous_state {
                Some(previous_state) => Ok((u8::from(previous_state) << 2) | u8::from(security_association.state)),
                None => Ok(u8::from(security_association.state)),
            },
            None => Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
        }
    }

    /// CCSDS 355.1-B-1 - 5.5.1.11.3 Read Anti-Replay Sequence Number Reply PDU
    pub fn anti_replay_sequence_number(&self, security_parameter_index: u16, buffer: &mut [u8]) -> Result<usize, SecurityAssociationDataBaseError> {
        let security_association = match self.security_association(security_parameter_index) {
            Some(security_association) => security_association,
            None => return Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
        };

        let authentication = match &security_association.authentication {
            Some(authentication) => authentication,
            None => return Err(SecurityAssociationDataBaseError::InvalidSecurityAssociationServiceType),
        };

        let (sequence_number_octets, sequence_number_start, sequence_number_end) = sequence_number_octets(authentication.sequence_number, security_association.length_sequence_number);

        let anti_replay_sequence_number = if security_association.sequence_number_in_initialization_vector() {
            security_association.managed_initialization_vector()
        } else {
            &sequence_number_octets[sequence_number_start..sequence_number_end]
        };

        let anti_replay_sequence_number_start = 0usize;
        let anti_replay_sequence_number_end = anti_replay_sequence_number_start + anti_replay_sequence_number.len();

        match buffer.get_mut(anti_replay_sequence_number_start..anti_replay_sequence_number_end) {
            Some(buffer) => {
                buffer.copy_from_slice(anti_replay_sequence_number);

                Ok(anti_replay_sequence_number.len())
            },
            None => Err(SecurityAssociationDataBaseError::InvalidLength),
        }
    }

    /// CCSDS 355.0-B-2 - 4.1.1.2 Security Parameter Index
    pub fn security_association(&self, security_parameter_index: u16) -> Option<&SecurityAssociation<'c, Parameters>> {
        self.security_associations.iter().flatten().find(|security_association| security_association.security_parameter_index == security_parameter_index)
    }

    /// CCSDS 355.0-B-2 - 4.1.1.2 Security Parameter Index
    pub fn security_association_mut(&mut self, security_parameter_index: u16) -> Option<&mut SecurityAssociation<'c, Parameters>> {
        self.security_associations.iter_mut().flatten().find(|security_association| security_association.security_parameter_index == security_parameter_index)
    }

    /// CCSDS 355.0-B-2 - 4.2.2.2 Security Association Context
    pub fn applies(&self, security_parameter_index: u16, global_virtual_channel_identifier: &Parameters::GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&Parameters::GlobalMultiplexerAccessPointIdentifier>) -> bool {
        self.security_association_contexts.iter().flatten().any(|(context_security_parameter_index, context)| *context_security_parameter_index == security_parameter_index && context.matches(global_virtual_channel_identifier, global_multiplexer_access_point_identifier))
    }

    /// CCSDS 355.0-B-2 - 4.2.3.2 General
    pub fn operational_security_association_mut(&mut self, global_virtual_channel_identifier: &Parameters::GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&Parameters::GlobalMultiplexerAccessPointIdentifier>) -> Option<&mut SecurityAssociation<'c, Parameters>> {
        let security_parameter_index = match self.security_association_contexts.iter().flatten().find(|(_, context)| context.matches(global_virtual_channel_identifier, global_multiplexer_access_point_identifier)) {
            Some((security_parameter_index, _)) => *security_parameter_index,
            None => return None,
        };

        match self.security_association_mut(security_parameter_index) {
            Some(security_association) if security_association.state == SecurityAssociationState::Operational => Some(security_association),
            Some(_) => None,
            None => None,
        }
    }

    /// CCSDS 355.1-B-1 - 5.5.1.1 Overview
    fn check_state(&self, security_parameter_index: u16, state: SecurityAssociationState) -> Result<(), SecurityAssociationDataBaseError> {
        match self.security_association(security_parameter_index) {
            Some(security_association) if security_association.state == state => Ok(()),
            Some(_) => Err(SecurityAssociationDataBaseError::InvalidSecurityAssociationState),
            None => Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
        }
    }

    /// CCSDS 355.1-B-1 - 5.5.1.1 Overview
    fn transition(&mut self, security_parameter_index: u16, state: SecurityAssociationState) {
        if let Some(security_association) = self.security_association_mut(security_parameter_index) {
            security_association.previous_state = Some(security_association.state);
            security_association.state = state;
        }
    }

    /// CCSDS 355.1-B-1 - 3.3.3.2.3.4 Execution of Stop SA
    fn remove_contexts(&mut self, security_parameter_index: u16) {
        for slot in self.security_association_contexts.iter_mut() {
            if matches!(slot, Some((context_security_parameter_index, _)) if *context_security_parameter_index == security_parameter_index) {
                *slot = None;
            }
        }
    }
}

/// CCSDS 355.1-B-1 - 3.3.3.7.3.4 Execution of Set ARSN
fn write_anti_replay_sequence_number<Parameters: SpaceDataLinkSecurityParameters>(security_association: &mut SecurityAssociation<'_, Parameters>, anti_replay_sequence_number: &[u8]) -> Result<(), SecurityAssociationDataBaseError> {
    if security_association.sequence_number_in_initialization_vector() {
        if anti_replay_sequence_number.len() != security_association.length_initialization_vector {
            return Err(SecurityAssociationDataBaseError::InvalidLength);
        }

        security_association.managed_initialization_vector_mut().copy_from_slice(anti_replay_sequence_number);

        return Ok(());
    }

    if anti_replay_sequence_number.len() != security_association.length_sequence_number {
        return Err(SecurityAssociationDataBaseError::InvalidLength);
    }

    match &mut security_association.authentication {
        Some(authentication) => {
            authentication.sequence_number = anti_replay_sequence_number.iter().fold(0u64, |sequence_number, octet| (sequence_number << 8) | u64::from(*octet));

            Ok(())
        },
        None => Err(SecurityAssociationDataBaseError::InvalidSecurityAssociationServiceType),
    }
}

#[cfg(test)]
mod test {
    use crate::service::security_association_management_service::SecurityAssociationContext;
    use crate::service::security_association_management_service::SecurityAssociationDataBaseError;
    use crate::service::security_association_management_service::SecurityAssociationServiceType;
    use crate::service::security_association_management_service::SecurityAssociationState;
    use crate::service::security_association_management_service::security_association::SecurityAssociation;
    use crate::service::security_association_management_service::security_association::SecurityAssociationError;
    use crate::service::security_association_management_service::security_association::test::AUTHENTICATION_KEY_IDENTIFIER;
    use crate::service::security_association_management_service::security_association::test::security_association;
    use crate::service::security_association_management_service::security_association_data_base::End;
    use crate::service::security_association_management_service::security_association_data_base::SecurityAssociationDataBase;
    use crate::service::security_association_management_service::test::TestParameters;

    const CONTEXT: [SecurityAssociationContext<TestParameters>; 1] = [SecurityAssociationContext::GlobalVirtualChannelIdentifier(7)];

    #[test]
    fn starts_and_stops_security_associations() {
        let mut security_associations: [Option<SecurityAssociation<'static, TestParameters>>; 2] = [None, None];
        let mut security_association_contexts = [None; 2];
        let mut security_association_data_base = SecurityAssociationDataBase::new(End::Sending, &mut security_associations, &mut security_association_contexts);

        assert_eq!(security_association_data_base.insert(security_association(1, SecurityAssociationServiceType::Authentication)), Ok(()));
        assert_eq!(security_association_data_base.insert(security_association(2, SecurityAssociationServiceType::Encryption)), Ok(()));
        assert_eq!(security_association_data_base.start(1, &[]), Err(SecurityAssociationDataBaseError::EmptySecurityAssociationContext));
        assert_eq!(security_association_data_base.start(1, &CONTEXT), Ok(()));
        assert_eq!(security_association_data_base.start(1, &CONTEXT), Err(SecurityAssociationDataBaseError::InvalidSecurityAssociationState));
        assert_eq!(security_association_data_base.start(2, &CONTEXT), Err(SecurityAssociationDataBaseError::ConflictingActiveSecurityAssociation));
        assert!(security_association_data_base.applies(1, &7, None));
        assert_eq!(security_association_data_base.operational_security_association_mut(&7, None).map(|security_association| security_association.security_parameter_index), Some(1));
        assert_eq!(security_association_data_base.status(1), Ok(0b1011));
        assert_eq!(security_association_data_base.stop(1), Ok(()));
        assert_eq!(security_association_data_base.status(1), Ok(0b1110));
        assert!(security_association_data_base.operational_security_association_mut(&7, None).is_none());
        assert_eq!(security_association_data_base.start(2, &CONTEXT), Ok(()));
        assert_eq!(security_association_data_base.stop(1), Err(SecurityAssociationDataBaseError::InvalidSecurityAssociationState));
        assert_eq!(security_association_data_base.stop(9), Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex));
    }

    #[test]
    fn permits_overlapping_operational_security_associations_at_receiving_end() {
        let mut security_associations: [Option<SecurityAssociation<'static, TestParameters>>; 2] = [None, None];
        let mut security_association_contexts = [None; 2];
        let mut security_association_data_base = SecurityAssociationDataBase::new(End::Receiving, &mut security_associations, &mut security_association_contexts);

        assert_eq!(security_association_data_base.insert(security_association(1, SecurityAssociationServiceType::Authentication)), Ok(()));
        assert_eq!(security_association_data_base.insert(security_association(2, SecurityAssociationServiceType::Encryption)), Ok(()));
        assert_eq!(security_association_data_base.start(1, &CONTEXT), Ok(()));
        assert_eq!(security_association_data_base.start(2, &CONTEXT), Ok(()));
        assert_eq!(security_association_data_base.start(2, &CONTEXT), Err(SecurityAssociationDataBaseError::InvalidSecurityAssociationState));
    }

    #[test]
    fn creates_rekeys_expires_and_deletes_security_associations() {
        let mut security_associations: [Option<SecurityAssociation<'static, TestParameters>>; 1] = [None];
        let mut security_association_contexts = [None; 1];
        let mut security_association_data_base = SecurityAssociationDataBase::new(End::Sending, &mut security_associations, &mut security_association_contexts);
        let mut created_security_association = security_association(3, SecurityAssociationServiceType::Authentication);

        created_security_association.authentication = created_security_association.authentication.map(|mut authentication| {
            authentication.authentication_key_identifier = None;
            authentication
        });

        assert_eq!(security_association_data_base.create(created_security_association), Ok(()));
        assert_eq!(security_association_data_base.status(3), Ok(0b0001));
        assert_eq!(security_association_data_base.rekey(3, None, None, &[0, 0, 0, 5], None), Err(SecurityAssociationDataBaseError::SecurityAssociationError(SecurityAssociationError::MissingKeyIdentifier)));
        assert_eq!(security_association_data_base.rekey(3, None, Some(AUTHENTICATION_KEY_IDENTIFIER), &[0, 0, 0, 5], Some(&[1, 2, 3])), Err(SecurityAssociationDataBaseError::InvalidLength));
        assert_eq!(security_association_data_base.rekey(3, None, Some(AUTHENTICATION_KEY_IDENTIFIER), &[0, 0, 0, 5], Some(&[1, 2])), Ok(()));
        assert_eq!(security_association_data_base.status(3), Ok(0b0110));

        let mut anti_replay_sequence_number = [0u8; 8];

        assert_eq!(security_association_data_base.anti_replay_sequence_number(3, &mut anti_replay_sequence_number), Ok(4));
        assert_eq!(anti_replay_sequence_number[..4], [0, 0, 0, 5]);
        assert_eq!(security_association_data_base.delete(3).err(), Some(SecurityAssociationDataBaseError::InvalidSecurityAssociationState));
        assert_eq!(security_association_data_base.expire(3), Ok(()));
        assert_eq!(security_association_data_base.status(3), Ok(0b1001));
        assert_eq!(security_association_data_base.security_association(3).and_then(|security_association| security_association.authentication_key()), None);
        assert_eq!(security_association_data_base.delete(3).map(|security_association| security_association.security_parameter_index).ok(), Some(3));
        assert!(security_association_data_base.security_association(3).is_none());
    }

    #[test]
    fn sets_anti_replay_sequence_numbers_and_windows() {
        let mut security_associations: [Option<SecurityAssociation<'static, TestParameters>>; 2] = [None, None];
        let mut security_association_contexts = [None; 1];
        let mut security_association_data_base = SecurityAssociationDataBase::new(End::Sending, &mut security_associations, &mut security_association_contexts);
        let mut anti_replay_sequence_number = [0u8; 8];

        assert_eq!(security_association_data_base.insert(security_association(1, SecurityAssociationServiceType::Authentication)), Ok(()));
        assert_eq!(security_association_data_base.insert(security_association(2, SecurityAssociationServiceType::Encryption)), Ok(()));
        assert_eq!(security_association_data_base.set_anti_replay_sequence_number(1, &[0, 0, 1, 0]), Ok(()));
        assert_eq!(security_association_data_base.set_anti_replay_sequence_number(1, &[1, 0]), Err(SecurityAssociationDataBaseError::InvalidLength));
        assert_eq!(security_association_data_base.set_anti_replay_sequence_number(2, &[0, 0, 1, 0]), Err(SecurityAssociationDataBaseError::InvalidSecurityAssociationServiceType));
        assert_eq!(security_association_data_base.anti_replay_sequence_number(1, &mut anti_replay_sequence_number), Ok(4));
        assert_eq!(anti_replay_sequence_number[..4], [0, 0, 1, 0]);
        assert_eq!(security_association_data_base.set_anti_replay_sequence_number_window(1, &[0, 9]), Ok(()));
        assert_eq!(security_association_data_base.security_association(1).and_then(|security_association| security_association.authentication.as_ref().map(|authentication| authentication.sequence_window)), Some(9));
        assert_eq!(security_association_data_base.set_anti_replay_sequence_number_window(2, &[9]), Err(SecurityAssociationDataBaseError::InvalidSecurityAssociationServiceType));
        assert_eq!(security_association_data_base.set_anti_replay_sequence_number_window(9, &[9]), Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex));
    }

    #[test]
    fn rejects_invalid_insertions() {
        let mut security_associations: [Option<SecurityAssociation<'static, TestParameters>>; 1] = [None];
        let mut security_association_contexts = [None; 1];
        let mut security_association_data_base = SecurityAssociationDataBase::new(End::Sending, &mut security_associations, &mut security_association_contexts);
        let mut operational_security_association = security_association(2, SecurityAssociationServiceType::Encryption);

        operational_security_association.state = SecurityAssociationState::Operational;

        assert_eq!(security_association_data_base.insert(security_association(0, SecurityAssociationServiceType::Encryption)), Err(SecurityAssociationDataBaseError::SecurityAssociationError(SecurityAssociationError::InvalidSecurityParameterIndex)));
        assert_eq!(security_association_data_base.insert(operational_security_association), Err(SecurityAssociationDataBaseError::InvalidSecurityAssociationState));
        assert_eq!(security_association_data_base.insert(security_association(1, SecurityAssociationServiceType::Encryption)), Ok(()));
        assert_eq!(security_association_data_base.insert(security_association(1, SecurityAssociationServiceType::Encryption)), Err(SecurityAssociationDataBaseError::DuplicateSecurityParameterIndex));
        assert_eq!(security_association_data_base.insert(security_association(3, SecurityAssociationServiceType::Encryption)), Err(SecurityAssociationDataBaseError::PoolFull));
        assert_eq!(security_association_data_base.start(1, &[SecurityAssociationContext::GlobalVirtualChannelIdentifier(7), SecurityAssociationContext::GlobalVirtualChannelIdentifier(8)]), Err(SecurityAssociationDataBaseError::PoolFull));
    }
}
