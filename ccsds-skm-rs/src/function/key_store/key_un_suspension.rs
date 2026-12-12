use crate::function::key::KeyState;
use crate::function::key_store::KeyStoreError;
use crate::function::key_store::key_store::KeyRequirement;
use crate::function::key_store::key_store::KeyStore;
use crate::service::SymmetricKeyManagementParameters;
use crate::service::key_un_suspension::KeyUnSuspensionMessage;

impl<Parameters: SymmetricKeyManagementParameters> KeyStore<'_, '_, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.9.3.2 Un-Suspension of the Set of Keys at Initiator Side
    pub fn un_suspend_initiator_keys<'a>(&mut self, key_identifiers: &'a [Parameters::KeyIdentifier]) -> Result<KeyUnSuspensionMessage<'a, Parameters>, KeyStoreError> {
        match self.transition(key_identifiers, KeyRequirement::AnyKey, &[KeyState::Suspended], KeyState::Active) {
            Ok(()) => Ok(KeyUnSuspensionMessage::new(key_identifiers)),
            Err(key_store_error) => Err(key_store_error),
        }
    }

    /// CCSDS 354.0-M-1 - 4.3.9.3.4 Un-Suspension of the Set of Keys at Recipient Side
    pub fn un_suspend_recipient_keys(&mut self, key_un_suspension_message: &KeyUnSuspensionMessage<'_, Parameters>) -> Result<(), KeyStoreError> {
        self.transition(key_un_suspension_message.key_identifiers, KeyRequirement::AnyKey, &[KeyState::Suspended], KeyState::Active)
    }
}

#[cfg(test)]
mod test {
    use crate::function::key::KeyState;
    use crate::function::key::key::Key;
    use crate::function::key_store::KeyStoreError;
    use crate::function::test::key_store_fixture;
    use crate::service::key_activation::KeyActivationMessage;
    use crate::service::key_suspension::KeySuspensionMessage;
    use crate::service::key_un_suspension::KeyUnSuspensionMessage;

    #[test]
    fn un_suspends_keys() {
        key_store_fixture!(initiator, true);
        key_store_fixture!(recipient, true);

        assert_eq!(initiator.activate_initiator_session_keys(&[10]).map(|_| ()), Ok(()));
        assert_eq!(initiator.suspend_initiator_keys(&[10]).map(|_| ()), Ok(()));
        assert_eq!(recipient.activate_recipient_session_keys(&KeyActivationMessage::new(&[10])), Ok(()));
        assert_eq!(recipient.suspend_recipient_keys(&KeySuspensionMessage::new(&[10])), Ok(()));

        let key_un_suspension_message = initiator.un_suspend_initiator_keys(&[10]).unwrap();

        assert_eq!(recipient.un_suspend_recipient_keys(&key_un_suspension_message), Ok(()));
        assert_eq!(initiator.get(10).map(Key::state), Some(KeyState::Active));
        assert_eq!(recipient.get(10).map(Key::state), Some(KeyState::Active));
    }

    #[test]
    fn rejects_invalid_key_un_suspension() {
        key_store_fixture!(key_store, true);

        assert_eq!(key_store.un_suspend_initiator_keys(&[10]), Err(KeyStoreError::InvalidKeyState));
        assert_eq!(key_store.un_suspend_recipient_keys(&KeyUnSuspensionMessage::new(&[99])), Err(KeyStoreError::UnknownKeyIdentifier));
    }
}
