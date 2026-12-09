pub use crate::service::security_association_management_service::SecurityAssociationDataBaseError;
pub use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;
pub use crate::service::security_association_management_service::security_association::SecurityAssociation;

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
}

impl<'p, 'c, Parameters: SpaceDataLinkSecurityParameters> SecurityAssociationDataBase<'p, 'c, Parameters> {
    /// CCSDS 355.0-B-2 - 4.2.1 General
    pub fn new(end: End, security_associations: &'p mut [Option<SecurityAssociation<'c, Parameters>>]) -> Self {
        Self { end, security_associations }
    }

    /// CCSDS 355.0-B-2 - 4.2.2.1 General
    pub fn insert(&mut self, security_association: SecurityAssociation<'c, Parameters>) -> Result<(), SecurityAssociationDataBaseError> {
        if let Err(security_association_error) = security_association.validate() {
            return Err(SecurityAssociationDataBaseError::SecurityAssociationError(security_association_error));
        }

        if self.index(security_association.security_parameter_index).is_some() {
            return Err(SecurityAssociationDataBaseError::DuplicateSecurityParameterIndex);
        }

        if security_association.active && self.conflicts(&security_association) {
            return Err(SecurityAssociationDataBaseError::ConflictingActiveSecurityAssociation);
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
        match self.security_associations.iter_mut().find(|slot| matches!(slot, Some(security_association) if security_association.security_parameter_index == security_parameter_index)) {
            Some(slot) => {
                match slot.take() {
                    Some(security_association) => Ok(security_association),
                    None => Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
                }
            },
            None => Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
        }
    }

    /// CCSDS 355.0-B-2 - 2.3.1.5 Security Association Management
    pub fn activate(&mut self, security_parameter_index: u16) -> Result<(), SecurityAssociationDataBaseError> {
        let index = match self.index(security_parameter_index) {
            Some(index) => index,
            None => return Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
        };

        let conflicts = match self.security_associations.get(index) {
            Some(Some(security_association)) => self.conflicts(security_association),
            Some(None) => return Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
            None => return Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
        };

        if conflicts {
            return Err(SecurityAssociationDataBaseError::ConflictingActiveSecurityAssociation);
        }

        match self.security_association_mut(security_parameter_index) {
            Some(security_association) => {
                security_association.active = true;

                Ok(())
            },
            None => Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
        }
    }

    /// CCSDS 355.0-B-2 - 2.3.1.5 Security Association Management
    pub fn deactivate(&mut self, security_parameter_index: u16) -> Result<(), SecurityAssociationDataBaseError> {
        match self.security_association_mut(security_parameter_index) {
            Some(security_association) => {
                security_association.active = false;

                Ok(())
            },
            None => Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex),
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

    /// CCSDS 355.0-B-2 - 4.2.3.2 General
    pub fn active_security_association_mut(&mut self, global_virtual_channel_identifier: &Parameters::GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&Parameters::GlobalMultiplexerAccessPointIdentifier>) -> Option<&mut SecurityAssociation<'c, Parameters>> {
        self.security_associations.iter_mut().flatten().find(|security_association| {
            security_association.active && security_association.security_association_context.iter().any(|context| context.matches(global_virtual_channel_identifier, global_multiplexer_access_point_identifier))
        })
    }

    /// CCSDS 355.0-B-2 - 4.1.1.2 Security Parameter Index
    fn index(&self, security_parameter_index: u16) -> Option<usize> {
        self.security_associations.iter().position(|slot| matches!(slot, Some(security_association) if security_association.security_parameter_index == security_parameter_index))
    }

    /// CCSDS 355.0-B-2 - 4.2.2.2.2 SA Uniqueness on Virtual Channels and MAPs
    fn conflicts(&self, security_association: &SecurityAssociation<'c, Parameters>) -> bool {
        if self.end != End::Sending {
            return false;
        }

        self.security_associations.iter().flatten().any(|other| {
            other.active && other.security_parameter_index != security_association.security_parameter_index && other.security_association_context.iter().any(|other_context| security_association.security_association_context.iter().any(|context| context.overlaps(other_context)))
        })
    }
}

#[cfg(test)]
mod test {
    use crate::service::security_association_management_service::SecurityAssociationDataBaseError;
    use crate::service::security_association_management_service::SecurityAssociationServiceType;
    use crate::service::security_association_management_service::security_association::SecurityAssociation;
    use crate::service::security_association_management_service::security_association::SecurityAssociationError;
    use crate::service::security_association_management_service::security_association::test::security_association;
    use crate::service::security_association_management_service::security_association_data_base::End;
    use crate::service::security_association_management_service::security_association_data_base::SecurityAssociationDataBase;
    use crate::service::security_association_management_service::test::TestParameters;

    #[test]
    fn inserts_activates_and_removes_security_associations() {
        let mut security_associations: [Option<SecurityAssociation<'static, TestParameters>>; 2] = [None, None];
        let mut security_association_data_base = SecurityAssociationDataBase::new(End::Sending, &mut security_associations);
        let mut inactive_security_association = security_association(2, SecurityAssociationServiceType::Encryption);

        inactive_security_association.active = false;

        assert_eq!(security_association_data_base.insert(security_association(1, SecurityAssociationServiceType::Authentication)), Ok(()));
        assert_eq!(security_association_data_base.insert(inactive_security_association), Ok(()));
        assert_eq!(security_association_data_base.activate(2), Err(SecurityAssociationDataBaseError::ConflictingActiveSecurityAssociation));
        assert_eq!(security_association_data_base.deactivate(1), Ok(()));
        assert_eq!(security_association_data_base.activate(2), Ok(()));

        match security_association_data_base.active_security_association_mut(&7, None) {
            Some(security_association) => assert_eq!(security_association.security_parameter_index, 2),
            None => panic!("missing active security association"),
        }

        assert!(security_association_data_base.remove(1).is_ok());
        assert!(security_association_data_base.security_association(1).is_none());
        assert_eq!(security_association_data_base.remove(1).err(), Some(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex));
    }

    #[test]
    fn permits_overlapping_active_security_associations_at_receiving_end() {
        let mut security_associations: [Option<SecurityAssociation<'static, TestParameters>>; 2] = [None, None];
        let mut security_association_data_base = SecurityAssociationDataBase::new(End::Receiving, &mut security_associations);

        assert_eq!(security_association_data_base.insert(security_association(1, SecurityAssociationServiceType::Authentication)), Ok(()));
        assert_eq!(security_association_data_base.insert(security_association(2, SecurityAssociationServiceType::Encryption)), Ok(()));
    }

    #[test]
    fn rejects_invalid_insertions() {
        let mut security_associations: [Option<SecurityAssociation<'static, TestParameters>>; 1] = [None];
        let mut security_association_data_base = SecurityAssociationDataBase::new(End::Sending, &mut security_associations);

        assert_eq!(security_association_data_base.insert(security_association(0, SecurityAssociationServiceType::Encryption)), Err(SecurityAssociationDataBaseError::SecurityAssociationError(SecurityAssociationError::InvalidSecurityParameterIndex)));
        assert_eq!(security_association_data_base.insert(security_association(1, SecurityAssociationServiceType::Encryption)), Ok(()));
        assert_eq!(security_association_data_base.insert(security_association(1, SecurityAssociationServiceType::Encryption)), Err(SecurityAssociationDataBaseError::DuplicateSecurityParameterIndex));
        assert_eq!(security_association_data_base.insert(security_association(3, SecurityAssociationServiceType::Encryption)), Err(SecurityAssociationDataBaseError::ConflictingActiveSecurityAssociation));

        let mut inactive_security_association = security_association(3, SecurityAssociationServiceType::Encryption);

        inactive_security_association.active = false;
        assert_eq!(security_association_data_base.insert(inactive_security_association), Err(SecurityAssociationDataBaseError::PoolFull));
        assert_eq!(security_association_data_base.activate(9), Err(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex));
    }
}
