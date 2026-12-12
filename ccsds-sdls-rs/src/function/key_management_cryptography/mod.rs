pub mod key_management_cryptography;

use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyManagementCryptographyError<CryptographyError> {
    InsufficientBufferLength,
    InvalidKeyIdentifier,
    InvalidUploadSessionKeyLength,
    InvalidProtectedSetOfUploadSessionKeysLength,
    AuthenticationFailure,
    UnsupportedProcedure,
    CryptographyError(CryptographyError),
}

/// CCSDS 355.1-B-1 - 3.2.3 Service Procedures
pub trait ExtendedProceduresCryptography<Parameters: SpaceDataLinkSecurityParameters> {
    type Error: Copy + core::fmt::Debug + PartialEq + Eq;

    /// CCSDS 355.1-B-1 - 3.2.3.5.3.2 Challenge Creation
    fn create_challenge(&mut self, key_identifier: Parameters::KeyIdentifier) -> Result<Parameters::Challenge, Self::Error>;

    /// CCSDS 355.1-B-1 - 5.4.2.5.3.2 Key Verification Reply PDU
    fn compute_challenge_response(&mut self, key: &[u8], challenge: &Parameters::Challenge) -> Result<Parameters::ChallengeResponse, Self::Error>;

    /// CCSDS 355.1-B-1 - 3.2.3.5.3.6 Challenge Response Verification
    fn verify_challenge_response(&mut self, key: &[u8], challenge: &Parameters::Challenge, challenge_response: &Parameters::ChallengeResponse) -> Result<bool, Self::Error>;

    /// CCSDS 355.1-B-1 - 3.2.3.1.3.2 Protection of Set of Upload Session Keys
    fn encrypt_upload_key_block(&mut self, master_key: &[u8], initialization_vector: &mut [u8], upload_key_block: &mut [u8], message_authentication_code: &mut [u8]) -> Result<(), Self::Error>;

    /// CCSDS 355.1-B-1 - 3.2.3.1.3.4 Processing of Protected Set of Upload Session Keys
    fn decrypt_upload_key_block(&mut self, master_key: &[u8], initialization_vector: &[u8], upload_key_block: &mut [u8], message_authentication_code: &[u8]) -> Result<bool, Self::Error>;
}
