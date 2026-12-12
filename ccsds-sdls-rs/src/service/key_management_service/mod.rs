pub mod over_the_air_rekeying;
pub mod key_activation;
pub mod key_deactivation;
pub mod key_destruction;
pub mod key_verification;
pub mod key_inventory;

use ccsds_skm_rs::function::key::KeyState;

use crate::function::managed_parameters::ManagedParameters;
use crate::service::DataFieldReader;
use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::decode_key_identifier;
use crate::service::encode_key_identifier;
use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;

/// CCSDS 355.1-B-1 - 5.4.2.6.3.4 Key Inventory Reply PDU
pub const KEY_STATE_PRE_ACTIVATION: u64 = 0;

/// CCSDS 355.1-B-1 - 5.4.2.6.3.4 Key Inventory Reply PDU
pub const KEY_STATE_ACTIVE: u64 = 1;

/// CCSDS 355.1-B-1 - 5.4.2.6.3.4 Key Inventory Reply PDU
pub const KEY_STATE_DEACTIVATED: u64 = 2;

/// CCSDS 355.1-B-1 - 5.4.2.6.3.4 Key Inventory Reply PDU
pub const KEY_STATE_DESTROYED: u64 = 3;

/// CCSDS 355.1-B-1 - 5.4.2.6.3.4 Key Inventory Reply PDU
pub fn encode_key_state(key_state: KeyState) -> Result<u64, ExtendedProceduresDataFieldError> {
    match key_state {
        KeyState::PreActivation => Ok(KEY_STATE_PRE_ACTIVATION),
        KeyState::Active => Ok(KEY_STATE_ACTIVE),
        KeyState::Deactivated => Ok(KEY_STATE_DEACTIVATED),
        KeyState::Destroyed => Ok(KEY_STATE_DESTROYED),
        KeyState::Suspended => Err(ExtendedProceduresDataFieldError::InvalidKeyState),
    }
}

/// CCSDS 355.1-B-1 - 5.4.2.6.3.4 Key Inventory Reply PDU
pub fn decode_key_state(key_state: u64) -> Result<KeyState, ExtendedProceduresDataFieldError> {
    match key_state {
        KEY_STATE_PRE_ACTIVATION => Ok(KeyState::PreActivation),
        KEY_STATE_ACTIVE => Ok(KeyState::Active),
        KEY_STATE_DEACTIVATED => Ok(KeyState::Deactivated),
        KEY_STATE_DESTROYED => Ok(KeyState::Destroyed),
        _ => Err(ExtendedProceduresDataFieldError::InvalidKeyState),
    }
}

/// CCSDS 355.1-B-1 - 5.4.2.2.2.2 Key Activation Command PDU
pub(crate) fn decode_key_identifiers<'a, Parameters: SpaceDataLinkSecurityParameters>(data_field: &[u8], managed_parameters: &ManagedParameters, key_identifiers: &'a mut [Parameters::KeyIdentifier]) -> Result<&'a [Parameters::KeyIdentifier], ExtendedProceduresDataFieldError> {
    if data_field.is_empty() || !data_field.len().is_multiple_of(managed_parameters.key_identifier_length) {
        return Err(ExtendedProceduresDataFieldError::InvalidLength);
    }

    let number_of_key_identifiers = data_field.len() / managed_parameters.key_identifier_length;
    let mut data_field_reader = DataFieldReader::new(data_field);

    let key_identifiers = match key_identifiers.get_mut(..number_of_key_identifiers) {
        Some(key_identifiers) => key_identifiers,
        None => return Err(ExtendedProceduresDataFieldError::InsufficientBufferLength),
    };

    for key_identifier in key_identifiers.iter_mut() {
        *key_identifier = match data_field_reader.take(managed_parameters.key_identifier_length) {
            Ok(field) => match decode_key_identifier::<Parameters>(field) {
                Ok(decoded_key_identifier) => decoded_key_identifier,
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            },
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };
    }

    Ok(key_identifiers)
}

/// CCSDS 355.1-B-1 - 5.4.2.2.2.2 Key Activation Command PDU
pub(crate) fn encode_key_identifiers<Parameters: SpaceDataLinkSecurityParameters>(key_identifiers: &[Parameters::KeyIdentifier], managed_parameters: &ManagedParameters, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
    if key_identifiers.is_empty() {
        return Err(ExtendedProceduresDataFieldError::InvalidLength);
    }

    let mut data_field_writer = DataFieldWriter::new(data_field);

    for key_identifier in key_identifiers.iter() {
        match data_field_writer.take_mut(managed_parameters.key_identifier_length) {
            Ok(field) => {
                if let Err(extended_procedures_data_field_error) = encode_key_identifier::<Parameters>(*key_identifier, field) {
                    return Err(extended_procedures_data_field_error);
                }
            },
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        }
    }

    Ok(data_field_writer.position())
}

#[cfg(test)]
mod test {
    use ccsds_skm_rs::function::key::KeyState;

    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::key_management_service::decode_key_state;
    use crate::service::key_management_service::encode_key_state;

    #[test]
    fn encodes_and_decodes_key_states() {
        for key_state in [KeyState::PreActivation, KeyState::Active, KeyState::Deactivated, KeyState::Destroyed] {
            match encode_key_state(key_state) {
                Ok(encoded_key_state) => assert_eq!(decode_key_state(encoded_key_state), Ok(key_state)),
                Err(extended_procedures_data_field_error) => panic!("invalid key state: {:?}", extended_procedures_data_field_error),
            }
        }

        assert_eq!(encode_key_state(KeyState::Suspended), Err(ExtendedProceduresDataFieldError::InvalidKeyState));
        assert_eq!(decode_key_state(4), Err(ExtendedProceduresDataFieldError::InvalidKeyState));
    }
}
