pub mod key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyError {
    InvalidKeyLength,
    InvalidKeyState,
    CompromisedKey,
}

/// CCSDS 354.0-M-1 - 3.1.2 Master Keys
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterKeyPurpose {
    SessionKeyProtection,
    CryptoUnitCommandProtection,
}

/// CCSDS 354.0-M-1 - 3.1.3 Session Keys
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionKeyPurpose {
    Authentication,
    Encryption,
    AuthenticatedEncryption,
    LowerTierSessionKeyProtection,
}

/// CCSDS 354.0-M-1 - 3.1.1 General
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyType {
    MasterKey(MasterKeyPurpose),
    SessionKey(SessionKeyPurpose),
}

/// CCSDS 354.0-M-1 - 3.2.1 Key Lifecycle State Model
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyState {
    PreActivation,
    Active,
    Suspended,
    Deactivated,
    Destroyed,
}

/// CCSDS 354.0-M-1 - 3.2.5.2 General
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CryptographicOperation {
    ProtectionOfNewInformation,
    ProcessingOfAlreadyProtectedInformation,
}

#[cfg(test)]
mod test {
    use crate::function::key::KeyType;
    use crate::function::key::MasterKeyPurpose;
    use crate::function::key::SessionKeyPurpose;

    #[test]
    fn compares_key_types() {
        assert_eq!(KeyType::MasterKey(MasterKeyPurpose::SessionKeyProtection), KeyType::MasterKey(MasterKeyPurpose::SessionKeyProtection));
        assert_ne!(KeyType::MasterKey(MasterKeyPurpose::SessionKeyProtection), KeyType::MasterKey(MasterKeyPurpose::CryptoUnitCommandProtection));
        assert_ne!(KeyType::SessionKey(SessionKeyPurpose::Encryption), KeyType::SessionKey(SessionKeyPurpose::Authentication));
    }
}
