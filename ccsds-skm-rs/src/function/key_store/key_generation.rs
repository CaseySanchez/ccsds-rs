use crate::function::Cryptography;
use crate::function::key::KeyState;
use crate::function::key_store::KeyStoreError;
use crate::function::key_store::key_store::KeyRequirement;
use crate::function::key_store::key_store::KeyStore;
use crate::service::SymmetricKeyManagementParameters;
use crate::service::key_generation::KeyGenerationMessage;

impl<Parameters: SymmetricKeyManagementParameters> KeyStore<'_, '_, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.7.3.2 Generation of Session Keys
    pub fn generate_initiator_session_keys<'a, KeyManagementCryptography: Cryptography<Parameters>>(&mut self, master_key_identifier: Parameters::KeyIdentifier, session_key_identifiers: &'a [Parameters::KeyIdentifier], cryptography: &mut KeyManagementCryptography) -> Result<KeyGenerationMessage<'a, Parameters>, KeyStoreError<KeyManagementCryptography::Error>> {
        match self.generate_session_keys(master_key_identifier, session_key_identifiers, cryptography) {
            Ok(()) => Ok(KeyGenerationMessage::new(master_key_identifier, session_key_identifiers)),
            Err(key_store_error) => Err(key_store_error),
        }
    }

    /// CCSDS 354.0-M-1 - 4.3.7.3.3 Generation of Session Keys
    pub fn generate_recipient_session_keys<KeyManagementCryptography: Cryptography<Parameters>>(&mut self, key_generation_message: &KeyGenerationMessage<'_, Parameters>, cryptography: &mut KeyManagementCryptography) -> Result<(), KeyStoreError<KeyManagementCryptography::Error>> {
        self.generate_session_keys(key_generation_message.master_key_identifier, key_generation_message.session_key_identifiers, cryptography)
    }

    /// CCSDS 354.0-M-1 - 4.3.7.3.2 Generation of Session Keys
    fn generate_session_keys<KeyManagementCryptography: Cryptography<Parameters>>(&mut self, master_key_identifier: Parameters::KeyIdentifier, session_key_identifiers: &[Parameters::KeyIdentifier], cryptography: &mut KeyManagementCryptography) -> Result<(), KeyStoreError<KeyManagementCryptography::Error>> {
        let master_key_index = match self.master_key(master_key_identifier, &[KeyState::PreActivation]) {
            Ok(master_key_index) => master_key_index,
            Err(key_store_error) => return Err(key_store_error),
        };

        if let Err(key_store_error) = self.check(session_key_identifiers, KeyRequirement::SessionKey, &[KeyState::Destroyed]) {
            return Err(key_store_error);
        }

        for session_key_identifier in session_key_identifiers.iter() {
            let session_key_index = match self.position(*session_key_identifier) {
                Ok(session_key_index) => session_key_index,
                Err(key_store_error) => return Err(key_store_error),
            };

            let master_key_and_session_key = if master_key_index < session_key_index {
                match self.keys.split_at_mut_checked(session_key_index) {
                    Some((keys_before_session_key, keys_from_session_key)) => keys_before_session_key.get(master_key_index).zip(keys_from_session_key.first_mut()),
                    None => None,
                }
            } else {
                match self.keys.split_at_mut_checked(master_key_index) {
                    Some((keys_before_master_key, keys_from_master_key)) => keys_from_master_key.first().zip(keys_before_master_key.get_mut(session_key_index)),
                    None => None,
                }
            };

            let (master_key, session_key) = match master_key_and_session_key {
                Some(master_key_and_session_key) => master_key_and_session_key,
                None => return Err(KeyStoreError::UnknownKeyIdentifier),
            };

            if let Err(cryptography_error) = cryptography.generate_session_key(master_key.material(), *session_key_identifier, session_key.material_mut()) {
                for session_key_identifier in session_key_identifiers.iter() {
                    if let Some(key) = self.keys.iter_mut().find(|key| key.key_identifier == *session_key_identifier) {
                        key.set_state(KeyState::Destroyed);
                    }
                }

                return Err(KeyStoreError::CryptographyError(cryptography_error));
            }
        }

        self.keys[master_key_index].set_state(KeyState::Active);

        for session_key_identifier in session_key_identifiers.iter() {
            if let Some(key) = self.keys.iter_mut().find(|key| key.key_identifier == *session_key_identifier) {
                key.set_state(KeyState::PreActivation);
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::key::KeyState;
    use crate::function::key::key::Key;
    use crate::function::key_store::KeyStoreError;
    use crate::function::test::COMMAND_MASTER_KEY_IDENTIFIER;
    use crate::function::test::MASTER_KEY_IDENTIFIER;
    use crate::function::test::TestCryptography;
    use crate::function::test::TestCryptographyError;
    use crate::function::test::key_store_fixture;

    #[test]
    fn generates_session_keys() {
        key_store_fixture!(initiator, false);
        key_store_fixture!(recipient, false);

        let mut cryptography = TestCryptography::new();
        let key_generation_message = initiator.generate_initiator_session_keys(MASTER_KEY_IDENTIFIER, &[12, 13], &mut cryptography).unwrap();

        assert_eq!(recipient.generate_recipient_session_keys(&key_generation_message, &mut cryptography), Ok(()));

        for key_store in [&initiator, &recipient] {
            assert_eq!(key_store.get(MASTER_KEY_IDENTIFIER).map(Key::state), Some(KeyState::Active));
            assert_eq!(key_store.get(12).map(|key| (key.state(), key.material() == [0x1D, 0x1C, 0x1F, 0x1E])), Some((KeyState::PreActivation, true)));
            assert_eq!(key_store.get(13).map(|key| (key.state(), key.material() == [0x1C, 0x1D, 0x1E, 0x1F])), Some((KeyState::PreActivation, true)));
        }
    }

    #[test]
    fn rejects_invalid_key_generation() {
        key_store_fixture!(key_store, false);

        assert_eq!(key_store.generate_initiator_session_keys(COMMAND_MASTER_KEY_IDENTIFIER, &[12], &mut TestCryptography::new()), Err(KeyStoreError::InvalidKeyType));
        assert_eq!(key_store.generate_initiator_session_keys(MASTER_KEY_IDENTIFIER, &[10], &mut TestCryptography::new()), Err(KeyStoreError::InvalidKeyState));
        assert_eq!(key_store.generate_initiator_session_keys(MASTER_KEY_IDENTIFIER, &[12, 13], &mut TestCryptography::failing_after(1)), Err(KeyStoreError::CryptographyError(TestCryptographyError::Failure)));
        assert_eq!(key_store.get(12).map(|key| (key.state(), key.material() == [0u8; 4])), Some((KeyState::Destroyed, true)));
        assert_eq!(key_store.get(MASTER_KEY_IDENTIFIER).map(Key::state), Some(KeyState::PreActivation));
        assert_eq!(key_store.activate_initiator_session_keys(&[MASTER_KEY_IDENTIFIER]).map(|_| ()), Ok(()));
        assert_eq!(key_store.generate_initiator_session_keys(MASTER_KEY_IDENTIFIER, &[12], &mut TestCryptography::new()), Err(KeyStoreError::InvalidKeyState));
    }
}
