use crate::function::Cryptography;
use crate::function::key::KeyState;
use crate::function::key::KeyType;
use crate::function::key_store::KeyStoreError;
use crate::function::key_store::key_store::KeyRequirement;
use crate::function::key_store::key_store::KeyStore;
use crate::service::SymmetricKeyManagementParameters;
use crate::service::over_the_air_rekeying::OverTheAirRekeyingMessage;

impl<Parameters: SymmetricKeyManagementParameters> KeyStore<'_, '_, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.5.3.2 Protection of Set of Session Keys
    pub fn protect_set_of_session_keys<'a, KeyManagementCryptography: Cryptography<Parameters>>(&mut self, master_key_identifier: Parameters::KeyIdentifier, session_key_identifiers: &[Parameters::KeyIdentifier], cryptography: &mut KeyManagementCryptography, protected_set_of_session_keys: &'a mut [u8]) -> Result<OverTheAirRekeyingMessage<'a, Parameters>, KeyStoreError<KeyManagementCryptography::Error>> {
        let master_key_index = match self.master_key(master_key_identifier, &[KeyState::PreActivation, KeyState::Active]) {
            Ok(master_key_index) => master_key_index,
            Err(key_store_error) => return Err(key_store_error),
        };

        if let Err(key_store_error) = self.check(session_key_identifiers, KeyRequirement::SessionKey, &[KeyState::PreActivation]) {
            return Err(key_store_error);
        }

        let keys = &*self.keys;
        let master_key = keys[master_key_index].material();
        let set_of_session_keys = session_key_identifiers.iter().filter_map(|session_key_identifier| keys.iter().find(|key| key.key_identifier == *session_key_identifier).map(|key| (*session_key_identifier, key.material())));

        let protected_set_of_session_keys_length = match cryptography.protect_set_of_session_keys(master_key, set_of_session_keys, protected_set_of_session_keys) {
            Ok(protected_set_of_session_keys_length) => protected_set_of_session_keys_length,
            Err(cryptography_error) => return Err(KeyStoreError::CryptographyError(cryptography_error)),
        };

        let protected_set_of_session_keys: &'a [u8] = protected_set_of_session_keys;

        let protected_set_of_session_keys = match protected_set_of_session_keys.get(..protected_set_of_session_keys_length) {
            Some(protected_set_of_session_keys) => protected_set_of_session_keys,
            None => return Err(KeyStoreError::InsufficientBufferLength),
        };

        self.keys[master_key_index].set_state(KeyState::Active);

        Ok(OverTheAirRekeyingMessage::new(master_key_identifier, protected_set_of_session_keys))
    }

    /// CCSDS 354.0-M-1 - 4.3.5.3.4 Processing of Set of Protected Session Keys
    pub fn process_set_of_protected_session_keys<KeyManagementCryptography: Cryptography<Parameters>>(&mut self, over_the_air_rekeying_message: &OverTheAirRekeyingMessage<'_, Parameters>, cryptography: &mut KeyManagementCryptography, set_of_session_keys: &mut [u8]) -> Result<(), KeyStoreError<KeyManagementCryptography::Error>> {
        let result = self.store_set_of_session_keys(over_the_air_rekeying_message, cryptography, set_of_session_keys);

        set_of_session_keys.fill(0);
        result
    }

    /// CCSDS 354.0-M-1 - 4.3.5.3.4 Processing of Set of Protected Session Keys
    fn store_set_of_session_keys<KeyManagementCryptography: Cryptography<Parameters>>(&mut self, over_the_air_rekeying_message: &OverTheAirRekeyingMessage<'_, Parameters>, cryptography: &mut KeyManagementCryptography, set_of_session_keys: &mut [u8]) -> Result<(), KeyStoreError<KeyManagementCryptography::Error>> {
        let master_key_index = match self.master_key(over_the_air_rekeying_message.master_key_identifier, &[KeyState::PreActivation, KeyState::Active]) {
            Ok(master_key_index) => master_key_index,
            Err(key_store_error) => return Err(key_store_error),
        };

        let set_of_session_keys_length = match cryptography.process_protected_set_of_session_keys(self.keys[master_key_index].material(), over_the_air_rekeying_message.protected_set_of_session_keys, set_of_session_keys) {
            Ok(set_of_session_keys_length) => set_of_session_keys_length,
            Err(cryptography_error) => return Err(KeyStoreError::CryptographyError(cryptography_error)),
        };

        let set_of_session_keys = match set_of_session_keys.get(..set_of_session_keys_length) {
            Some(set_of_session_keys) => set_of_session_keys,
            None => return Err(KeyStoreError::InsufficientBufferLength),
        };

        let mut number_of_session_keys = 0usize;

        while let Some((session_key_identifier, session_key)) = cryptography.session_key(set_of_session_keys, number_of_session_keys) {
            number_of_session_keys += 1;

            if let Err(key_store_error) = self.check_number_of_key_identifiers(number_of_session_keys) {
                return Err(key_store_error);
            }

            let key = match self.get(session_key_identifier) {
                Some(key) => key,
                None => return Err(KeyStoreError::UnknownKeyIdentifier),
            };

            if !matches!(key.key_type, KeyType::SessionKey(_)) {
                return Err(KeyStoreError::InvalidKeyType);
            }

            if key.state() != KeyState::Destroyed {
                return Err(KeyStoreError::InvalidKeyState);
            }

            if key.material().len() != session_key.len() {
                return Err(KeyStoreError::InvalidKeyLength);
            }
        }

        for index in 0..number_of_session_keys {
            if let Some((session_key_identifier, session_key)) = cryptography.session_key(set_of_session_keys, index)
                && let Some(key) = self.keys.iter_mut().find(|key| key.key_identifier == session_key_identifier)
            {
                key.material_mut().copy_from_slice(session_key);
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
    use crate::service::key_destruction::KeyDestructionMessage;
    use crate::service::over_the_air_rekeying::OverTheAirRekeyingMessage;

    #[test]
    fn rekeys_over_the_air() {
        key_store_fixture!(initiator, false);
        key_store_fixture!(recipient, false);

        let mut cryptography = TestCryptography::new();
        let mut protected_set_of_session_keys = [0u8; 32];
        let mut set_of_session_keys = [0u8; 32];

        assert_eq!(recipient.destroy_recipient_session_keys(&KeyDestructionMessage::new(&[10, 11])), Ok(()));

        let over_the_air_rekeying_message = initiator.protect_set_of_session_keys(MASTER_KEY_IDENTIFIER, &[10, 11], &mut cryptography, &mut protected_set_of_session_keys).unwrap();

        assert_eq!(over_the_air_rekeying_message.protected_set_of_session_keys.len(), 15);
        assert_eq!(initiator.get(MASTER_KEY_IDENTIFIER).map(Key::state), Some(KeyState::Active));
        assert_eq!(recipient.process_set_of_protected_session_keys(&over_the_air_rekeying_message, &mut cryptography, &mut set_of_session_keys), Ok(()));
        assert_eq!(set_of_session_keys, [0u8; 32]);
        assert_eq!(recipient.get(10).map(|key| (key.state(), key.material() == [0x33u8; 4])), Some((KeyState::PreActivation, true)));
        assert_eq!(recipient.get(11).map(|key| (key.state(), key.material() == [0x44u8; 4])), Some((KeyState::PreActivation, true)));
        assert_eq!(recipient.get(MASTER_KEY_IDENTIFIER).map(Key::state), Some(KeyState::PreActivation));
    }

    #[test]
    fn rejects_invalid_over_the_air_rekeying() {
        key_store_fixture!(initiator, false);
        key_store_fixture!(recipient, false);

        let mut cryptography = TestCryptography::new();
        let mut protected_set_of_session_keys = [0u8; 32];
        let mut set_of_session_keys = [0u8; 32];

        assert_eq!(initiator.protect_set_of_session_keys(COMMAND_MASTER_KEY_IDENTIFIER, &[10], &mut cryptography, &mut protected_set_of_session_keys), Err(KeyStoreError::InvalidKeyType));
        assert_eq!(initiator.protect_set_of_session_keys(MASTER_KEY_IDENTIFIER, &[12], &mut cryptography, &mut protected_set_of_session_keys), Err(KeyStoreError::InvalidKeyState));
        assert_eq!(initiator.protect_set_of_session_keys(MASTER_KEY_IDENTIFIER, &[10], &mut TestCryptography::failing_after(0), &mut protected_set_of_session_keys), Err(KeyStoreError::CryptographyError(TestCryptographyError::Failure)));
        assert_eq!(initiator.get(MASTER_KEY_IDENTIFIER).map(Key::state), Some(KeyState::PreActivation));

        let over_the_air_rekeying_message = initiator.protect_set_of_session_keys(MASTER_KEY_IDENTIFIER, &[10], &mut cryptography, &mut protected_set_of_session_keys).unwrap();

        assert_eq!(recipient.process_set_of_protected_session_keys(&over_the_air_rekeying_message, &mut cryptography, &mut set_of_session_keys), Err(KeyStoreError::InvalidKeyState));

        let mut tampered_protected_set_of_session_keys = [0u8; 8];

        tampered_protected_set_of_session_keys.copy_from_slice(over_the_air_rekeying_message.protected_set_of_session_keys);
        tampered_protected_set_of_session_keys[4] ^= 1;

        assert_eq!(recipient.process_set_of_protected_session_keys(&OverTheAirRekeyingMessage::new(MASTER_KEY_IDENTIFIER, &tampered_protected_set_of_session_keys), &mut cryptography, &mut set_of_session_keys), Err(KeyStoreError::CryptographyError(TestCryptographyError::AuthenticationFailure)));
        assert_eq!(recipient.get(10).map(Key::state), Some(KeyState::PreActivation));
    }
}
