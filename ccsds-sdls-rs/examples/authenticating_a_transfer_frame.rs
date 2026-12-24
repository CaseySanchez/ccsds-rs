//! Authenticates a Transfer Frame with the ApplySecurity function at the sending end, verifies it with the ProcessSecurity function at the receiving end, and rejects a replayed Transfer Frame.

use ccsds_sdls_rs::function::CryptographicFunction;
use ccsds_sdls_rs::function::apply_security_function::apply_security_function::ApplySecurityFunction;
use ccsds_sdls_rs::function::process_security_function::process_security_function::ProcessSecurityFunction;
use ccsds_sdls_rs::function::process_security_function::ProcessSecurityFunctionError;
use ccsds_sdls_rs::function::process_security_function::VerificationStatusCode;
use ccsds_sdls_rs::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH;
use ccsds_sdls_rs::service::security_association_management_service::SecurityAssociationContext;
use ccsds_sdls_rs::service::security_association_management_service::SecurityAssociationServiceType;
use ccsds_sdls_rs::service::security_association_management_service::SecurityAssociationState;
use ccsds_sdls_rs::service::security_association_management_service::SpaceDataLinkSecurityParameters;
use ccsds_sdls_rs::service::security_association_management_service::security_association::AuthenticationParameters;
use ccsds_sdls_rs::service::security_association_management_service::security_association::SecurityAssociation;
use ccsds_sdls_rs::service::security_association_management_service::security_association_data_base::End;
use ccsds_sdls_rs::service::security_association_management_service::security_association_data_base::SecurityAssociationDataBase;
use ccsds_skm_rs::function::key::KeyType;
use ccsds_skm_rs::function::key::SessionKeyPurpose;
use ccsds_skm_rs::function::key::key::Key;
use ccsds_skm_rs::function::key_store::key_store::KeyStore;
use ccsds_skm_rs::function::managed_parameters::ManagedParameters;
use ccsds_skm_rs::service::SymmetricKeyManagementParameters;
use ccsds_skm_rs::service::key_activation::KeyActivationMessage;
use core::cell::RefCell;
use core::convert::Infallible;

struct Parameters;

impl SymmetricKeyManagementParameters for Parameters {
    type KeyIdentifier = u16;
    type Challenge = [u8; 16];
    type ChallengeResponse = [u8; 16];
}

// The encodings are used only by the Extended Procedures.
impl SpaceDataLinkSecurityParameters for Parameters {
    type GlobalVirtualChannelIdentifier = u16;
    type GlobalMultiplexerAccessPointIdentifier = Infallible;
    type AuthenticationAlgorithm = ();
    type EncryptionAlgorithm = ();

    fn encode_security_association_context(security_association_context: &SecurityAssociationContext<Self>) -> u32 {
        match security_association_context {
            SecurityAssociationContext::GlobalVirtualChannelIdentifier(global_virtual_channel_identifier) => u32::from(*global_virtual_channel_identifier),
            SecurityAssociationContext::GlobalMultiplexerAccessPointIdentifier(global_multiplexer_access_point_identifier) => match *global_multiplexer_access_point_identifier {},
        }
    }

    fn decode_security_association_context(security_association_context: u32) -> Option<SecurityAssociationContext<Self>> {
        u16::try_from(security_association_context).ok().map(SecurityAssociationContext::GlobalVirtualChannelIdentifier)
    }

    fn encode_encryption_algorithm(_encryption_algorithm: &(), _encryption_cipher_suite: &mut [u8]) -> Option<usize> {
        None
    }

    fn decode_encryption_algorithm(_encryption_cipher_suite: &[u8]) -> Option<()> {
        None
    }

    fn encode_authentication_algorithm(_authentication_algorithm: &(), _authentication_cipher_suite: &mut [u8]) -> Option<usize> {
        None
    }

    fn decode_authentication_algorithm(_authentication_cipher_suite: &[u8]) -> Option<()> {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChecksumError {
    EncryptionNotSupported,
}

// Not a cryptographic algorithm.
struct Checksum;

impl CryptographicFunction<Parameters> for Checksum {
    type Error = ChecksumError;

    fn authenticated_encryption_with_associated_data(&self, _security_association: &SecurityAssociation<'_, Parameters>) -> bool {
        false
    }

    fn update_initialization_vector(&mut self, _security_association: &SecurityAssociation<'_, Parameters>, _initialization_vector: &mut [u8]) -> Result<(), ChecksumError> {
        Ok(())
    }

    fn encrypt(&mut self, _security_association: &SecurityAssociation<'_, Parameters>, _key: &[u8], _initialization_vector: &[u8], _transfer_frame_data_field: &mut [u8]) -> Result<usize, ChecksumError> {
        Err(ChecksumError::EncryptionNotSupported)
    }

    fn decrypt(&mut self, _security_association: &SecurityAssociation<'_, Parameters>, _key: &[u8], _initialization_vector: &[u8], _transfer_frame_data_field: &mut [u8]) -> Result<(), ChecksumError> {
        Err(ChecksumError::EncryptionNotSupported)
    }

    fn compute_message_authentication_code(&mut self, _security_association: &SecurityAssociation<'_, Parameters>, key: &[u8], _initialization_vector: &[u8], authentication_payload: &[u8], message_authentication_code: &mut [u8; MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH]) -> Result<usize, ChecksumError> {
        let checksum = key.iter().chain(authentication_payload).fold(0u64, |checksum, octet| checksum.wrapping_mul(31).wrapping_add(u64::from(*octet)));
        let checksum_octets = checksum.to_be_bytes();

        message_authentication_code[..checksum_octets.len()].copy_from_slice(&checksum_octets);

        Ok(checksum_octets.len())
    }

    fn encrypt_with_associated_data(&mut self, _security_association: &SecurityAssociation<'_, Parameters>, _key: &[u8], _initialization_vector: &[u8], _additional_authenticated_data: &[u8], _plaintext: &mut [u8], _message_authentication_code: &mut [u8; MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH]) -> Result<usize, ChecksumError> {
        Err(ChecksumError::EncryptionNotSupported)
    }

    fn verify_with_associated_data(&mut self, _security_association: &SecurityAssociation<'_, Parameters>, _key: &[u8], _initialization_vector: &[u8], _additional_authenticated_data: &[u8], _ciphertext: &[u8], _message_authentication_code: &[u8]) -> Result<bool, ChecksumError> {
        Err(ChecksumError::EncryptionNotSupported)
    }

    fn decrypt_with_associated_data(&mut self, _security_association: &SecurityAssociation<'_, Parameters>, _key: &[u8], _initialization_vector: &[u8], _additional_authenticated_data: &[u8], _ciphertext: &mut [u8]) -> Result<(), ChecksumError> {
        Err(ChecksumError::EncryptionNotSupported)
    }
}

const GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER: u16 = 7;
const KEY_IDENTIFIER: u16 = 20;

// Both ends hold the same Security Association: a 4-octet Sequence Number and an 8-octet Message Authentication Code.
fn security_association() -> SecurityAssociation<'static, Parameters> {
    SecurityAssociation {
        security_parameter_index: 1,
        state: SecurityAssociationState::Keyed,
        previous_state: None,
        service_type: SecurityAssociationServiceType::Authentication,
        length_sequence_number: 4,
        length_initialization_vector: 0,
        length_pad_length: 0,
        length_message_authentication_code: 8,
        authentication: Some(AuthenticationParameters {
            authentication_algorithm: (),
            authentication_key_identifier: Some(KEY_IDENTIFIER),
            authentication_mask: &[0xFF; 64],
            sequence_number: 0,
            sequence_window: 4,
        }),
        encryption: None,
        initialization_vector: [0u8; 32],
        remove_fill_bytes: false,
    }
}

// A partial Transfer Frame: 4-octet primary header, 6-octet Security Header, 4-octet Transfer Frame Data Field, and 8-octet Security Trailer.
const TRANSFER_FRAME_LENGTH: usize = 22;
const SECURITY_HEADER_LENGTH: usize = 6;
const PRIMARY_HEADER: [u8; 4] = [0x12, 0x34, 0x56, 0x78];
const TRANSFER_FRAME_DATA_FIELD: [u8; 4] = [0xDE, 0xAD, 0xBE, 0xEF];

fn run() -> Result<(), &'static str> {
    // The key store holds one active session key. Each end of a link has its own in practice.
    let mut key_buffer = [0x44u8; 32];

    let key = match Key::<Parameters>::new(KEY_IDENTIFIER, KeyType::SessionKey(SessionKeyPurpose::Authentication), &mut key_buffer) {
        Ok(key) => key,
        Err(_) => return Err("invalid key"),
    };

    let mut keys = [key];

    let mut key_store = match KeyStore::new(ManagedParameters { maximum_number_of_key_identifiers: 1, suspended_state_used: false }, &mut keys) {
        Ok(key_store) => key_store,
        Err(_) => return Err("invalid key store"),
    };

    if key_store.activate_recipient_session_keys(&KeyActivationMessage::new(&[KEY_IDENTIFIER])).is_err() {
        return Err("key activation failed");
    }

    let key_store = RefCell::new(key_store);

    // Start the Security Association on a Virtual Channel at the sending end and the receiving end.
    let mut sending_security_associations = [Some(security_association())];
    let mut sending_security_association_contexts = [None; 1];
    let mut sending_security_association_data_base = SecurityAssociationDataBase::new(End::Sending, &mut sending_security_associations, &mut sending_security_association_contexts);

    if sending_security_association_data_base.start(1, &[SecurityAssociationContext::GlobalVirtualChannelIdentifier(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER)]).is_err() {
        return Err("sending security association start failed");
    }

    let mut receiving_security_associations = [Some(security_association())];
    let mut receiving_security_association_contexts = [None; 1];
    let mut receiving_security_association_data_base = SecurityAssociationDataBase::new(End::Receiving, &mut receiving_security_associations, &mut receiving_security_association_contexts);

    if receiving_security_association_data_base.start(1, &[SecurityAssociationContext::GlobalVirtualChannelIdentifier(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER)]).is_err() {
        return Err("receiving security association start failed");
    }

    let mut sending_authentication_payload_buffer = [0u8; 64];
    let mut receiving_authentication_payload_buffer = [0u8; 64];
    let mut apply_security_function = ApplySecurityFunction::new(sending_security_association_data_base, &key_store, Checksum, &mut sending_authentication_payload_buffer);
    let mut process_security_function = ProcessSecurityFunction::new(receiving_security_association_data_base, &key_store, Checksum, &mut receiving_authentication_payload_buffer);

    let mut transfer_frame = [0u8; TRANSFER_FRAME_LENGTH];
    let primary_header_start = 0;
    let primary_header_end = primary_header_start + PRIMARY_HEADER.len();
    let security_header_start = primary_header_end;
    let security_header_end = security_header_start + SECURITY_HEADER_LENGTH;
    let transfer_frame_data_field_start = security_header_end;
    let transfer_frame_data_field_end = transfer_frame_data_field_start + TRANSFER_FRAME_DATA_FIELD.len();

    transfer_frame[primary_header_start..primary_header_end].copy_from_slice(&PRIMARY_HEADER);
    transfer_frame[transfer_frame_data_field_start..transfer_frame_data_field_end].copy_from_slice(&TRANSFER_FRAME_DATA_FIELD);

    // ApplySecurity fills the Security Header and the Security Trailer, and returns the Transfer Frame from the Security Header through the Security Trailer.
    match apply_security_function.apply_security(&mut transfer_frame, security_header_start, transfer_frame_data_field_end, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None) {
        Ok(protected_transfer_frame) => println!("authenticating_a_transfer_frame: ApplySecurity {:02X?}", protected_transfer_frame),
        Err(_) => return Err("apply security failed"),
    }

    let mut replayed_transfer_frame = transfer_frame;

    // ProcessSecurity verifies the Transfer Frame and returns the Transfer Frame Data Field.
    match process_security_function.process_security(&mut transfer_frame, security_header_start, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None) {
        Ok(transfer_frame_data_field) => {
            println!("authenticating_a_transfer_frame: ProcessSecurity Transfer Frame Data Field {:02X?}", transfer_frame_data_field);

            if *transfer_frame_data_field != TRANSFER_FRAME_DATA_FIELD {
                return Err("unexpected transfer frame data field");
            }
        },
        Err(_) => return Err("process security failed"),
    }

    // A replayed Transfer Frame fails verification.
    match process_security_function.process_security(&mut replayed_transfer_frame, security_header_start, &GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, None) {
        Ok(_) => Err("replayed transfer frame accepted"),
        Err(process_security_function_error) => {
            println!("authenticating_a_transfer_frame: ProcessSecurity replayed Transfer Frame {:?}", process_security_function_error);

            if process_security_function_error != ProcessSecurityFunctionError::VerificationFailure(VerificationStatusCode::AntiReplaySequenceNumberFailure) {
                return Err("unexpected process security error");
            }

            Ok(())
        },
    }
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("authenticating_a_transfer_frame: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("authenticating_a_transfer_frame: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
