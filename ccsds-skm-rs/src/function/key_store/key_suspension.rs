use crate::function::key::KeyState;
use crate::function::key_store::KeyStoreError;
use crate::function::key_store::key_store::KeyRequirement;
use crate::function::key_store::key_store::KeyStore;
use crate::service::SymmetricKeyManagementParameters;
use crate::service::key_suspension::KeySuspensionMessage;

impl<Parameters: SymmetricKeyManagementParameters> KeyStore<'_, '_, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.8.3.2 Suspension of the Set of Keys at Initiator Side
    pub fn suspend_initiator_keys<'a>(&mut self, key_identifiers: &'a [Parameters::KeyIdentifier]) -> Result<KeySuspensionMessage<'a, Parameters>, KeyStoreError> {
        match self.transition(key_identifiers, KeyRequirement::AnyKey, &[KeyState::Active], KeyState::Suspended) {
            Ok(()) => Ok(KeySuspensionMessage::new(key_identifiers)),
            Err(key_store_error) => Err(key_store_error),
        }
    }

    /// CCSDS 354.0-M-1 - 4.3.8.3.4 Suspension of the Set of Keys at Recipient Side
    pub fn suspend_recipient_keys(&mut self, key_suspension_message: &KeySuspensionMessage<'_, Parameters>) -> Result<(), KeyStoreError> {
        self.transition(key_suspension_message.key_identifiers, KeyRequirement::AnyKey, &[KeyState::Active], KeyState::Suspended)
    }
}

#[cfg(test)]
mod test {
    use crate::function::key::CryptographicOperation;
    use crate::function::key::KeyError;
    use crate::function::key::KeyState;
    use crate::function::key::KeyType;
    use crate::function::key::SessionKeyPurpose;
    use crate::function::key::key::Key;
    use crate::function::key_store::KeyStoreError;
    use crate::function::test::key_store_fixture;
    use crate::service::key_activation::KeyActivationMessage;
    use crate::service::key_suspension::KeySuspensionMessage;

    #[test]
    fn suspends_keys() {
        key_store_fixture!(initiator, true);
        key_store_fixture!(recipient, true);

        assert_eq!(initiator.activate_initiator_session_keys(&[10]).map(|_| ()), Ok(()));
        assert_eq!(recipient.activate_recipient_session_keys(&KeyActivationMessage::new(&[10])), Ok(()));

        let key_suspension_message = initiator.suspend_initiator_keys(&[10]).unwrap();

        assert_eq!(recipient.suspend_recipient_keys(&key_suspension_message), Ok(()));
        assert_eq!(initiator.get(10).map(Key::state), Some(KeyState::Suspended));
        assert_eq!(recipient.get(10).map(Key::state), Some(KeyState::Suspended));
        assert_eq!(recipient.key(10, KeyType::SessionKey(SessionKeyPurpose::Encryption), CryptographicOperation::ProcessingOfAlreadyProtectedInformation), Err(KeyStoreError::KeyError(KeyError::InvalidKeyState)));
    }

    #[test]
    fn rejects_invalid_key_suspension() {
        key_store_fixture!(unused, false);
        key_store_fixture!(key_store, true);

        assert_eq!(unused.activate_initiator_session_keys(&[10]).map(|_| ()), Ok(()));
        assert_eq!(unused.suspend_initiator_keys(&[10]), Err(KeyStoreError::SuspendedStateNotUsed));
        assert_eq!(key_store.suspend_initiator_keys(&[10]), Err(KeyStoreError::InvalidKeyState));
        assert_eq!(key_store.suspend_recipient_keys(&KeySuspensionMessage::new(&[99])), Err(KeyStoreError::UnknownKeyIdentifier));
    }
}
