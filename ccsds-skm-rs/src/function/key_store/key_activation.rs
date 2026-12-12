use crate::function::key::KeyState;
use crate::function::key_store::KeyStoreError;
use crate::function::key_store::key_store::KeyRequirement;
use crate::function::key_store::key_store::KeyStore;
use crate::service::SymmetricKeyManagementParameters;
use crate::service::key_activation::KeyActivationMessage;

impl<Parameters: SymmetricKeyManagementParameters> KeyStore<'_, '_, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.1.3.2 Activation of Initiator Session Keys
    pub fn activate_initiator_session_keys<'a>(&mut self, key_identifiers: &'a [Parameters::KeyIdentifier]) -> Result<KeyActivationMessage<'a, Parameters>, KeyStoreError> {
        match self.transition(key_identifiers, KeyRequirement::AnyKey, &[KeyState::PreActivation], KeyState::Active) {
            Ok(()) => Ok(KeyActivationMessage::new(key_identifiers)),
            Err(key_store_error) => Err(key_store_error),
        }
    }

    /// CCSDS 354.0-M-1 - 4.3.1.3.4 Activation of Recipient Session Keys
    pub fn activate_recipient_session_keys(&mut self, key_activation_message: &KeyActivationMessage<'_, Parameters>) -> Result<(), KeyStoreError> {
        self.transition(key_activation_message.key_identifiers, KeyRequirement::AnyKey, &[KeyState::PreActivation], KeyState::Active)
    }
}

#[cfg(test)]
mod test {
    use crate::function::key::KeyState;
    use crate::function::key::key::Key;
    use crate::function::key_store::KeyStoreError;
    use crate::function::test::MASTER_KEY_IDENTIFIER;
    use crate::function::test::key_store_fixture;
    use crate::service::key_activation::KeyActivationMessage;

    #[test]
    fn activates_keys() {
        key_store_fixture!(initiator, false);
        key_store_fixture!(recipient, false);

        let key_activation_message = initiator.activate_initiator_session_keys(&[MASTER_KEY_IDENTIFIER, 10]).unwrap();

        assert_eq!(recipient.activate_recipient_session_keys(&key_activation_message), Ok(()));
        assert_eq!(initiator.get(10).map(Key::state), Some(KeyState::Active));
        assert_eq!(recipient.get(MASTER_KEY_IDENTIFIER).map(Key::state), Some(KeyState::Active));
        assert_eq!(recipient.get(10).map(Key::state), Some(KeyState::Active));
    }

    #[test]
    fn rejects_invalid_key_activation() {
        key_store_fixture!(key_store, false);

        assert_eq!(key_store.activate_initiator_session_keys(&[10, 12]), Err(KeyStoreError::InvalidKeyState));
        assert_eq!(key_store.get(10).map(Key::state), Some(KeyState::PreActivation));
        assert_eq!(key_store.activate_initiator_session_keys(&[10, 99]), Err(KeyStoreError::UnknownKeyIdentifier));
        assert_eq!(key_store.activate_recipient_session_keys(&KeyActivationMessage::new(&[1, 2, 10, 11, 12])), Err(KeyStoreError::TooManyKeyIdentifiers));
    }
}
