use crate::function::key::KeyState;
use crate::function::key_store::KeyStoreError;
use crate::function::key_store::key_store::KeyRequirement;
use crate::function::key_store::key_store::KeyStore;
use crate::service::SymmetricKeyManagementParameters;
use crate::service::key_destruction::KeyDestructionMessage;

impl<Parameters: SymmetricKeyManagementParameters> KeyStore<'_, '_, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.3.3.2 Destruction of Initiator Session Keys
    pub fn destroy_initiator_session_keys<'a>(&mut self, key_identifiers: &'a [Parameters::KeyIdentifier]) -> Result<KeyDestructionMessage<'a, Parameters>, KeyStoreError> {
        match self.transition(key_identifiers, KeyRequirement::SessionKey, &[KeyState::PreActivation, KeyState::Active, KeyState::Suspended, KeyState::Deactivated], KeyState::Destroyed) {
            Ok(()) => Ok(KeyDestructionMessage::new(key_identifiers)),
            Err(key_store_error) => Err(key_store_error),
        }
    }

    /// CCSDS 354.0-M-1 - 4.3.3.3.4 Destruction of Recipient Session Keys
    pub fn destroy_recipient_session_keys(&mut self, key_destruction_message: &KeyDestructionMessage<'_, Parameters>) -> Result<(), KeyStoreError> {
        self.transition(key_destruction_message.key_identifiers, KeyRequirement::SessionKey, &[KeyState::PreActivation, KeyState::Active, KeyState::Suspended, KeyState::Deactivated], KeyState::Destroyed)
    }
}

#[cfg(test)]
mod test {
    use crate::function::key::KeyState;
    use crate::function::key::key::Key;
    use crate::function::key_store::KeyStoreError;
    use crate::function::test::MASTER_KEY_IDENTIFIER;
    use crate::function::test::key_store_fixture;
    use crate::service::key_destruction::KeyDestructionMessage;

    #[test]
    fn destroys_session_keys() {
        key_store_fixture!(initiator, false);
        key_store_fixture!(recipient, false);

        assert_eq!(initiator.activate_initiator_session_keys(&[10]).map(|_| ()), Ok(()));
        assert_eq!(initiator.deactivate_initiator_keys(&[10]).map(|_| ()), Ok(()));

        let key_destruction_message = initiator.destroy_initiator_session_keys(&[10, 11]).unwrap();

        assert_eq!(recipient.destroy_recipient_session_keys(&key_destruction_message), Ok(()));
        assert_eq!(initiator.get(10).map(|key| (key.state(), key.material() == [0u8; 4])), Some((KeyState::Destroyed, true)));
        assert_eq!(recipient.get(11).map(|key| (key.state(), key.material() == [0u8; 4])), Some((KeyState::Destroyed, true)));
    }

    #[test]
    fn rejects_invalid_key_destruction() {
        key_store_fixture!(key_store, false);

        assert_eq!(key_store.destroy_initiator_session_keys(&[MASTER_KEY_IDENTIFIER]), Err(KeyStoreError::InvalidKeyType));
        assert_eq!(key_store.destroy_recipient_session_keys(&KeyDestructionMessage::new(&[10, 12])), Err(KeyStoreError::InvalidKeyState));
        assert_eq!(key_store.get(10).map(Key::state), Some(KeyState::PreActivation));
    }
}
