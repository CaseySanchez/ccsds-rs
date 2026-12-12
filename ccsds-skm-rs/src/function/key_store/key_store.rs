use crate::function::key::CryptographicOperation;
use crate::function::key::KeyState;
use crate::function::key::KeyType;
use crate::function::key::MasterKeyPurpose;
use crate::function::key::key::Key;
use crate::function::key_store::KeyStoreError;
use crate::function::managed_parameters::ManagedParameters;
use crate::service::SymmetricKeyManagementParameters;

/// CCSDS 354.0-M-1 - 4.1 Overview
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyRequirement {
    AnyKey,
    SessionKey,
}

/// CCSDS 354.0-M-1 - 4.3.6.1 Overview
#[derive(Debug, PartialEq, Eq)]
pub struct KeyStore<'p, 'b, Parameters: SymmetricKeyManagementParameters> {
    pub managed_parameters: ManagedParameters,
    pub(crate) keys: &'p mut [Key<'b, Parameters>],
}

impl<'p, 'b, Parameters: SymmetricKeyManagementParameters> KeyStore<'p, 'b, Parameters> {
    /// CCSDS 354.0-M-1 - 4.1 Overview
    pub fn new(managed_parameters: ManagedParameters, keys: &'p mut [Key<'b, Parameters>]) -> Result<Self, KeyStoreError> {
        for (index, key) in keys.iter().enumerate() {
            let duplicate_start = index + 1;

            if keys[duplicate_start..].iter().any(|other| other.key_identifier == key.key_identifier) {
                return Err(KeyStoreError::DuplicateKeyIdentifier);
            }
        }

        Ok(Self { managed_parameters, keys })
    }

    /// CCSDS 354.0-M-1 - 3.2.1.3 Key Lifecycle State Model
    pub fn keys(&self) -> &[Key<'b, Parameters>] {
        self.keys
    }

    /// CCSDS 354.0-M-1 - 3.2.1.3 Key Lifecycle State Model
    pub fn get(&self, key_identifier: Parameters::KeyIdentifier) -> Option<&Key<'b, Parameters>> {
        self.keys.iter().find(|key| key.key_identifier == key_identifier)
    }

    /// CCSDS 354.0-M-1 - 3.2.5.2 General
    pub fn key(&self, key_identifier: Parameters::KeyIdentifier, key_type: KeyType, cryptographic_operation: CryptographicOperation) -> Result<&[u8], KeyStoreError> {
        let key = match self.get(key_identifier) {
            Some(key) => key,
            None => return Err(KeyStoreError::UnknownKeyIdentifier),
        };

        if key.key_type != key_type {
            return Err(KeyStoreError::InvalidKeyType);
        }

        match key.key(cryptographic_operation) {
            Ok(key) => Ok(key),
            Err(key_error) => Err(KeyStoreError::KeyError(key_error)),
        }
    }

    /// CCSDS 354.0-M-1 - 3.2.3.2 Transitions from Active State
    pub fn end_of_operational_lifetime(&mut self, key_identifier: Parameters::KeyIdentifier) -> Result<(), KeyStoreError> {
        self.transition(core::slice::from_ref(&key_identifier), KeyRequirement::AnyKey, &[KeyState::Active], KeyState::Deactivated)
    }

    /// CCSDS 354.0-M-1 - 3.2.7.2 Compromised Key Attribute
    pub fn compromise(&mut self, key_identifier: Parameters::KeyIdentifier) -> Result<(), KeyStoreError> {
        match self.keys.iter_mut().find(|key| key.key_identifier == key_identifier) {
            Some(key) => {
                key.compromise();
                Ok(())
            },
            None => Err(KeyStoreError::UnknownKeyIdentifier),
        }
    }

    /// CCSDS 354.0-M-1 - 3.2.1.3 Key Lifecycle State Model
    pub(crate) fn position<CryptographyError>(&self, key_identifier: Parameters::KeyIdentifier) -> Result<usize, KeyStoreError<CryptographyError>> {
        match self.keys.iter().position(|key| key.key_identifier == key_identifier) {
            Some(index) => Ok(index),
            None => Err(KeyStoreError::UnknownKeyIdentifier),
        }
    }

    /// CCSDS 354.0-M-1 - 4.1 Overview
    pub(crate) fn check_number_of_key_identifiers<CryptographyError>(&self, number_of_key_identifiers: usize) -> Result<(), KeyStoreError<CryptographyError>> {
        if number_of_key_identifiers > self.managed_parameters.maximum_number_of_key_identifiers {
            return Err(KeyStoreError::TooManyKeyIdentifiers);
        }

        Ok(())
    }

    /// CCSDS 354.0-M-1 - 4.3 Key Management Service Procedures
    pub(crate) fn check<CryptographyError>(&self, key_identifiers: &[Parameters::KeyIdentifier], key_requirement: KeyRequirement, states: &[KeyState]) -> Result<(), KeyStoreError<CryptographyError>> {
        if let Err(key_store_error) = self.check_number_of_key_identifiers(key_identifiers.len()) {
            return Err(key_store_error);
        }

        for key_identifier in key_identifiers.iter() {
            let key = match self.get(*key_identifier) {
                Some(key) => key,
                None => return Err(KeyStoreError::UnknownKeyIdentifier),
            };

            if key_requirement == KeyRequirement::SessionKey && !matches!(key.key_type, KeyType::SessionKey(_)) {
                return Err(KeyStoreError::InvalidKeyType);
            }

            if !states.contains(&key.state()) {
                return Err(KeyStoreError::InvalidKeyState);
            }
        }

        Ok(())
    }

    /// CCSDS 354.0-M-1 - 4.3 Key Management Service Procedures
    pub(crate) fn transition<CryptographyError>(&mut self, key_identifiers: &[Parameters::KeyIdentifier], key_requirement: KeyRequirement, states: &[KeyState], state: KeyState) -> Result<(), KeyStoreError<CryptographyError>> {
        if state == KeyState::Suspended && !self.managed_parameters.suspended_state_used {
            return Err(KeyStoreError::SuspendedStateNotUsed);
        }

        if let Err(key_store_error) = self.check(key_identifiers, key_requirement, states) {
            return Err(key_store_error);
        }

        for key_identifier in key_identifiers.iter() {
            if let Some(key) = self.keys.iter_mut().find(|key| key.key_identifier == *key_identifier) {
                key.set_state(state);
            }
        }

        Ok(())
    }

    /// CCSDS 354.0-M-1 - 3.1.2 Master Keys
    pub(crate) fn master_key<CryptographyError>(&self, master_key_identifier: Parameters::KeyIdentifier, states: &[KeyState]) -> Result<usize, KeyStoreError<CryptographyError>> {
        let master_key_index = match self.position(master_key_identifier) {
            Ok(master_key_index) => master_key_index,
            Err(key_store_error) => return Err(key_store_error),
        };

        let master_key = &self.keys[master_key_index];

        if master_key.key_type != KeyType::MasterKey(MasterKeyPurpose::SessionKeyProtection) {
            return Err(KeyStoreError::InvalidKeyType);
        }

        if !states.contains(&master_key.state()) {
            return Err(KeyStoreError::InvalidKeyState);
        }

        Ok(master_key_index)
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
    use crate::function::key_store::key_store::KeyStore;
    use crate::function::managed_parameters::ManagedParameters;
    use crate::function::test::TestParameters;
    use crate::function::test::key_store_fixture;

    #[test]
    fn rejects_duplicate_key_identifiers() {
        let mut key_buffers = [[1u8; 4]; 2];
        let [key_buffer_1, key_buffer_2] = key_buffers.each_mut();
        let mut keys = [Key::<TestParameters>::new(10, KeyType::SessionKey(SessionKeyPurpose::Encryption), key_buffer_1).unwrap(), Key::new(10, KeyType::SessionKey(SessionKeyPurpose::Encryption), key_buffer_2).unwrap()];

        assert_eq!(KeyStore::new(ManagedParameters { maximum_number_of_key_identifiers: 4, suspended_state_used: false }, &mut keys), Err(KeyStoreError::DuplicateKeyIdentifier));
    }

    #[test]
    fn provides_keys_for_cryptographic_operations() {
        key_store_fixture!(key_store, false);

        assert_eq!(key_store.keys().len(), 6);
        assert_eq!(key_store.key(10, KeyType::SessionKey(SessionKeyPurpose::Encryption), CryptographicOperation::ProtectionOfNewInformation), Err(KeyStoreError::KeyError(KeyError::InvalidKeyState)));
        assert_eq!(key_store.activate_initiator_session_keys(&[10]).map(|key_activation_message| key_activation_message.key_identifiers), Ok(&[10u16][..]));
        assert_eq!(key_store.key(10, KeyType::SessionKey(SessionKeyPurpose::Encryption), CryptographicOperation::ProtectionOfNewInformation), Ok(&[0x33u8; 4][..]));
        assert_eq!(key_store.key(10, KeyType::SessionKey(SessionKeyPurpose::Authentication), CryptographicOperation::ProtectionOfNewInformation), Err(KeyStoreError::InvalidKeyType));
        assert_eq!(key_store.key(99, KeyType::SessionKey(SessionKeyPurpose::Encryption), CryptographicOperation::ProtectionOfNewInformation), Err(KeyStoreError::UnknownKeyIdentifier));
    }

    #[test]
    fn deactivates_keys_at_end_of_operational_lifetime() {
        key_store_fixture!(key_store, false);

        assert_eq!(key_store.end_of_operational_lifetime(10), Err(KeyStoreError::InvalidKeyState));
        assert_eq!(key_store.activate_initiator_session_keys(&[10]).map(|_| ()), Ok(()));
        assert_eq!(key_store.end_of_operational_lifetime(10), Ok(()));
        assert_eq!(key_store.get(10).map(Key::state), Some(KeyState::Deactivated));
        assert_eq!(key_store.key(10, KeyType::SessionKey(SessionKeyPurpose::Encryption), CryptographicOperation::ProcessingOfAlreadyProtectedInformation), Ok(&[0x33u8; 4][..]));
        assert_eq!(key_store.end_of_operational_lifetime(99), Err(KeyStoreError::UnknownKeyIdentifier));
    }

    #[test]
    fn marks_keys_compromised() {
        key_store_fixture!(key_store, false);

        assert_eq!(key_store.compromise(12), Ok(()));
        assert_eq!(key_store.get(12).map(Key::compromised), Some(true));
        assert_eq!(key_store.compromise(99), Err(KeyStoreError::UnknownKeyIdentifier));
    }
}
