use crate::function::key::KeyState;
use crate::function::key_store::KeyStoreError;
use crate::function::key_store::key_store::KeyRequirement;
use crate::function::key_store::key_store::KeyStore;
use crate::service::SymmetricKeyManagementParameters;
use crate::service::key_deactivation::KeyDeactivationMessage;

impl<Parameters: SymmetricKeyManagementParameters> KeyStore<'_, '_, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.2.3.2 Deactivation of Initiator Keys
    pub fn deactivate_initiator_keys<'a>(&mut self, key_identifiers: &'a [Parameters::KeyIdentifier]) -> Result<KeyDeactivationMessage<'a, Parameters>, KeyStoreError> {
        match self.transition(key_identifiers, KeyRequirement::AnyKey, &[KeyState::Active, KeyState::Suspended], KeyState::Deactivated) {
            Ok(()) => Ok(KeyDeactivationMessage::new(key_identifiers)),
            Err(key_store_error) => Err(key_store_error),
        }
    }

    /// CCSDS 354.0-M-1 - 4.3.2.3.4 Deactivation of Recipient Session Keys
    pub fn deactivate_recipient_keys(&mut self, key_deactivation_message: &KeyDeactivationMessage<'_, Parameters>) -> Result<(), KeyStoreError> {
        self.transition(key_deactivation_message.key_identifiers, KeyRequirement::AnyKey, &[KeyState::PreActivation, KeyState::Active, KeyState::Suspended], KeyState::Deactivated)
    }
}

#[cfg(test)]
mod test {
    use crate::function::key::KeyState;
    use crate::function::key::key::Key;
    use crate::function::key_store::KeyStoreError;
    use crate::function::test::key_store_fixture;
    use crate::service::key_activation::KeyActivationMessage;
    use crate::service::key_deactivation::KeyDeactivationMessage;

    #[test]
    fn deactivates_keys() {
        key_store_fixture!(initiator, true);
        key_store_fixture!(recipient, true);

        assert_eq!(initiator.activate_initiator_session_keys(&[10, 11]).map(|_| ()), Ok(()));
        assert_eq!(initiator.suspend_initiator_keys(&[11]).map(|_| ()), Ok(()));
        assert_eq!(recipient.activate_recipient_session_keys(&KeyActivationMessage::new(&[11])), Ok(()));

        let key_deactivation_message = initiator.deactivate_initiator_keys(&[10, 11]).unwrap();

        assert_eq!(recipient.deactivate_recipient_keys(&key_deactivation_message), Ok(()));
        assert_eq!(initiator.get(10).map(Key::state), Some(KeyState::Deactivated));
        assert_eq!(initiator.get(11).map(Key::state), Some(KeyState::Deactivated));
        assert_eq!(recipient.get(10).map(Key::state), Some(KeyState::Deactivated));
        assert_eq!(recipient.get(11).map(Key::state), Some(KeyState::Deactivated));
    }

    #[test]
    fn rejects_invalid_key_deactivation() {
        key_store_fixture!(key_store, false);

        assert_eq!(key_store.deactivate_initiator_keys(&[10]), Err(KeyStoreError::InvalidKeyState));
        assert_eq!(key_store.deactivate_recipient_keys(&KeyDeactivationMessage::new(&[10, 12])), Err(KeyStoreError::InvalidKeyState));
        assert_eq!(key_store.get(10).map(Key::state), Some(KeyState::PreActivation));
    }
}
