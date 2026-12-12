use crate::function::key::CryptographicOperation;
use crate::function::key::KeyError;
use crate::function::key::KeyState;
use crate::function::key::KeyType;
use crate::service::SymmetricKeyManagementParameters;

/// CCSDS 354.0-M-1 - 3.2 Key Lifecycle
#[derive(PartialEq, Eq)]
pub struct Key<'b, Parameters: SymmetricKeyManagementParameters> {
    pub key_identifier: Parameters::KeyIdentifier,
    pub key_type: KeyType,
    state: KeyState,
    compromised: bool,
    key: &'b mut [u8],
}

impl<'b, Parameters: SymmetricKeyManagementParameters> Key<'b, Parameters> {
    /// CCSDS 354.0-M-1 - 3.2.2.1 General
    pub fn new(key_identifier: Parameters::KeyIdentifier, key_type: KeyType, key: &'b mut [u8]) -> Result<Self, KeyError> {
        if key.is_empty() {
            return Err(KeyError::InvalidKeyLength);
        }

        Ok(Self { key_identifier, key_type, state: KeyState::PreActivation, compromised: false, key })
    }

    /// CCSDS 354.0-M-1 - 3.2.6 Destroyed State
    pub fn empty(key_identifier: Parameters::KeyIdentifier, key_type: KeyType, key: &'b mut [u8]) -> Result<Self, KeyError> {
        if key.is_empty() {
            return Err(KeyError::InvalidKeyLength);
        }

        key.fill(0);

        Ok(Self { key_identifier, key_type, state: KeyState::Destroyed, compromised: false, key })
    }

    /// CCSDS 354.0-M-1 - 3.2.1.3 Key Lifecycle State Model
    pub fn state(&self) -> KeyState {
        self.state
    }

    /// CCSDS 354.0-M-1 - 3.2.7.2 Compromised Key Attribute
    pub fn compromised(&self) -> bool {
        self.compromised
    }

    /// CCSDS 354.0-M-1 - 3.2.7.2 Compromised Key Attribute
    pub fn compromise(&mut self) {
        self.compromised = true;
    }

    /// CCSDS 354.0-M-1 - 3.2.5.2 General
    pub fn key(&self, cryptographic_operation: CryptographicOperation) -> Result<&[u8], KeyError> {
        match (self.state, cryptographic_operation) {
            (KeyState::Active, CryptographicOperation::ProcessingOfAlreadyProtectedInformation) | (KeyState::Deactivated, CryptographicOperation::ProcessingOfAlreadyProtectedInformation) => Ok(self.key),
            (KeyState::Active, CryptographicOperation::ProtectionOfNewInformation) => {
                if self.compromised {
                    return Err(KeyError::CompromisedKey);
                }

                Ok(self.key)
            },
            _ => Err(KeyError::InvalidKeyState),
        }
    }

    /// CCSDS 354.0-M-1 - 3.2.1.3 Key Lifecycle State Model
    pub(crate) fn set_state(&mut self, state: KeyState) {
        if state == KeyState::Destroyed {
            self.key.fill(0);
            self.compromised = false;
        }

        self.state = state;
    }

    /// CCSDS 354.0-M-1 - 4.3 Key Management Service Procedures
    pub(crate) fn material(&self) -> &[u8] {
        self.key
    }

    /// CCSDS 354.0-M-1 - 4.3 Key Management Service Procedures
    pub(crate) fn material_mut(&mut self) -> &mut [u8] {
        self.key
    }
}

impl<Parameters: SymmetricKeyManagementParameters> core::fmt::Debug for Key<'_, Parameters> {
    /// CCSDS 354.0-M-1 - 3.2 Key Lifecycle
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.debug_struct("Key").field("key_identifier", &self.key_identifier).field("key_type", &self.key_type).field("state", &self.state).field("compromised", &self.compromised).finish_non_exhaustive()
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
    use crate::function::test::TestParameters;

    #[test]
    fn creates_keys() {
        let mut key = [1u8, 2, 3, 4];
        let mut empty_key = [1u8, 2, 3, 4];
        let pre_activation_key = Key::<TestParameters>::new(10, KeyType::SessionKey(SessionKeyPurpose::Encryption), &mut key);
        let destroyed_key = Key::<TestParameters>::empty(11, KeyType::SessionKey(SessionKeyPurpose::Encryption), &mut empty_key);

        assert_eq!(pre_activation_key.as_ref().map(Key::state), Ok(KeyState::PreActivation));
        assert_eq!(destroyed_key.as_ref().map(Key::state), Ok(KeyState::Destroyed));
        assert_eq!(destroyed_key.map(|destroyed_key| destroyed_key.material() == [0, 0, 0, 0]), Ok(true));
        assert_eq!(Key::<TestParameters>::new(12, KeyType::SessionKey(SessionKeyPurpose::Encryption), &mut []), Err(KeyError::InvalidKeyLength));
        assert_eq!(Key::<TestParameters>::empty(12, KeyType::SessionKey(SessionKeyPurpose::Encryption), &mut []), Err(KeyError::InvalidKeyLength));
    }

    #[test]
    fn omits_key_material_from_debug_output() {
        let mut buffer = [0xA5u8; 4];
        let key = Key::<TestParameters>::new(10, KeyType::SessionKey(SessionKeyPurpose::Encryption), &mut buffer).unwrap();
        let mut debug_output = [0u8; 256];
        let mut writer = Writer { buffer: &mut debug_output, length: 0 };

        core::fmt::write(&mut writer, format_args!("{key:?}")).unwrap();

        let length = writer.length;

        assert!(debug_output[..length].starts_with(b"Key { key_identifier: 10"));
        assert!(!debug_output[..length].windows(3).any(|window| window == b"165"));
    }

    struct Writer<'a> {
        buffer: &'a mut [u8],
        length: usize,
    }

    impl core::fmt::Write for Writer<'_> {
        fn write_str(&mut self, string: &str) -> core::fmt::Result {
            let string_start = self.length;
            let string_end = string_start + string.len();

            self.buffer[string_start..string_end].copy_from_slice(string.as_bytes());
            self.length = string_end;
            Ok(())
        }
    }

    #[test]
    fn restricts_cryptographic_operations() {
        let mut buffer = [1u8, 2, 3, 4];
        let mut key = Key::<TestParameters>::new(10, KeyType::SessionKey(SessionKeyPurpose::Encryption), &mut buffer).unwrap();

        assert_eq!(key.key(CryptographicOperation::ProtectionOfNewInformation), Err(KeyError::InvalidKeyState));
        assert_eq!(key.key(CryptographicOperation::ProcessingOfAlreadyProtectedInformation), Err(KeyError::InvalidKeyState));

        key.set_state(KeyState::Active);

        assert_eq!(key.key(CryptographicOperation::ProtectionOfNewInformation), Ok(&[1u8, 2, 3, 4][..]));

        key.compromise();

        assert!(key.compromised());
        assert_eq!(key.key(CryptographicOperation::ProtectionOfNewInformation), Err(KeyError::CompromisedKey));
        assert_eq!(key.key(CryptographicOperation::ProcessingOfAlreadyProtectedInformation), Ok(&[1u8, 2, 3, 4][..]));

        key.set_state(KeyState::Suspended);

        assert_eq!(key.key(CryptographicOperation::ProcessingOfAlreadyProtectedInformation), Err(KeyError::InvalidKeyState));

        key.set_state(KeyState::Deactivated);

        assert_eq!(key.key(CryptographicOperation::ProtectionOfNewInformation), Err(KeyError::InvalidKeyState));
        assert_eq!(key.key(CryptographicOperation::ProcessingOfAlreadyProtectedInformation), Ok(&[1u8, 2, 3, 4][..]));

        key.set_state(KeyState::Destroyed);

        assert!(!key.compromised());
        assert_eq!(key.material(), [0, 0, 0, 0]);
        assert_eq!(key.key(CryptographicOperation::ProcessingOfAlreadyProtectedInformation), Err(KeyError::InvalidKeyState));
    }
}
