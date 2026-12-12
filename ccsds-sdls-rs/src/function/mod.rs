pub mod apply_security_function;
pub mod process_security_function;
pub mod managed_parameters;
pub mod security_log;
pub mod key_management_cryptography;
pub mod extended_procedures_recipient;
pub mod extended_procedures_initiator;

use ccsds_skm_rs::function::key::CryptographicOperation;
use ccsds_skm_rs::function::key::KeyState;
use ccsds_skm_rs::function::key::KeyType;
use ccsds_skm_rs::function::key::SessionKeyPurpose;
use ccsds_skm_rs::function::key_store::KeyStoreError;
use ccsds_skm_rs::function::key_store::key_store::KeyStore;

use crate::protocol_data_unit::extended_procedures_protocol_data_unit::ExtendedProceduresProtocolDataUnitError;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::ExtendedProceduresProtocolDataUnitHeaderError;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ProcedureType;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ServiceGroup;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_mut::ExtendedProceduresProtocolDataUnitMut;
use crate::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH;
use crate::service::security_association_management_service::LENGTH_INITIALIZATION_VECTOR_MAXIMUM;
use crate::service::security_association_management_service::SecurityAssociationServiceType;
use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;
use crate::service::security_association_management_service::security_association::SecurityAssociation;

/// CCSDS 355.0-B-2 - 2.3 Service Functions
pub trait CryptographicFunction<Parameters: SpaceDataLinkSecurityParameters> {
    type Error;

    /// CCSDS 355.0-B-2 - 4.2.3.2.2.3 When the Security Type is authenticated encryption
    fn authenticated_encryption_with_associated_data(&self, security_association: &SecurityAssociation<'_, Parameters>) -> bool;

    /// CCSDS 355.0-B-2 - 3.4.2.4.3 SA_initialization_vector
    fn update_initialization_vector(&mut self, security_association: &SecurityAssociation<'_, Parameters>, initialization_vector: &mut [u8]) -> Result<(), Self::Error>;

    /// CCSDS 355.0-B-2 - 4.2.3.3 Encryption Operations
    fn encrypt(&mut self, security_association: &SecurityAssociation<'_, Parameters>, key: &[u8], initialization_vector: &[u8], transfer_frame_data_field: &mut [u8]) -> Result<usize, Self::Error>;

    /// CCSDS 355.0-B-2 - 4.2.4.5 Encryption Operations
    fn decrypt(&mut self, security_association: &SecurityAssociation<'_, Parameters>, key: &[u8], initialization_vector: &[u8], transfer_frame_data_field: &mut [u8]) -> Result<(), Self::Error>;

    /// CCSDS 355.0-B-2 - 4.2.3.4 Authentication Operations
    fn compute_message_authentication_code(&mut self, security_association: &SecurityAssociation<'_, Parameters>, key: &[u8], initialization_vector: &[u8], authentication_payload: &[u8], message_authentication_code: &mut [u8; MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH]) -> Result<usize, Self::Error>;

    /// CCSDS 355.0-B-2 - 4.2.3.2.2.3 When the Security Type is authenticated encryption
    fn encrypt_with_associated_data(&mut self, security_association: &SecurityAssociation<'_, Parameters>, key: &[u8], initialization_vector: &[u8], additional_authenticated_data: &[u8], plaintext: &mut [u8], message_authentication_code: &mut [u8; MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH]) -> Result<usize, Self::Error>;

    /// CCSDS 355.0-B-2 - 4.2.4.2.3.2 When the Security Type is authenticated encryption
    fn verify_with_associated_data(&mut self, security_association: &SecurityAssociation<'_, Parameters>, key: &[u8], initialization_vector: &[u8], additional_authenticated_data: &[u8], ciphertext: &[u8], message_authentication_code: &[u8]) -> Result<bool, Self::Error>;

    /// CCSDS 355.0-B-2 - 4.2.4.2.3.2 When the Security Type is authenticated encryption
    fn decrypt_with_associated_data(&mut self, security_association: &SecurityAssociation<'_, Parameters>, key: &[u8], initialization_vector: &[u8], additional_authenticated_data: &[u8], ciphertext: &mut [u8]) -> Result<(), Self::Error>;
}

/// CCSDS 355.1-B-1 - 4.2.2.5.4 Bad SA Flag
pub(crate) fn session_key<'k, Parameters: SpaceDataLinkSecurityParameters>(key_store: &'k KeyStore<'_, '_, Parameters>, key: Option<(Parameters::KeyIdentifier, KeyType)>, cryptographic_operation: CryptographicOperation) -> Result<&'k [u8], KeyStoreError> {
    let (key_identifier, key_type) = match key {
        Some(key) => key,
        None => return Err(KeyStoreError::UnknownKeyIdentifier),
    };

    let key_state = match key_store.get(key_identifier) {
        Some(key) => key.state(),
        None => return Err(KeyStoreError::UnknownKeyIdentifier),
    };

    if key_state != KeyState::Active {
        return Err(KeyStoreError::InvalidKeyState);
    }

    key_store.key(key_identifier, key_type, cryptographic_operation)
}

/// CCSDS 355.1-B-1 - 3.3.3.3.2 Preconditions for the Procedure
pub(crate) fn check_new_session_keys<Parameters: SpaceDataLinkSecurityParameters>(key_store: &KeyStore<'_, '_, Parameters>, service_type: SecurityAssociationServiceType, new_encryption_key_identifier: Option<Parameters::KeyIdentifier>, new_authentication_key_identifier: Option<Parameters::KeyIdentifier>) -> Result<(), KeyStoreError> {
    let authentication_purpose = if service_type == SecurityAssociationServiceType::AuthenticatedEncryption { SessionKeyPurpose::AuthenticatedEncryption } else { SessionKeyPurpose::Authentication };
    let new_keys = [(new_encryption_key_identifier, SessionKeyPurpose::Encryption), (new_authentication_key_identifier, authentication_purpose)];

    for (new_key_identifier, purpose) in new_keys {
        let new_key_identifier = match new_key_identifier {
            Some(new_key_identifier) => new_key_identifier,
            None => continue,
        };

        let (key_type, key_state) = match key_store.get(new_key_identifier) {
            Some(key) => (key.key_type, key.state()),
            None => return Err(KeyStoreError::UnknownKeyIdentifier),
        };

        if key_type != KeyType::SessionKey(purpose) {
            return Err(KeyStoreError::InvalidKeyType);
        }

        if key_state != KeyState::Active {
            return Err(KeyStoreError::InvalidKeyState);
        }
    }

    Ok(())
}

/// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
pub(crate) fn extended_procedures_protocol_data_unit_data_field(buffer: &mut [u8]) -> Result<&mut [u8], ExtendedProceduresProtocolDataUnitError> {
    match buffer.get_mut(EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH..) {
        Some(extended_procedures_protocol_data_unit_data_field) => Ok(extended_procedures_protocol_data_unit_data_field),
        None => Err(ExtendedProceduresProtocolDataUnitError::InvalidLength),
    }
}

/// CCSDS 355.1-B-1 - 5.3.2 Extended Procedures PDU
pub(crate) fn write_extended_procedures_protocol_data_unit_header(buffer: &mut [u8], procedure_type: ProcedureType, service_group: ServiceGroup, procedure_identification: u8, extended_procedures_data_field_octets: usize) -> Result<usize, ExtendedProceduresProtocolDataUnitError> {
    let extended_procedures_data_field_length = match extended_procedures_data_field_octets.checked_mul(8).map(u16::try_from) {
        Some(Ok(extended_procedures_data_field_length)) => extended_procedures_data_field_length,
        _ => return Err(ExtendedProceduresProtocolDataUnitError::InvalidLength),
    };

    let extended_procedures_protocol_data_unit_length = EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH + extended_procedures_data_field_octets;

    let buffer = match buffer.get_mut(..extended_procedures_protocol_data_unit_length) {
        Some(buffer) => buffer,
        None => return Err(ExtendedProceduresProtocolDataUnitError::InvalidLength),
    };

    let mut extended_procedures_protocol_data_unit = match ExtendedProceduresProtocolDataUnitMut::new(buffer) {
        Ok(extended_procedures_protocol_data_unit) => extended_procedures_protocol_data_unit,
        Err(extended_procedures_protocol_data_unit_error) => return Err(extended_procedures_protocol_data_unit_error),
    };

    let mut extended_procedures_protocol_data_unit_header = extended_procedures_protocol_data_unit.extended_procedures_protocol_data_unit_header_mut();

    if let Err(extended_procedures_protocol_data_unit_header_error) = extended_procedures_protocol_data_unit_header.set_extended_procedures_data_field_length(extended_procedures_data_field_length) {
        return Err(ExtendedProceduresProtocolDataUnitError::ExtendedProceduresProtocolDataUnitHeaderError(extended_procedures_protocol_data_unit_header_error));
    }

    let mut extended_procedures_tag = extended_procedures_protocol_data_unit_header.extended_procedures_tag_mut();

    extended_procedures_tag.set_procedure_type(procedure_type);
    extended_procedures_tag.set_user_flag(false);
    extended_procedures_tag.set_service_group(service_group);

    if let Err(extended_procedures_tag_error) = extended_procedures_tag.set_procedure_identification(procedure_identification) {
        return Err(ExtendedProceduresProtocolDataUnitError::ExtendedProceduresProtocolDataUnitHeaderError(ExtendedProceduresProtocolDataUnitHeaderError::ExtendedProceduresTagError(extended_procedures_tag_error)));
    }

    Ok(extended_procedures_protocol_data_unit_length)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AuthenticationPayloadError {
    AuthenticationMaskTooShort,
    BufferTooSmall,
}

/// CCSDS 355.0-B-2 - 4.2.3.4 Authentication Operations
pub(crate) fn authentication_payload<'s>(partial_transfer_frame: &[u8], authentication_mask: &[u8], authentication_payload_buffer: &'s mut [u8]) -> Result<&'s [u8], AuthenticationPayloadError> {
    if authentication_mask.len() < partial_transfer_frame.len() {
        return Err(AuthenticationPayloadError::AuthenticationMaskTooShort);
    }

    let authentication_payload_start = 0usize;
    let authentication_payload_end = authentication_payload_start + partial_transfer_frame.len();

    let authentication_payload = match authentication_payload_buffer.get_mut(authentication_payload_start..authentication_payload_end) {
        Some(authentication_payload) => authentication_payload,
        None => return Err(AuthenticationPayloadError::BufferTooSmall),
    };

    for ((authentication_payload_octet, transfer_frame_octet), authentication_mask_octet) in authentication_payload.iter_mut().zip(partial_transfer_frame).zip(authentication_mask) {
        *authentication_payload_octet = *transfer_frame_octet & *authentication_mask_octet;
    }

    Ok(authentication_payload)
}

/// CCSDS 355.0-B-2 - 4.2.3.4 Authentication Operations
pub(crate) fn increment_sequence_number(sequence_number: u64, length_sequence_number: usize) -> u64 {
    let incremented_sequence_number = sequence_number.wrapping_add(1);

    match 1u64.checked_shl((length_sequence_number * 8) as u32) {
        Some(modulus) => incremented_sequence_number % modulus,
        None => incremented_sequence_number,
    }
}

/// CCSDS 355.0-B-2 - 2.3.2.3.4 Sequence Number Location
pub(crate) fn increment_initialization_vector(initialization_vector: &mut [u8]) {
    for octet in initialization_vector.iter_mut().rev() {
        let (incremented_octet, overflow) = octet.overflowing_add(1);

        *octet = incremented_octet;

        if !overflow {
            return;
        }
    }
}

/// CCSDS 355.0-B-2 - 4.2.3.4 Authentication Operations
pub(crate) fn sequence_number_octets(sequence_number: u64, length_sequence_number: usize) -> ([u8; 8], usize, usize) {
    let sequence_number_octets = sequence_number.to_be_bytes();
    let sequence_number_end = sequence_number_octets.len();
    let sequence_number_start = sequence_number_end.saturating_sub(length_sequence_number);

    (sequence_number_octets, sequence_number_start, sequence_number_end)
}

/// CCSDS 355.0-B-2 - 4.2.4.4 Authentication Operations
pub(crate) fn sequence_number_accepted(received_sequence_number: &[u8], managed_sequence_number: &[u8], sequence_window: u64) -> bool {
    if received_sequence_number.len() != managed_sequence_number.len() || received_sequence_number.len() > LENGTH_INITIALIZATION_VECTOR_MAXIMUM {
        return false;
    }

    if received_sequence_number <= managed_sequence_number {
        return false;
    }

    let mut difference = [0u8; LENGTH_INITIALIZATION_VECTOR_MAXIMUM];
    let difference_end = difference.len();
    let difference_start = difference_end - received_sequence_number.len();
    let mut borrow = 0u16;

    for ((difference_octet, received_octet), managed_octet) in difference[difference_start..difference_end].iter_mut().rev().zip(received_sequence_number.iter().rev()).zip(managed_sequence_number.iter().rev()) {
        let subtrahend = u16::from(*managed_octet) + borrow;
        let minuend = u16::from(*received_octet);

        if minuend >= subtrahend {
            *difference_octet = (minuend - subtrahend) as u8;
            borrow = 0;
        } else {
            *difference_octet = (minuend + 0x100 - subtrahend) as u8;
            borrow = 1;
        }
    }

    let window_start = difference_end - 8;
    let excess_start = 0usize;
    let excess_end = window_start;

    if difference[excess_start..excess_end].iter().any(|octet| *octet != 0) {
        return false;
    }

    let mut difference_value = 0u64;

    for octet in &difference[window_start..difference_end] {
        difference_value = (difference_value << 8) | u64::from(*octet);
    }

    difference_value <= sequence_window
}

/// CCSDS 355.0-B-2 - 4.2.4.4 Authentication Operations
pub(crate) fn message_authentication_codes_match(computed_message_authentication_code: &[u8], received_message_authentication_code: &[u8]) -> bool {
    if computed_message_authentication_code.len() != received_message_authentication_code.len() {
        return false;
    }

    let difference = computed_message_authentication_code.iter().zip(received_message_authentication_code).fold(0u8, |difference, (computed_octet, received_octet)| difference | (computed_octet ^ received_octet));

    difference == 0
}

#[cfg(test)]
mod test {
    use core::cell::RefCell;
    use core::convert::Infallible;

    use ccsds_skm_rs::function::key::KeyType;
    use ccsds_skm_rs::function::key::SessionKeyPurpose;
    use ccsds_skm_rs::function::key::key::Key;
    use ccsds_skm_rs::function::key_store::KeyStoreError;
    use ccsds_skm_rs::function::key_store::key_store::KeyStore;
    use ccsds_skm_rs::function::managed_parameters::ManagedParameters;
    use ccsds_skm_rs::service::key_activation::KeyActivationMessage;
    use ccsds_skm_rs::service::key_deactivation::KeyDeactivationMessage;

    use crate::function::CryptographicFunction;
    use crate::function::apply_security_function::ApplySecurityFunctionError;
    use crate::function::apply_security_function::apply_security_function::ApplySecurityFunction;
    use crate::function::process_security_function::ProcessSecurityFunctionError;
    use crate::function::process_security_function::VerificationStatusCode;
    use crate::function::process_security_function::process_security_function::ProcessSecurityFunction;
    use crate::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH;
    use crate::service::security_association_management_service::SecurityAssociationContext;
    use crate::service::security_association_management_service::SecurityAssociationServiceType;
    use crate::service::security_association_management_service::security_association::SecurityAssociation;
    use crate::service::security_association_management_service::security_association::test::AUTHENTICATED_ENCRYPTION_KEY_IDENTIFIER;
    use crate::service::security_association_management_service::security_association::test::AUTHENTICATION_KEY_IDENTIFIER;
    use crate::service::security_association_management_service::security_association::test::ENCRYPTION_KEY_IDENTIFIER;
    use crate::service::security_association_management_service::security_association::test::security_association;
    use crate::service::security_association_management_service::security_association_data_base::End;
    use crate::service::security_association_management_service::security_association_data_base::SecurityAssociationDataBase;
    use crate::service::security_association_management_service::test::TestParameters;

    const TRANSFER_FRAME_LENGTH: usize = 64;
    const TRANSFER_FRAME_PRIMARY_HEADER: [u8; 4] = [0x12, 0x34, 0x56, 0x78];
    const SECURITY_HEADER_START: usize = 4;
    const TRANSFER_FRAME_DATA_FIELD: [u8; 6] = [0xDE, 0xAD, 0xBE, 0xEF, 0x01, 0x02];
    const GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER: u16 = 7;
    const COMPUTED_MESSAGE_AUTHENTICATION_CODE_LENGTH: usize = 16;
    const KEY_LENGTH: usize = 4;
    const KEY_IDENTIFIERS: [u16; 3] = [AUTHENTICATION_KEY_IDENTIFIER, ENCRYPTION_KEY_IDENTIFIER, AUTHENTICATED_ENCRYPTION_KEY_IDENTIFIER];

    macro_rules! key_store_fixture {
        ($key_store:ident) => {
            let mut key_buffers = [[0x44u8; KEY_LENGTH], [0x33u8; KEY_LENGTH], [0x55u8; KEY_LENGTH]];
            let [authentication_key_buffer, encryption_key_buffer, authenticated_encryption_key_buffer] = key_buffers.each_mut();

            let mut keys = [
                Key::<TestParameters>::new(AUTHENTICATION_KEY_IDENTIFIER, KeyType::SessionKey(SessionKeyPurpose::Authentication), authentication_key_buffer).unwrap(),
                Key::new(ENCRYPTION_KEY_IDENTIFIER, KeyType::SessionKey(SessionKeyPurpose::Encryption), encryption_key_buffer).unwrap(),
                Key::new(AUTHENTICATED_ENCRYPTION_KEY_IDENTIFIER, KeyType::SessionKey(SessionKeyPurpose::AuthenticatedEncryption), authenticated_encryption_key_buffer).unwrap(),
            ];

            let mut key_store = KeyStore::new(ManagedParameters { maximum_number_of_key_identifiers: 3, suspended_state_used: false }, &mut keys).unwrap();

            key_store.activate_recipient_session_keys(&KeyActivationMessage::new(&KEY_IDENTIFIERS)).unwrap();

            let $key_store = RefCell::new(key_store);
        };
    }

    fn operational_data_base<'p, 'c>(end: End, security_associations: &'p mut [Option<SecurityAssociation<'c, TestParameters>>], security_association_contexts: &'p mut [Option<(u16, SecurityAssociationContext<TestParameters>)>]) -> SecurityAssociationDataBase<'p, 'c, TestParameters> {
        let mut security_association_data_base = SecurityAssociationDataBase::new(end, security_associations, security_association_contexts);

        assert_eq!(security_association_data_base.start(1, &[SecurityAssociationContext::GlobalVirtualChannelIdentifier(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER)]), Ok(()));

        security_association_data_base
    }

    struct ToyCryptography {
        authenticated_encryption_with_associated_data: bool,
        fill_byte_count: usize,
    }

    impl ToyCryptography {
        fn new(authenticated_encryption_with_associated_data: bool) -> Self {
            Self {
                authenticated_encryption_with_associated_data,
                fill_byte_count: 0,
            }
        }

        fn keystream(key: &[u8], initialization_vector: &[u8]) -> u8 {
            key.iter().chain(initialization_vector).fold(0u8, |keystream, octet| keystream.wrapping_add(*octet))
        }

        fn digest(key: &[u8], first: &[u8], second: &[u8], message_authentication_code: &mut [u8; MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH]) -> usize {
            let digest = key.iter().chain(first).chain(second).fold(0u64, |digest, octet| digest.wrapping_mul(31).wrapping_add(u64::from(*octet)));

            for (index, octet) in message_authentication_code.iter_mut().take(COMPUTED_MESSAGE_AUTHENTICATION_CODE_LENGTH).enumerate() {
                *octet = (digest >> ((index % 8) * 8)) as u8 ^ index as u8;
            }

            COMPUTED_MESSAGE_AUTHENTICATION_CODE_LENGTH
        }

        fn apply_keystream(key: &[u8], initialization_vector: &[u8], data: &mut [u8]) {
            let keystream = ToyCryptography::keystream(key, initialization_vector);

            for octet in data.iter_mut() {
                *octet ^= keystream;
            }
        }
    }

    impl CryptographicFunction<TestParameters> for ToyCryptography {
        type Error = Infallible;

        fn authenticated_encryption_with_associated_data(&self, _security_association: &SecurityAssociation<'_, TestParameters>) -> bool {
            self.authenticated_encryption_with_associated_data
        }

        fn update_initialization_vector(&mut self, _security_association: &SecurityAssociation<'_, TestParameters>, initialization_vector: &mut [u8]) -> Result<(), Self::Error> {
            for octet in initialization_vector.iter_mut() {
                *octet = octet.wrapping_add(3);
            }

            Ok(())
        }

        fn encrypt(&mut self, _security_association: &SecurityAssociation<'_, TestParameters>, key: &[u8], initialization_vector: &[u8], transfer_frame_data_field: &mut [u8]) -> Result<usize, Self::Error> {
            ToyCryptography::apply_keystream(key, initialization_vector, transfer_frame_data_field);

            Ok(self.fill_byte_count)
        }

        fn decrypt(&mut self, _security_association: &SecurityAssociation<'_, TestParameters>, key: &[u8], initialization_vector: &[u8], transfer_frame_data_field: &mut [u8]) -> Result<(), Self::Error> {
            ToyCryptography::apply_keystream(key, initialization_vector, transfer_frame_data_field);

            Ok(())
        }

        fn compute_message_authentication_code(&mut self, _security_association: &SecurityAssociation<'_, TestParameters>, key: &[u8], _initialization_vector: &[u8], authentication_payload: &[u8], message_authentication_code: &mut [u8; MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH]) -> Result<usize, Self::Error> {
            Ok(ToyCryptography::digest(key, authentication_payload, &[], message_authentication_code))
        }

        fn encrypt_with_associated_data(&mut self, _security_association: &SecurityAssociation<'_, TestParameters>, key: &[u8], initialization_vector: &[u8], additional_authenticated_data: &[u8], plaintext: &mut [u8], message_authentication_code: &mut [u8; MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH]) -> Result<usize, Self::Error> {
            ToyCryptography::apply_keystream(key, initialization_vector, plaintext);

            Ok(ToyCryptography::digest(key, additional_authenticated_data, plaintext, message_authentication_code))
        }

        fn verify_with_associated_data(&mut self, _security_association: &SecurityAssociation<'_, TestParameters>, key: &[u8], _initialization_vector: &[u8], additional_authenticated_data: &[u8], ciphertext: &[u8], message_authentication_code: &[u8]) -> Result<bool, Self::Error> {
            let mut computed_message_authentication_code = [0u8; MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH];

            ToyCryptography::digest(key, additional_authenticated_data, ciphertext, &mut computed_message_authentication_code);

            Ok(computed_message_authentication_code.starts_with(message_authentication_code))
        }

        fn decrypt_with_associated_data(&mut self, _security_association: &SecurityAssociation<'_, TestParameters>, key: &[u8], initialization_vector: &[u8], _additional_authenticated_data: &[u8], ciphertext: &mut [u8]) -> Result<(), Self::Error> {
            ToyCryptography::apply_keystream(key, initialization_vector, ciphertext);

            Ok(())
        }
    }

    fn transfer_frame(security_association: &SecurityAssociation<'_, TestParameters>) -> ([u8; TRANSFER_FRAME_LENGTH], usize, usize) {
        let mut transfer_frame = [0u8; TRANSFER_FRAME_LENGTH];
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER.len();
        let transfer_frame_data_field_start = SECURITY_HEADER_START + security_association.security_header_lengths().security_header_length();
        let transfer_frame_data_field_end = transfer_frame_data_field_start + TRANSFER_FRAME_DATA_FIELD.len();
        let security_trailer_end = transfer_frame_data_field_end + security_association.length_message_authentication_code;

        transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end].copy_from_slice(&TRANSFER_FRAME_PRIMARY_HEADER);
        transfer_frame[transfer_frame_data_field_start..transfer_frame_data_field_end].copy_from_slice(&TRANSFER_FRAME_DATA_FIELD);

        (transfer_frame, transfer_frame_data_field_end, security_trailer_end)
    }

    fn assert_round_trip(service_type: SecurityAssociationServiceType, authenticated_encryption_with_associated_data: bool, configure: fn(&mut SecurityAssociation<'static, TestParameters>)) {
        key_store_fixture!(key_store);

        let mut sending_security_association = security_association(1, service_type);
        let mut receiving_security_association = security_association(1, service_type);

        configure(&mut sending_security_association);
        configure(&mut receiving_security_association);

        let (transfer_frame, transfer_frame_data_field_end, security_trailer_end) = transfer_frame(&sending_security_association);
        let transfer_frame_data_field_start = transfer_frame_data_field_end - TRANSFER_FRAME_DATA_FIELD.len();
        let mut sending_security_associations = [Some(sending_security_association)];
        let mut sending_security_association_contexts = [None; 1];
        let mut receiving_security_associations = [Some(receiving_security_association)];
        let mut receiving_security_association_contexts = [None; 1];
        let mut sending_authentication_payload_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let mut receiving_authentication_payload_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let mut apply_security_function = ApplySecurityFunction::new(operational_data_base(End::Sending, &mut sending_security_associations, &mut sending_security_association_contexts), &key_store, ToyCryptography::new(authenticated_encryption_with_associated_data), &mut sending_authentication_payload_buffer);
        let mut process_security_function = ProcessSecurityFunction::new(operational_data_base(End::Receiving, &mut receiving_security_associations, &mut receiving_security_association_contexts), &key_store, ToyCryptography::new(authenticated_encryption_with_associated_data), &mut receiving_authentication_payload_buffer);
        let transfer_frame_start = 0usize;

        for _ in 0..2 {
            let mut sent_transfer_frame = transfer_frame;

            if let Err(apply_security_function_error) = apply_security_function.apply_security(&mut sent_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, transfer_frame_data_field_end, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None) {
                panic!("apply security failed: {:?}", apply_security_function_error);
            }

            if service_type.encryption() {
                assert_ne!(&sent_transfer_frame[transfer_frame_data_field_start..transfer_frame_data_field_end], &TRANSFER_FRAME_DATA_FIELD);
            }

            let mut replayed_transfer_frame = sent_transfer_frame;

            match process_security_function.process_security(&mut sent_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None) {
                Ok(transfer_frame_data_field) => assert_eq!(transfer_frame_data_field, &TRANSFER_FRAME_DATA_FIELD),
                Err(process_security_function_error) => panic!("process security failed: {:?}", process_security_function_error),
            }

            if service_type.authentication() {
                assert_eq!(process_security_function.process_security(&mut replayed_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::AntiReplaySequenceNumberFailure)));
            }
        }
    }

    fn unchanged(_security_association: &mut SecurityAssociation<'static, TestParameters>) {}

    fn sequence_number_in_initialization_vector(security_association: &mut SecurityAssociation<'static, TestParameters>) {
        security_association.length_sequence_number = 0;
        security_association.length_initialization_vector = 4;
    }

    #[test]
    fn transfers_authenticated_frames() {
        assert_round_trip(SecurityAssociationServiceType::Authentication, false, unchanged);
    }

    #[test]
    fn transfers_encrypted_frames() {
        assert_round_trip(SecurityAssociationServiceType::Encryption, false, unchanged);
    }

    #[test]
    fn transfers_authenticated_encrypted_frames() {
        assert_round_trip(SecurityAssociationServiceType::AuthenticatedEncryption, false, unchanged);
    }

    #[test]
    fn transfers_authenticated_encrypted_frames_with_associated_data() {
        assert_round_trip(SecurityAssociationServiceType::AuthenticatedEncryption, true, unchanged);
    }

    #[test]
    fn transfers_frames_using_initialization_vector_as_sequence_number() {
        assert_round_trip(SecurityAssociationServiceType::AuthenticatedEncryption, true, sequence_number_in_initialization_vector);
        assert_round_trip(SecurityAssociationServiceType::Authentication, false, sequence_number_in_initialization_vector);
    }

    #[test]
    fn rejects_frames_failing_verification() {
        key_store_fixture!(key_store);

        let sending_security_association = security_association(1, SecurityAssociationServiceType::Authentication);
        let (transfer_frame, transfer_frame_data_field_end, security_trailer_end) = transfer_frame(&sending_security_association);
        let mut sending_security_associations = [Some(sending_security_association)];
        let mut sending_security_association_contexts = [None; 1];
        let mut receiving_security_associations = [Some(security_association(1, SecurityAssociationServiceType::Authentication))];
        let mut receiving_security_association_contexts = [None; 1];
        let mut sending_authentication_payload_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let mut receiving_authentication_payload_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let mut apply_security_function = ApplySecurityFunction::new(operational_data_base(End::Sending, &mut sending_security_associations, &mut sending_security_association_contexts), &key_store, ToyCryptography::new(false), &mut sending_authentication_payload_buffer);
        let mut process_security_function = ProcessSecurityFunction::new(operational_data_base(End::Receiving, &mut receiving_security_associations, &mut receiving_security_association_contexts), &key_store, ToyCryptography::new(false), &mut receiving_authentication_payload_buffer);
        let transfer_frame_start = 0usize;
        let mut sent_transfer_frames = [transfer_frame; 6];

        for sent_transfer_frame in sent_transfer_frames.iter_mut() {
            if let Err(apply_security_function_error) = apply_security_function.apply_security(&mut sent_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, transfer_frame_data_field_end, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None) {
                panic!("apply security failed: {:?}", apply_security_function_error);
            }
        }

        let [first, _, _, _, _, sixth] = &mut sent_transfer_frames;
        let mut tampered_transfer_frame = *first;
        let mut misdirected_transfer_frame = *first;
        let mut unknown_transfer_frame = *first;

        tampered_transfer_frame[transfer_frame_data_field_end - 1] ^= 0x01;
        unknown_transfer_frame[SECURITY_HEADER_START + 1] = 0x09;

        assert_eq!(process_security_function.process_security(&mut tampered_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::MessageAuthenticationCodeVerificationFailure)));
        assert_eq!(process_security_function.frame_security_report().buffer, &[0b1100_1010, 0x00, 0x01, 0x01]);
        assert_eq!(process_security_function.process_security(&mut misdirected_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &8, None).err(), Some(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::InvalidSecurityParameterIndex)));
        assert_eq!(process_security_function.frame_security_report().buffer, &[0b1100_1001, 0x00, 0x01, 0x00]);
        assert_eq!(process_security_function.process_security(&mut unknown_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::InvalidSecurityParameterIndex)));
        assert_eq!(process_security_function.process_security(&mut sixth[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::AntiReplaySequenceNumberFailure)));
        assert_eq!(process_security_function.frame_security_report().buffer, &[0b1100_1100, 0x00, 0x01, 0x06]);
        assert!(process_security_function.process_security(&mut first[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).is_ok());
        assert_eq!(process_security_function.frame_security_report().buffer, &[0b1100_1000, 0x00, 0x01, 0x01]);
        assert_eq!(process_security_function.frame_security_report().validate(), Ok(()));

        process_security_function.reset_alarm_flag();

        assert!(!process_security_function.frame_security_report().alarm_flag());
    }

    #[test]
    fn removes_fill_bytes_and_detects_padding_errors() {
        key_store_fixture!(key_store);

        let sending_security_association = security_association(1, SecurityAssociationServiceType::Encryption);
        let (transfer_frame, transfer_frame_data_field_end, security_trailer_end) = transfer_frame(&sending_security_association);
        let mut sending_security_associations = [Some(sending_security_association)];
        let mut sending_security_association_contexts = [None; 1];
        let mut receiving_security_associations = [Some(security_association(1, SecurityAssociationServiceType::Encryption))];
        let mut receiving_security_association_contexts = [None; 1];
        let mut sending_authentication_payload_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let mut receiving_authentication_payload_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let mut apply_security_function = ApplySecurityFunction::new(operational_data_base(End::Sending, &mut sending_security_associations, &mut sending_security_association_contexts), &key_store, ToyCryptography::new(false), &mut sending_authentication_payload_buffer);
        let mut process_security_function = ProcessSecurityFunction::new(operational_data_base(End::Receiving, &mut receiving_security_associations, &mut receiving_security_association_contexts), &key_store, ToyCryptography::new(false), &mut receiving_authentication_payload_buffer);
        let transfer_frame_start = 0usize;
        let mut padded_transfer_frame = transfer_frame;
        let mut overpadded_transfer_frame = transfer_frame;
        let unpadded_transfer_frame_data_field_start = 0usize;
        let unpadded_transfer_frame_data_field_end = TRANSFER_FRAME_DATA_FIELD.len() - 2;

        apply_security_function.cryptographic_function.fill_byte_count = 2;

        if let Err(apply_security_function_error) = apply_security_function.apply_security(&mut padded_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, transfer_frame_data_field_end, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None) {
            panic!("apply security failed: {:?}", apply_security_function_error);
        }

        match process_security_function.process_security(&mut padded_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None) {
            Ok(transfer_frame_data_field) => assert_eq!(transfer_frame_data_field, &TRANSFER_FRAME_DATA_FIELD[unpadded_transfer_frame_data_field_start..unpadded_transfer_frame_data_field_end]),
            Err(process_security_function_error) => panic!("process security failed: {:?}", process_security_function_error),
        }

        apply_security_function.cryptographic_function.fill_byte_count = 7;

        if let Err(apply_security_function_error) = apply_security_function.apply_security(&mut overpadded_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, transfer_frame_data_field_end, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None) {
            panic!("apply security failed: {:?}", apply_security_function_error);
        }

        assert_eq!(process_security_function.process_security(&mut overpadded_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::PaddingError)));
    }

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

    #[test]
    fn requires_usable_session_keys() {
        key_store_fixture!(key_store);

        let sending_security_association = security_association(1, SecurityAssociationServiceType::Authentication);
        let (transfer_frame, transfer_frame_data_field_end, security_trailer_end) = transfer_frame(&sending_security_association);
        let mut sending_security_associations = [Some(sending_security_association)];
        let mut sending_security_association_contexts = [None; 1];
        let mut receiving_security_associations = [Some(security_association(1, SecurityAssociationServiceType::Authentication))];
        let mut receiving_security_association_contexts = [None; 1];
        let mut sending_authentication_payload_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let mut receiving_authentication_payload_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let mut apply_security_function = ApplySecurityFunction::new(operational_data_base(End::Sending, &mut sending_security_associations, &mut sending_security_association_contexts), &key_store, ToyCryptography::new(false), &mut sending_authentication_payload_buffer);
        let mut process_security_function = ProcessSecurityFunction::new(operational_data_base(End::Receiving, &mut receiving_security_associations, &mut receiving_security_association_contexts), &key_store, ToyCryptography::new(false), &mut receiving_authentication_payload_buffer);
        let transfer_frame_start = 0usize;
        let mut sent_transfer_frame = transfer_frame;
        let mut rejected_transfer_frame = transfer_frame;

        if let Err(apply_security_function_error) = apply_security_function.apply_security(&mut sent_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, transfer_frame_data_field_end, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None) {
            panic!("apply security failed: {:?}", apply_security_function_error);
        }

        let mut unavailable_transfer_frame = sent_transfer_frame;

        {
            let _borrowed_key_store = key_store.borrow_mut();

            assert_eq!(apply_security_function.apply_security(&mut rejected_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, transfer_frame_data_field_end, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ApplySecurityFunctionError::KeyStoreUnavailable));
            assert_eq!(process_security_function.process_security(&mut unavailable_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ProcessSecurityFunctionError::KeyStoreUnavailable));
        }

        assert_eq!(key_store.borrow_mut().deactivate_recipient_keys(&KeyDeactivationMessage::new(&[AUTHENTICATION_KEY_IDENTIFIER])), Ok(()));
        assert_eq!(apply_security_function.apply_security(&mut rejected_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, transfer_frame_data_field_end, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ApplySecurityFunctionError::KeyStoreError(KeyStoreError::InvalidKeyState)));
        assert_eq!(process_security_function.process_security(&mut sent_transfer_frame[transfer_frame_start..security_trailer_end], SECURITY_HEADER_START, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None).err(), Some(ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::InvalidSecurityParameterIndex)));

    }
}
