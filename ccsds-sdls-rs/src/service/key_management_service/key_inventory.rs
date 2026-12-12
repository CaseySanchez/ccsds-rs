use ccsds_skm_rs::function::key::KeyState;

use crate::function::managed_parameters::ManagedParameters;
use crate::service::DataFieldReader;
use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::decode_key_identifier;
use crate::service::encode_key_identifier;
use crate::service::key_management_service::decode_key_state;
use crate::service::key_management_service::encode_key_state;
use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;

/// CCSDS 355.1-B-1 - 5.4.2.6.3.2 Key Inventory Reply PDU
pub const TOTAL_NUMBER_OF_KEY_IDENTIFIERS_RETURNED_LENGTH: usize = 2;

/// CCSDS 355.1-B-1 - 5.4.2.6.2 Key Inventory Command PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyInventoryCommand<Parameters: SpaceDataLinkSecurityParameters> {
    pub first_key_identifier: Parameters::KeyIdentifier,
    pub last_key_identifier: Parameters::KeyIdentifier,
}

impl<Parameters: SpaceDataLinkSecurityParameters> KeyInventoryCommand<Parameters> {
    /// CCSDS 355.1-B-1 - 5.4.2.6.2 Key Inventory Command PDU
    pub fn decode(data_field: &[u8], managed_parameters: &ManagedParameters) -> Result<Self, ExtendedProceduresDataFieldError> {
        let mut data_field_reader = DataFieldReader::new(data_field);
        let mut key_identifiers = [None, None];

        for key_identifier in key_identifiers.iter_mut() {
            *key_identifier = match data_field_reader.take(managed_parameters.key_identifier_length) {
                Ok(field) => match decode_key_identifier::<Parameters>(field) {
                    Ok(decoded_key_identifier) => Some(decoded_key_identifier),
                    Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
                },
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            };
        }

        if let Err(extended_procedures_data_field_error) = data_field_reader.finish() {
            return Err(extended_procedures_data_field_error);
        }

        match key_identifiers {
            [Some(first_key_identifier), Some(last_key_identifier)] => Ok(Self { first_key_identifier, last_key_identifier }),
            _ => unreachable!(),
        }
    }

    /// CCSDS 355.1-B-1 - 5.4.2.6.2 Key Inventory Command PDU
    pub fn encode(&self, managed_parameters: &ManagedParameters, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        let mut data_field_writer = DataFieldWriter::new(data_field);

        for key_identifier in [self.first_key_identifier, self.last_key_identifier] {
            match data_field_writer.take_mut(managed_parameters.key_identifier_length) {
                Ok(field) => {
                    if let Err(extended_procedures_data_field_error) = encode_key_identifier::<Parameters>(key_identifier, field) {
                        return Err(extended_procedures_data_field_error);
                    }
                },
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            }
        }

        Ok(data_field_writer.position())
    }
}

/// CCSDS 355.1-B-1 - 5.4.2.6.3 Key Inventory Reply PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyInventoryReply<'a, Parameters: SpaceDataLinkSecurityParameters> {
    pub key_identifiers: &'a [Parameters::KeyIdentifier],
    pub key_states: &'a [KeyState],
}

impl<'a, Parameters: SpaceDataLinkSecurityParameters> KeyInventoryReply<'a, Parameters> {
    /// CCSDS 355.1-B-1 - 5.4.2.6.3.3 Key Inventory Reply PDU
    pub fn total_number_of_key_identifiers_returned(&self) -> usize {
        self.key_identifiers.len()
    }

    /// CCSDS 355.1-B-1 - 5.4.2.6.3 Key Inventory Reply PDU
    pub fn decode(data_field: &[u8], managed_parameters: &ManagedParameters, key_identifiers: &'a mut [Parameters::KeyIdentifier], key_states: &'a mut [KeyState]) -> Result<Self, ExtendedProceduresDataFieldError> {
        let mut data_field_reader = DataFieldReader::new(data_field);

        let total_number_of_key_identifiers_returned = match data_field_reader.take_unsigned(TOTAL_NUMBER_OF_KEY_IDENTIFIERS_RETURNED_LENGTH) {
            Ok(total_number_of_key_identifiers_returned) => total_number_of_key_identifiers_returned,
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        let total_number_of_key_identifiers_returned = match usize::try_from(total_number_of_key_identifiers_returned) {
            Ok(total_number_of_key_identifiers_returned) => total_number_of_key_identifiers_returned,
            Err(_) => return Err(ExtendedProceduresDataFieldError::InvalidValue),
        };

        let (key_identifiers, key_states) = match (key_identifiers.get_mut(..total_number_of_key_identifiers_returned), key_states.get_mut(..total_number_of_key_identifiers_returned)) {
            (Some(key_identifiers), Some(key_states)) => (key_identifiers, key_states),
            _ => return Err(ExtendedProceduresDataFieldError::InsufficientBufferLength),
        };

        for (key_identifier, key_state) in key_identifiers.iter_mut().zip(key_states.iter_mut()) {
            *key_identifier = match data_field_reader.take(managed_parameters.key_identifier_length) {
                Ok(field) => match decode_key_identifier::<Parameters>(field) {
                    Ok(decoded_key_identifier) => decoded_key_identifier,
                    Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
                },
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            };

            *key_state = match data_field_reader.take_unsigned(managed_parameters.key_state_length) {
                Ok(encoded_key_state) => match decode_key_state(encoded_key_state) {
                    Ok(decoded_key_state) => decoded_key_state,
                    Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
                },
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            };
        }

        if let Err(extended_procedures_data_field_error) = data_field_reader.finish() {
            return Err(extended_procedures_data_field_error);
        }

        Ok(Self { key_identifiers, key_states })
    }

    /// CCSDS 355.1-B-1 - 5.4.2.6.3 Key Inventory Reply PDU
    pub fn encode(&self, managed_parameters: &ManagedParameters, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        if self.key_identifiers.len() != self.key_states.len() {
            return Err(ExtendedProceduresDataFieldError::InvalidLength);
        }

        let mut data_field_writer = DataFieldWriter::new(data_field);
        let total_number_of_key_identifiers_returned = self.key_identifiers.len() as u64;

        if let Err(extended_procedures_data_field_error) = data_field_writer.put_unsigned(total_number_of_key_identifiers_returned, TOTAL_NUMBER_OF_KEY_IDENTIFIERS_RETURNED_LENGTH) {
            return Err(extended_procedures_data_field_error);
        }

        for (key_identifier, key_state) in self.key_identifiers.iter().zip(self.key_states.iter()) {
            match data_field_writer.take_mut(managed_parameters.key_identifier_length) {
                Ok(field) => {
                    if let Err(extended_procedures_data_field_error) = encode_key_identifier::<Parameters>(*key_identifier, field) {
                        return Err(extended_procedures_data_field_error);
                    }
                },
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            }

            let encoded_key_state = match encode_key_state(*key_state) {
                Ok(encoded_key_state) => encoded_key_state,
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            };

            if let Err(extended_procedures_data_field_error) = data_field_writer.put_unsigned(encoded_key_state, managed_parameters.key_state_length) {
                return Err(extended_procedures_data_field_error);
            }
        }

        Ok(data_field_writer.position())
    }
}

#[cfg(test)]
mod test {
    use ccsds_skm_rs::function::key::KeyState;

    use crate::function::managed_parameters::test::managed_parameters;
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::key_management_service::key_inventory::KeyInventoryCommand;
    use crate::service::key_management_service::key_inventory::KeyInventoryReply;
    use crate::service::security_association_management_service::test::TestParameters;

    #[test]
    fn encodes_and_decodes_key_inventory_command() {
        let managed_parameters = managed_parameters();
        let mut data_field = [0u8; 4];
        let key_inventory_command = KeyInventoryCommand::<TestParameters> { first_key_identifier: 1, last_key_identifier: 0x0203 };

        assert_eq!(key_inventory_command.encode(&managed_parameters, &mut data_field), Ok(4));
        assert_eq!(data_field, [0, 1, 2, 3]);
        assert_eq!(KeyInventoryCommand::<TestParameters>::decode(&data_field, &managed_parameters), Ok(key_inventory_command));
        assert_eq!(KeyInventoryCommand::<TestParameters>::decode(&[0, 1, 2], &managed_parameters).err(), Some(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(KeyInventoryCommand::<TestParameters>::decode(&[0, 1, 2, 3, 4], &managed_parameters).err(), Some(ExtendedProceduresDataFieldError::InvalidLength));
    }

    #[test]
    fn encodes_and_decodes_key_inventory_reply() {
        let managed_parameters = managed_parameters();
        let mut data_field = [0u8; 8];
        let mut key_identifiers = [0u16; 2];
        let mut key_states = [KeyState::Destroyed; 2];
        let key_inventory_reply = KeyInventoryReply::<TestParameters> { key_identifiers: &[1, 2], key_states: &[KeyState::Active, KeyState::Deactivated] };

        assert_eq!(key_inventory_reply.encode(&managed_parameters, &mut data_field), Ok(8));
        assert_eq!(data_field, [0, 2, 0, 1, 1, 0, 2, 2]);
        assert_eq!(key_inventory_reply.total_number_of_key_identifiers_returned(), 2);
        assert_eq!(KeyInventoryReply::<TestParameters>::decode(&data_field, &managed_parameters, &mut key_identifiers, &mut key_states), Ok(key_inventory_reply));
    }

    #[test]
    fn rejects_invalid_key_inventory_replies() {
        let managed_parameters = managed_parameters();
        let mut key_identifiers = [0u16; 1];
        let mut key_states = [KeyState::Destroyed; 1];

        assert_eq!(KeyInventoryReply::<TestParameters>::decode(&[0, 2, 0, 1, 1, 0, 2, 2], &managed_parameters, &mut key_identifiers, &mut key_states).err(), Some(ExtendedProceduresDataFieldError::InsufficientBufferLength));
        assert_eq!(KeyInventoryReply::<TestParameters>::decode(&[0, 1, 0, 1, 9], &managed_parameters, &mut key_identifiers, &mut key_states).err(), Some(ExtendedProceduresDataFieldError::InvalidKeyState));
        assert_eq!(KeyInventoryReply::<TestParameters>::decode(&[0, 1, 0, 1, 1, 0], &managed_parameters, &mut key_identifiers, &mut key_states).err(), Some(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(KeyInventoryReply::<TestParameters> { key_identifiers: &[1], key_states: &[KeyState::Suspended] }.encode(&managed_parameters, &mut [0u8; 8]), Err(ExtendedProceduresDataFieldError::InvalidKeyState));
    }
}
