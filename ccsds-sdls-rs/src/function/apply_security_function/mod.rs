pub mod apply_security_function;

use ccsds_skm_rs::function::key_store::KeyStoreError;

use crate::function::AuthenticationPayloadError;
use crate::protocol_data_unit::security_header::SecurityHeaderError;
use crate::protocol_data_unit::security_trailer::SecurityTrailerError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplySecurityFunctionError<CryptographicFunctionError> {
    NoActiveSecurityAssociation,
    KeyStoreUnavailable,
    KeyStoreError(KeyStoreError),
    InvalidLength,
    AuthenticationMaskTooShort,
    BufferTooSmall,
    InvalidMessageAuthenticationCodeLength,
    SecurityHeaderError(SecurityHeaderError),
    SecurityTrailerError(SecurityTrailerError),
    CryptographicFunctionError(CryptographicFunctionError),
}

impl<CryptographicFunctionError> From<AuthenticationPayloadError> for ApplySecurityFunctionError<CryptographicFunctionError> {
    /// CCSDS 355.0-B-2 - 4.2.3.4 Authentication Operations
    fn from(authentication_payload_error: AuthenticationPayloadError) -> Self {
        match authentication_payload_error {
            AuthenticationPayloadError::AuthenticationMaskTooShort => ApplySecurityFunctionError::AuthenticationMaskTooShort,
            AuthenticationPayloadError::BufferTooSmall => ApplySecurityFunctionError::BufferTooSmall,
        }
    }
}
