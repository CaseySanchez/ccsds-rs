//! Activates a session key at the Initiator and the Recipient through a Key Activation message, reads it for an operation its type permits, and deactivates it through a Key Deactivation message.

use ccsds_skm_rs::function::key::CryptographicOperation;
use ccsds_skm_rs::function::key::KeyState;
use ccsds_skm_rs::function::key::KeyType;
use ccsds_skm_rs::function::key::SessionKeyPurpose;
use ccsds_skm_rs::function::key::key::Key;
use ccsds_skm_rs::function::key_store::key_store::KeyStore;
use ccsds_skm_rs::function::managed_parameters::ManagedParameters;
use ccsds_skm_rs::service::SymmetricKeyManagementParameters;

struct Parameters;

impl SymmetricKeyManagementParameters for Parameters {
    type KeyIdentifier = u16;
    type Challenge = [u8; 16];
    type ChallengeResponse = [u8; 16];
}

const SESSION_KEY_IDENTIFIER: u16 = 20;

const MANAGED_PARAMETERS: ManagedParameters = ManagedParameters {
    maximum_number_of_key_identifiers: 1,
    suspended_state_used: false,
};

fn run() -> Result<(), &'static str> {
    // The Initiator and the Recipient hold the same pre-activation session key.
    let key_type = KeyType::SessionKey(SessionKeyPurpose::Authentication);
    let mut initiator_key_buffer = [0x44u8; 32];
    let mut recipient_key_buffer = [0x44u8; 32];

    let initiator_key = match Key::<Parameters>::new(SESSION_KEY_IDENTIFIER, key_type, &mut initiator_key_buffer) {
        Ok(initiator_key) => initiator_key,
        Err(_) => return Err("invalid initiator key"),
    };

    let recipient_key = match Key::<Parameters>::new(SESSION_KEY_IDENTIFIER, key_type, &mut recipient_key_buffer) {
        Ok(recipient_key) => recipient_key,
        Err(_) => return Err("invalid recipient key"),
    };

    let mut initiator_keys = [initiator_key];
    let mut recipient_keys = [recipient_key];

    let mut initiator_key_store = match KeyStore::new(MANAGED_PARAMETERS, &mut initiator_keys) {
        Ok(initiator_key_store) => initiator_key_store,
        Err(_) => return Err("invalid initiator key store"),
    };

    let mut recipient_key_store = match KeyStore::new(MANAGED_PARAMETERS, &mut recipient_keys) {
        Ok(recipient_key_store) => recipient_key_store,
        Err(_) => return Err("invalid recipient key store"),
    };

    // Key Activation: the Initiator returns the message for the caller to transfer to the Recipient.
    let key_activation_message = match initiator_key_store.activate_initiator_session_keys(&[SESSION_KEY_IDENTIFIER]) {
        Ok(key_activation_message) => key_activation_message,
        Err(_) => return Err("initiator key activation failed"),
    };

    println!("activating_and_deactivating_a_session_key: Key Activation message, Key Identifiers {:?}", key_activation_message.key_identifiers);

    if recipient_key_store.activate_recipient_session_keys(&key_activation_message).is_err() {
        return Err("recipient key activation failed");
    }

    // An active key is available for the operations that its type permits.
    let key = match recipient_key_store.key(SESSION_KEY_IDENTIFIER, key_type, CryptographicOperation::ProcessingOfAlreadyProtectedInformation) {
        Ok(key) => key,
        Err(_) => return Err("key unavailable"),
    };

    println!("activating_and_deactivating_a_session_key: Key {SESSION_KEY_IDENTIFIER} {key:02X?}");

    if key != [0x44; 32] {
        return Err("unexpected key");
    }

    // Key Deactivation: the Initiator returns the message for the caller to transfer to the Recipient.
    let key_deactivation_message = match initiator_key_store.deactivate_initiator_keys(&[SESSION_KEY_IDENTIFIER]) {
        Ok(key_deactivation_message) => key_deactivation_message,
        Err(_) => return Err("initiator key deactivation failed"),
    };

    println!("activating_and_deactivating_a_session_key: Key Deactivation message, Key Identifiers {:?}", key_deactivation_message.key_identifiers);

    if recipient_key_store.deactivate_recipient_keys(&key_deactivation_message).is_err() {
        return Err("recipient key deactivation failed");
    }

    let key_state = recipient_key_store.get(SESSION_KEY_IDENTIFIER).map(|key| key.state());

    println!("activating_and_deactivating_a_session_key: Key {SESSION_KEY_IDENTIFIER} {key_state:?}");

    if key_state != Some(KeyState::Deactivated) {
        return Err("unexpected key state");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("activating_and_deactivating_a_session_key: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("activating_and_deactivating_a_session_key: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
