pub mod key_store;
pub mod key_activation;
pub mod key_deactivation;
pub mod key_destruction;
pub mod key_verification;
pub mod over_the_air_rekeying;
pub mod zeroize;
pub mod key_generation;
pub mod key_suspension;
pub mod key_un_suspension;

use core::convert::Infallible;

use crate::function::key::KeyError;
use crate::service::key_verification::KeyVerificationError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyStoreError<CryptographyError = Infallible> {
    DuplicateKeyIdentifier,
    UnknownKeyIdentifier,
    TooManyKeyIdentifiers,
    InvalidKeyType,
    InvalidKeyState,
    InvalidKeyLength,
    SuspendedStateNotUsed,
    InsufficientBufferLength,
    MismatchedKeyIdentifiers,
    KeyError(KeyError),
    KeyVerificationError(KeyVerificationError),
    CryptographyError(CryptographyError),
}

#[cfg(test)]
mod test {
    use crate::function::key::KeyError;
    use crate::function::key_store::KeyStoreError;

    #[test]
    fn compares_key_store_errors() {
        assert_eq!(KeyStoreError::<u8>::CryptographyError(1), KeyStoreError::CryptographyError(1));
        assert_ne!(KeyStoreError::<u8>::KeyError(KeyError::InvalidKeyState), KeyStoreError::InvalidKeyState);
    }
}
