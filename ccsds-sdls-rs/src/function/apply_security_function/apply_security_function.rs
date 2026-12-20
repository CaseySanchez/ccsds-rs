pub use crate::function::CryptographicFunction;
pub use crate::function::apply_security_function::ApplySecurityFunctionError;
pub use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;
pub use crate::service::security_association_management_service::security_association_data_base::SecurityAssociationDataBase;

use core::cell::RefCell;

use ccsds_skm_rs::function::key::CryptographicOperation;
use ccsds_skm_rs::function::key_store::key_store::KeyStore;

use crate::function::authentication_payload;
use crate::function::increment_initialization_vector;
use crate::function::increment_sequence_number;
use crate::function::sequence_number_octets;
use crate::function::session_key;
use crate::protocol_data_unit::security_header::SecurityHeaderError;
use crate::protocol_data_unit::security_header::security_header_mut::SecurityHeaderMut;
use crate::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH;
use crate::protocol_data_unit::security_trailer::security_trailer_mut::SecurityTrailerMut;
use crate::service::security_association_management_service::LENGTH_INITIALIZATION_VECTOR_MAXIMUM;
use crate::service::security_association_management_service::SecurityAssociationServiceType;
use crate::service::security_association_management_service::security_association::SecurityAssociation;

/// CCSDS 355.0-B-2 - 3.2 Function at the Sending End
pub struct ApplySecurityFunction<'p, 'c, 's, 'k, 'm, Parameters: SpaceDataLinkSecurityParameters, Cryptography> {
    pub security_association_data_base: SecurityAssociationDataBase<'p, 'c, Parameters>,
    pub key_store: &'s RefCell<KeyStore<'k, 'm, Parameters>>,
    pub cryptographic_function: Cryptography,
    pub authentication_payload_buffer: &'s mut [u8],
}

impl<'p, 'c, 's, 'k, 'm, Parameters, Cryptography> ApplySecurityFunction<'p, 'c, 's, 'k, 'm, Parameters, Cryptography>
where
    Parameters: SpaceDataLinkSecurityParameters,
    Cryptography: CryptographicFunction<Parameters>,
{
    /// CCSDS 355.0-B-2 - 3.2 Function at the Sending End
    pub fn new(security_association_data_base: SecurityAssociationDataBase<'p, 'c, Parameters>, key_store: &'s RefCell<KeyStore<'k, 'm, Parameters>>, cryptographic_function: Cryptography, authentication_payload_buffer: &'s mut [u8]) -> Self {
        Self {
            security_association_data_base,
            key_store,
            cryptographic_function,
            authentication_payload_buffer,
        }
    }

    /// CCSDS 355.0-B-2 - 4.2.3 Sending Procedures
    pub fn apply_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, transfer_frame_data_field_end: usize, global_virtual_channel_identifier: &Parameters::GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&Parameters::GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], ApplySecurityFunctionError<Cryptography::Error>> {
        let security_association = match self.security_association_data_base.operational_security_association_mut(global_virtual_channel_identifier, global_multiplexer_access_point_identifier) {
            Some(security_association) => security_association,
            None => return Err(ApplySecurityFunctionError::NoActiveSecurityAssociation),
        };

        let security_header_end = security_header_start + security_association.security_header_lengths().security_header_length();
        let transfer_frame_data_field_start = security_header_end;
        let security_trailer_start = transfer_frame_data_field_end;
        let security_trailer_end = security_trailer_start + security_association.length_message_authentication_code;

        if transfer_frame_data_field_start > transfer_frame_data_field_end || security_trailer_end > transfer_frame.len() {
            return Err(ApplySecurityFunctionError::InvalidLength);
        }

        let key_store = match self.key_store.try_borrow() {
            Ok(key_store) => key_store,
            Err(_) => return Err(ApplySecurityFunctionError::KeyStoreUnavailable),
        };

        let encryption_key = if security_association.service_type.encryption() {
            match session_key(&key_store, security_association.encryption_key(), CryptographicOperation::ProtectionOfNewInformation) {
                Ok(encryption_key) => encryption_key,
                Err(key_store_error) => return Err(ApplySecurityFunctionError::KeyStoreError(key_store_error)),
            }
        } else {
            &[]
        };

        let authentication_key = if security_association.service_type.authentication() {
            match session_key(&key_store, security_association.authentication_key(), CryptographicOperation::ProtectionOfNewInformation) {
                Ok(authentication_key) => authentication_key,
                Err(key_store_error) => return Err(ApplySecurityFunctionError::KeyStoreError(key_store_error)),
            }
        } else {
            &[]
        };

        let mut initialization_vector = [0u8; LENGTH_INITIALIZATION_VECTOR_MAXIMUM];
        let initialization_vector_start = 0usize;
        let initialization_vector_end = initialization_vector_start + security_association.length_initialization_vector;

        initialization_vector[initialization_vector_start..initialization_vector_end].copy_from_slice(security_association.managed_initialization_vector());

        if security_association.sequence_number_in_initialization_vector() {
            increment_initialization_vector(&mut initialization_vector[initialization_vector_start..initialization_vector_end]);
        } else if initialization_vector_start != initialization_vector_end
            && let Err(cryptographic_function_error) = self.cryptographic_function.update_initialization_vector(security_association, &mut initialization_vector[initialization_vector_start..initialization_vector_end])
        {
            return Err(ApplySecurityFunctionError::CryptographicFunctionError(cryptographic_function_error));
        }

        security_association.managed_initialization_vector_mut().copy_from_slice(&initialization_vector[initialization_vector_start..initialization_vector_end]);

        if let Some(authentication) = &mut security_association.authentication
            && security_association.length_sequence_number != 0
        {
            authentication.sequence_number = increment_sequence_number(authentication.sequence_number, security_association.length_sequence_number);
        }

        if let Err(security_header_error) = write_security_header(security_association, &mut transfer_frame[security_header_start..security_header_end]) {
            return Err(ApplySecurityFunctionError::SecurityHeaderError(security_header_error));
        }

        let initialization_vector = &initialization_vector[initialization_vector_start..initialization_vector_end];
        let authenticated_encryption_with_associated_data = security_association.service_type == SecurityAssociationServiceType::AuthenticatedEncryption && self.cryptographic_function.authenticated_encryption_with_associated_data(security_association);

        if authenticated_encryption_with_associated_data {
            let (partial_transfer_frame, transfer_frame_remainder) = match transfer_frame.split_at_mut_checked(transfer_frame_data_field_start) {
                Some(buffers) => buffers,
                None => return Err(ApplySecurityFunctionError::InvalidLength),
            };

            let transfer_frame_data_field_length = transfer_frame_data_field_end - transfer_frame_data_field_start;

            let (transfer_frame_data_field, security_trailer) = match transfer_frame_remainder.split_at_mut_checked(transfer_frame_data_field_length) {
                Some(buffers) => buffers,
                None => return Err(ApplySecurityFunctionError::InvalidLength),
            };

            let authentication_mask = match &security_association.authentication {
                Some(authentication) => authentication.authentication_mask,
                None => return Err(ApplySecurityFunctionError::AuthenticationMaskTooShort),
            };

            let additional_authenticated_data = match authentication_payload(partial_transfer_frame, authentication_mask, self.authentication_payload_buffer) {
                Ok(additional_authenticated_data) => additional_authenticated_data,
                Err(authentication_payload_error) => return Err(ApplySecurityFunctionError::from(authentication_payload_error)),
            };

            let mut message_authentication_code = [0u8; MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH];

            let message_authentication_code_length = match self.cryptographic_function.encrypt_with_associated_data(security_association, authentication_key, initialization_vector, additional_authenticated_data, transfer_frame_data_field, &mut message_authentication_code) {
                Ok(message_authentication_code_length) => message_authentication_code_length,
                Err(cryptographic_function_error) => return Err(ApplySecurityFunctionError::CryptographicFunctionError(cryptographic_function_error)),
            };

            let message_authentication_code_field_start = 0usize;
            let message_authentication_code_field_end = message_authentication_code_field_start + security_association.length_message_authentication_code;

            let message_authentication_code_field = match security_trailer.get_mut(message_authentication_code_field_start..message_authentication_code_field_end) {
                Some(message_authentication_code_field) => message_authentication_code_field,
                None => return Err(ApplySecurityFunctionError::InvalidLength),
            };

            if let Err(apply_security_function_error) = write_security_trailer(&message_authentication_code, message_authentication_code_length, message_authentication_code_field) {
                return Err(apply_security_function_error);
            }

            return Ok(&mut transfer_frame[security_header_start..security_trailer_end]);
        }

        if security_association.service_type.encryption() {
            let fill_byte_count = match self.cryptographic_function.encrypt(security_association, encryption_key, initialization_vector, &mut transfer_frame[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
                Ok(fill_byte_count) => fill_byte_count,
                Err(cryptographic_function_error) => return Err(ApplySecurityFunctionError::CryptographicFunctionError(cryptographic_function_error)),
            };

            if let Err(security_header_error) = write_pad_length(security_association, &mut transfer_frame[security_header_start..security_header_end], fill_byte_count) {
                return Err(ApplySecurityFunctionError::SecurityHeaderError(security_header_error));
            }
        }

        if security_association.service_type.authentication() {
            let authentication_mask = match &security_association.authentication {
                Some(authentication) => authentication.authentication_mask,
                None => return Err(ApplySecurityFunctionError::AuthenticationMaskTooShort),
            };

            let authentication_payload_start = 0usize;
            let authentication_payload_end = transfer_frame_data_field_end;

            let authentication_payload = match authentication_payload(&transfer_frame[authentication_payload_start..authentication_payload_end], authentication_mask, self.authentication_payload_buffer) {
                Ok(authentication_payload) => authentication_payload,
                Err(authentication_payload_error) => return Err(ApplySecurityFunctionError::from(authentication_payload_error)),
            };

            let mut message_authentication_code = [0u8; MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH];

            let message_authentication_code_length = match self.cryptographic_function.compute_message_authentication_code(security_association, authentication_key, initialization_vector, authentication_payload, &mut message_authentication_code) {
                Ok(message_authentication_code_length) => message_authentication_code_length,
                Err(cryptographic_function_error) => return Err(ApplySecurityFunctionError::CryptographicFunctionError(cryptographic_function_error)),
            };

            if let Err(apply_security_function_error) = write_security_trailer(&message_authentication_code, message_authentication_code_length, &mut transfer_frame[security_trailer_start..security_trailer_end]) {
                return Err(apply_security_function_error);
            }
        }

        Ok(&mut transfer_frame[security_header_start..security_trailer_end])
    }
}

/// CCSDS 355.0-B-2 - 4.1.1 Security Header
fn write_security_header<Parameters: SpaceDataLinkSecurityParameters>(security_association: &SecurityAssociation<'_, Parameters>, buffer: &mut [u8]) -> Result<(), SecurityHeaderError> {
    let mut security_header = match SecurityHeaderMut::new(buffer, security_association.security_header_lengths()) {
        Ok(security_header) => security_header,
        Err(security_header_error) => return Err(security_header_error),
    };

    if let Err(security_header_error) = security_header.set_security_parameter_index(security_association.security_parameter_index) {
        return Err(security_header_error);
    }

    security_header.initialization_vector_mut().copy_from_slice(security_association.managed_initialization_vector());

    if let Some(authentication) = &security_association.authentication
        && security_association.length_sequence_number != 0
    {
        let (sequence_number_octets, sequence_number_start, sequence_number_end) = sequence_number_octets(authentication.sequence_number, security_association.length_sequence_number);

        security_header.sequence_number_mut().copy_from_slice(&sequence_number_octets[sequence_number_start..sequence_number_end]);
    }

    if security_association.length_pad_length != 0 {
        return security_header.set_pad_length(0);
    }

    Ok(())
}

/// CCSDS 355.0-B-2 - 4.2.3.3 Encryption Operations
fn write_pad_length<Parameters: SpaceDataLinkSecurityParameters>(security_association: &SecurityAssociation<'_, Parameters>, buffer: &mut [u8], fill_byte_count: usize) -> Result<(), SecurityHeaderError> {
    if fill_byte_count == 0 && security_association.length_pad_length == 0 {
        return Ok(());
    }

    let pad_length = match u16::try_from(fill_byte_count) {
        Ok(pad_length) => pad_length,
        Err(_) => return Err(SecurityHeaderError::InvalidPadLength),
    };

    let mut security_header = match SecurityHeaderMut::new(buffer, security_association.security_header_lengths()) {
        Ok(security_header) => security_header,
        Err(security_header_error) => return Err(security_header_error),
    };

    security_header.set_pad_length(pad_length)
}

/// CCSDS 355.0-B-2 - 4.2.3.4 Authentication Operations
fn write_security_trailer<CryptographicFunctionError>(message_authentication_code: &[u8; MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH], message_authentication_code_length: usize, buffer: &mut [u8]) -> Result<(), ApplySecurityFunctionError<CryptographicFunctionError>> {
    if message_authentication_code_length < buffer.len() || message_authentication_code_length > MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH {
        return Err(ApplySecurityFunctionError::InvalidMessageAuthenticationCodeLength);
    }

    let mut security_trailer = match SecurityTrailerMut::new(buffer) {
        Ok(security_trailer) => security_trailer,
        Err(security_trailer_error) => return Err(ApplySecurityFunctionError::SecurityTrailerError(security_trailer_error)),
    };

    let message_authentication_code_start = 0usize;
    let message_authentication_code_end = message_authentication_code_start + security_trailer.buffer().len();

    security_trailer.message_authentication_code_mut().copy_from_slice(&message_authentication_code[message_authentication_code_start..message_authentication_code_end]);

    Ok(())
}

#[cfg(test)]
mod test {
    use core::cell::RefCell;

    use ccsds_skm_rs::function::key::KeyType;
    use ccsds_skm_rs::function::key::SessionKeyPurpose;
    use ccsds_skm_rs::function::key::key::Key;
    use ccsds_skm_rs::function::key_store::key_store::KeyStore;
    use ccsds_skm_rs::function::managed_parameters::ManagedParameters;
    use ccsds_skm_rs::service::key_activation::KeyActivationMessage;

    use crate::function::apply_security_function::ApplySecurityFunctionError;
    use crate::function::apply_security_function::apply_security_function::ApplySecurityFunction;
    use crate::function::test::GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER;
    use crate::function::test::KEY_IDENTIFIERS;
    use crate::function::test::KEY_LENGTH;
    use crate::function::test::SECURITY_HEADER_START;
    use crate::function::test::TRANSFER_FRAME_LENGTH;
    use crate::function::test::ToyCryptography;
    use crate::function::test::key_store_fixture;
    use crate::function::test::operational_data_base;
    use crate::function::test::transfer_frame;
    use crate::service::security_association_management_service::SecurityAssociationServiceType;
    use crate::service::security_association_management_service::security_association::test::AUTHENTICATED_ENCRYPTION_KEY_IDENTIFIER;
    use crate::service::security_association_management_service::security_association::test::AUTHENTICATION_KEY_IDENTIFIER;
    use crate::service::security_association_management_service::security_association::test::ENCRYPTION_KEY_IDENTIFIER;
    use crate::service::security_association_management_service::security_association::test::security_association;
    use crate::service::security_association_management_service::security_association_data_base::End;
    use crate::service::security_association_management_service::test::TestParameters;

    #[test]
    fn rejects_frames_without_applicable_security_association() {
        key_store_fixture!(key_store);

        let mut security_association = security_association(1, SecurityAssociationServiceType::Authentication);

        security_association.authentication = security_association.authentication.map(|mut authentication| {
            authentication.authentication_mask = &[0xFF; 4];
            authentication
        });

        let (mut transfer_frame, transfer_frame_data_field_end, security_trailer_end) = transfer_frame(&security_association);
        let mut security_associations = [Some(security_association)];
        let mut security_association_contexts = [None; 1];
        let mut authentication_payload_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let mut apply_security_function = ApplySecurityFunction::new(operational_data_base(End::Sending, &mut security_associations, &mut security_association_contexts), &key_store, ToyCryptography::new(false), &mut authentication_payload_buffer);
        let transfer_frame_start = 0usize;

        assert_eq!(apply_security_function.apply_security(&mut transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, transfer_frame_data_field_end, &8, None).err(), Some(ApplySecurityFunctionError::NoActiveSecurityAssociation));
        assert_eq!(apply_security_function.apply_security(&mut transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, transfer_frame_data_field_end, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ApplySecurityFunctionError::AuthenticationMaskTooShort));
        assert_eq!(apply_security_function.apply_security(&mut transfer_frame[transfer_frame_start..transfer_frame_data_field_end], SECURITY_HEADER_START, transfer_frame_data_field_end, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ApplySecurityFunctionError::InvalidLength));
    }
}
