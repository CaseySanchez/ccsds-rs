use crate::function::managed_parameters::ManagedParameters;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::key_management_service::decode_key_identifiers;
use crate::service::key_management_service::encode_key_identifiers;
use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;

/// CCSDS 355.1-B-1 - 5.4.2.3.2 Key Deactivation Command PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyDeactivationCommand<'a, Parameters: SpaceDataLinkSecurityParameters> {
    pub key_identifiers: &'a [Parameters::KeyIdentifier],
}

impl<'a, Parameters: SpaceDataLinkSecurityParameters> KeyDeactivationCommand<'a, Parameters> {
    /// CCSDS 355.1-B-1 - 5.4.2.3.2 Key Deactivation Command PDU
    pub fn decode(data_field: &[u8], managed_parameters: &ManagedParameters, key_identifiers: &'a mut [Parameters::KeyIdentifier]) -> Result<Self, ExtendedProceduresDataFieldError> {
        match decode_key_identifiers::<Parameters>(data_field, managed_parameters, key_identifiers) {
            Ok(key_identifiers) => Ok(Self { key_identifiers }),
            Err(extended_procedures_data_field_error) => Err(extended_procedures_data_field_error),
        }
    }

    /// CCSDS 355.1-B-1 - 5.4.2.3.2 Key Deactivation Command PDU
    pub fn encode(&self, managed_parameters: &ManagedParameters, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        encode_key_identifiers::<Parameters>(self.key_identifiers, managed_parameters, data_field)
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::test::managed_parameters;
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::key_management_service::key_deactivation::KeyDeactivationCommand;
    use crate::service::security_association_management_service::test::TestParameters;

    #[test]
    fn encodes_and_decodes_key_identifiers() {
        let managed_parameters = managed_parameters();
        let mut data_field = [0u8; 8];
        let mut key_identifiers = [0u16; 4];

        assert_eq!(KeyDeactivationCommand::<TestParameters> { key_identifiers: &[0x0102, 0x0304] }.encode(&managed_parameters, &mut data_field), Ok(4));
        assert_eq!(data_field[..4], [0x01, 0x02, 0x03, 0x04]);
        assert_eq!(KeyDeactivationCommand::<TestParameters>::decode(&data_field[..4], &managed_parameters, &mut key_identifiers).map(|command| command.key_identifiers), Ok(&[0x0102u16, 0x0304][..]));
    }

    #[test]
    fn rejects_invalid_data_fields() {
        let managed_parameters = managed_parameters();
        let mut key_identifiers = [0u16; 1];

        assert_eq!(KeyDeactivationCommand::<TestParameters>::decode(&[], &managed_parameters, &mut key_identifiers).err(), Some(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(KeyDeactivationCommand::<TestParameters>::decode(&[1, 2, 3], &managed_parameters, &mut key_identifiers).err(), Some(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(KeyDeactivationCommand::<TestParameters>::decode(&[1, 2, 3, 4], &managed_parameters, &mut key_identifiers).err(), Some(ExtendedProceduresDataFieldError::InsufficientBufferLength));
        assert_eq!(KeyDeactivationCommand::<TestParameters> { key_identifiers: &[] }.encode(&managed_parameters, &mut [0u8; 2]), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(KeyDeactivationCommand::<TestParameters> { key_identifiers: &[1] }.encode(&managed_parameters, &mut [0u8; 1]), Err(ExtendedProceduresDataFieldError::InsufficientBufferLength));
    }
}
