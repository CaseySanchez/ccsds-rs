# ccsds-skm-rs

Implements the [CCSDS 354.0-M-1 Symmetric Key Management](https://ccsds.org/publications/magentabooks/entry/3142/) standard.

## Dependencies

None. CCSDS 354.0-M-1 contains no normative references (1.8).

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the messages exchanged by the key management service procedures (4.3). |
| [function](./src/function/) | Implements the key types and key lifecycle (3), the key management service procedures (4.3), and the managed parameters (4.1). |

## Examples

The Initiator and the Recipient each hold a `KeyStore`, which performs no I/O. Each procedure returns the message that the document defines, for the caller to transfer to the other end, where the matching method takes it. The caller supplies the key buffers and, for the procedures that need it, an implementation of `Cryptography`.

### Activating and Deactivating a Session Key

```rust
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

let managed_parameters = ManagedParameters {
    maximum_number_of_key_identifiers: 1,
    suspended_state_used: false,
};

// The Initiator and the Recipient hold the same pre-activation session key.
let key_type = KeyType::SessionKey(SessionKeyPurpose::Authentication);
let mut initiator_key_buffer = [0x44u8; 32];
let mut recipient_key_buffer = [0x44u8; 32];

let initiator_key = match Key::<Parameters>::new(SESSION_KEY_IDENTIFIER, key_type, &mut initiator_key_buffer) {
    Ok(initiator_key) => initiator_key,
    Err(key_error) => panic!("invalid key: {:?}", key_error),
};

let recipient_key = match Key::<Parameters>::new(SESSION_KEY_IDENTIFIER, key_type, &mut recipient_key_buffer) {
    Ok(recipient_key) => recipient_key,
    Err(key_error) => panic!("invalid key: {:?}", key_error),
};

let mut initiator_keys = [initiator_key];
let mut recipient_keys = [recipient_key];

let mut initiator_key_store = match KeyStore::new(managed_parameters, &mut initiator_keys) {
    Ok(initiator_key_store) => initiator_key_store,
    Err(key_store_error) => panic!("invalid key store: {:?}", key_store_error),
};

let mut recipient_key_store = match KeyStore::new(managed_parameters, &mut recipient_keys) {
    Ok(recipient_key_store) => recipient_key_store,
    Err(key_store_error) => panic!("invalid key store: {:?}", key_store_error),
};

// Key Activation: transfer the message to the Recipient.
let key_activation_message = match initiator_key_store.activate_initiator_session_keys(&[SESSION_KEY_IDENTIFIER]) {
    Ok(key_activation_message) => key_activation_message,
    Err(key_store_error) => panic!("key activation failed: {:?}", key_store_error),
};

if let Err(key_store_error) = recipient_key_store.activate_recipient_session_keys(&key_activation_message) {
    panic!("key activation failed: {:?}", key_store_error);
}

// An active key is available for the operations that its type permits.
let key = match recipient_key_store.key(SESSION_KEY_IDENTIFIER, key_type, CryptographicOperation::ProcessingOfAlreadyProtectedInformation) {
    Ok(key) => key,
    Err(key_store_error) => panic!("key unavailable: {:?}", key_store_error),
};

assert_eq!(key, &[0x44; 32]);

// Key Deactivation: transfer the message to the Recipient.
let key_deactivation_message = match initiator_key_store.deactivate_initiator_keys(&[SESSION_KEY_IDENTIFIER]) {
    Ok(key_deactivation_message) => key_deactivation_message,
    Err(key_store_error) => panic!("key deactivation failed: {:?}", key_store_error),
};

if let Err(key_store_error) = recipient_key_store.deactivate_recipient_keys(&key_deactivation_message) {
    panic!("key deactivation failed: {:?}", key_store_error);
}

assert_eq!(recipient_key_store.get(SESSION_KEY_IDENTIFIER).map(|key| key.state()), Some(KeyState::Deactivated));
```
