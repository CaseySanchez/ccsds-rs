pub mod process_security_function;

use crate::function::AuthenticationPayloadError;
use crate::protocol_data_unit::security_header::SecurityHeaderError;
use crate::protocol_data_unit::security_trailer::SecurityTrailerError;

/// CCSDS 355.0-B-2 - 3.3.3.2 Verification Status Code
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerificationStatusCode {
    InvalidSecurityParameterIndex,
    MessageAuthenticationCodeVerificationFailure,
    AntiReplaySequenceNumberFailure,
    PaddingError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessSecurityFunctionError<CryptographicFunctionError> {
    VerificationFailure(VerificationStatusCode),
    KeyStoreUnavailable,
    InvalidLength,
    AuthenticationMaskTooShort,
    BufferTooSmall,
    InvalidMessageAuthenticationCodeLength,
    SecurityHeaderError(SecurityHeaderError),
    SecurityTrailerError(SecurityTrailerError),
    CryptographicFunctionError(CryptographicFunctionError),
}

impl<CryptographicFunctionError> From<AuthenticationPayloadError> for ProcessSecurityFunctionError<CryptographicFunctionError> {
    /// CCSDS 355.0-B-2 - 4.2.4.4 Authentication Operations
    fn from(authentication_payload_error: AuthenticationPayloadError) -> Self {
        match authentication_payload_error {
            AuthenticationPayloadError::AuthenticationMaskTooShort => ProcessSecurityFunctionError::AuthenticationMaskTooShort,
            AuthenticationPayloadError::BufferTooSmall => ProcessSecurityFunctionError::BufferTooSmall,
        }
    }
}
