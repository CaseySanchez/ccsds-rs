use core::marker::PhantomData;

use ccsds_skm_rs::function::Cryptography;

pub use crate::function::key_management_cryptography::ExtendedProceduresCryptography;
pub use crate::function::key_management_cryptography::KeyManagementCryptographyError;

use crate::service::decode_key_identifier;
use crate::service::encode_key_identifier;
use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;

/// CCSDS 355.1-B-1 - 5.4.2.1.2 OTAR command PDU
pub struct KeyManagementCryptography<Parameters: SpaceDataLinkSecurityParameters, ProcedureCryptography: ExtendedProceduresCryptography<Parameters>> {
    pub cryptography: ProcedureCryptography,
    pub key_identifier_length: usize,
    pub upload_session_key_length: usize,
    pub initialization_vector_length: usize,
    pub message_authentication_code_length: usize,
    parameters: PhantomData<Parameters>,
}

impl<Parameters: SpaceDataLinkSecurityParameters, ProcedureCryptography: ExtendedProceduresCryptography<Parameters>> KeyManagementCryptography<Parameters, ProcedureCryptography> {
    /// CCSDS 355.1-B-1 - 5.4.2.1.2.2 OTAR command PDU
    pub fn new(cryptography: ProcedureCryptography, key_identifier_length: usize, upload_session_key_length: usize, initialization_vector_length: usize, message_authentication_code_length: usize) -> Self {
        Self {
            cryptography,
            key_identifier_length,
            upload_session_key_length,
            initialization_vector_length,
            message_authentication_code_length,
            parameters: PhantomData,
        }
    }

    /// CCSDS 355.1-B-1 - 5.4.2.1.2.2 OTAR command PDU
    fn pair_length(&self) -> usize {
        self.key_identifier_length + self.upload_session_key_length
    }
}

impl<Parameters: SpaceDataLinkSecurityParameters, ProcedureCryptography: ExtendedProceduresCryptography<Parameters>> Cryptography<Parameters> for KeyManagementCryptography<Parameters, ProcedureCryptography> {
    type Error = KeyManagementCryptographyError<ProcedureCryptography::Error>;

    /// CCSDS 355.1-B-1 - 3.2.3.5.3.2 Challenge Creation
    fn create_challenge(&mut self, key_identifier: Parameters::KeyIdentifier) -> Result<Parameters::Challenge, Self::Error> {
        match self.cryptography.create_challenge(key_identifier) {
            Ok(challenge) => Ok(challenge),
            Err(cryptography_error) => Err(KeyManagementCryptographyError::CryptographyError(cryptography_error)),
        }
    }

    /// CCSDS 355.1-B-1 - 3.2.3.5.3.4 Computation of Challenge Responses
    fn compute_challenge_response(&mut self, key: &[u8], challenge: &Parameters::Challenge) -> Result<Parameters::ChallengeResponse, Self::Error> {
        match self.cryptography.compute_challenge_response(key, challenge) {
            Ok(challenge_response) => Ok(challenge_response),
            Err(cryptography_error) => Err(KeyManagementCryptographyError::CryptographyError(cryptography_error)),
        }
    }

    /// CCSDS 355.1-B-1 - 3.2.3.5.3.6 Challenge Response Verification
    fn verify_challenge_response(&mut self, key: &[u8], challenge: &Parameters::Challenge, challenge_response: &Parameters::ChallengeResponse) -> Result<bool, Self::Error> {
        match self.cryptography.verify_challenge_response(key, challenge, challenge_response) {
            Ok(verified) => Ok(verified),
            Err(cryptography_error) => Err(KeyManagementCryptographyError::CryptographyError(cryptography_error)),
        }
    }

    /// CCSDS 355.1-B-1 - 3.2.3.1.3.2 Protection of Set of Upload Session Keys
    fn protect_set_of_session_keys<'k>(&mut self, master_key: &[u8], set_of_session_keys: impl Iterator<Item = (Parameters::KeyIdentifier, &'k [u8])>, protected_set_of_session_keys: &mut [u8]) -> Result<usize, Self::Error> {
        let (initialization_vector, remainder) = match protected_set_of_session_keys.split_at_mut_checked(self.initialization_vector_length) {
            Some(buffers) => buffers,
            None => return Err(KeyManagementCryptographyError::InsufficientBufferLength),
        };

        let mut upload_key_block_end = 0usize;

        for (session_key_identifier, session_key) in set_of_session_keys {
            if session_key.len() != self.upload_session_key_length {
                return Err(KeyManagementCryptographyError::InvalidUploadSessionKeyLength);
            }

            let key_identifier_start = upload_key_block_end;
            let key_identifier_end = key_identifier_start + self.key_identifier_length;
            let session_key_start = key_identifier_end;
            let session_key_end = session_key_start + self.upload_session_key_length;

            let key_identifier = match remainder.get_mut(key_identifier_start..key_identifier_end) {
                Some(key_identifier) => key_identifier,
                None => return Err(KeyManagementCryptographyError::InsufficientBufferLength),
            };

            if encode_key_identifier::<Parameters>(session_key_identifier, key_identifier).is_err() {
                return Err(KeyManagementCryptographyError::InvalidKeyIdentifier);
            }

            match remainder.get_mut(session_key_start..session_key_end) {
                Some(upload_session_key) => upload_session_key.copy_from_slice(session_key),
                None => return Err(KeyManagementCryptographyError::InsufficientBufferLength),
            }

            upload_key_block_end = session_key_end;
        }

        let (upload_key_block, remainder) = remainder.split_at_mut(upload_key_block_end);

        let message_authentication_code = match remainder.get_mut(..self.message_authentication_code_length) {
            Some(message_authentication_code) => message_authentication_code,
            None => return Err(KeyManagementCryptographyError::InsufficientBufferLength),
        };

        if let Err(cryptography_error) = self.cryptography.encrypt_upload_key_block(master_key, initialization_vector, upload_key_block, message_authentication_code) {
            return Err(KeyManagementCryptographyError::CryptographyError(cryptography_error));
        }

        Ok(self.initialization_vector_length + upload_key_block_end + self.message_authentication_code_length)
    }

    /// CCSDS 355.1-B-1 - 3.2.3.1.3.4 Processing of Protected Set of Upload Session Keys
    fn process_protected_set_of_session_keys(&mut self, master_key: &[u8], protected_set_of_session_keys: &[u8], set_of_session_keys: &mut [u8]) -> Result<usize, Self::Error> {
        let overhead_length = self.initialization_vector_length + self.message_authentication_code_length;

        let upload_key_block_length = match protected_set_of_session_keys.len().checked_sub(overhead_length) {
            Some(upload_key_block_length) if upload_key_block_length != 0 && upload_key_block_length.is_multiple_of(self.pair_length()) => upload_key_block_length,
            Some(_) => return Err(KeyManagementCryptographyError::InvalidProtectedSetOfUploadSessionKeysLength),
            None => return Err(KeyManagementCryptographyError::InvalidProtectedSetOfUploadSessionKeysLength),
        };

        let initialization_vector_start = 0usize;
        let initialization_vector_end = initialization_vector_start + self.initialization_vector_length;
        let upload_key_block_start = initialization_vector_end;
        let upload_key_block_end = upload_key_block_start + upload_key_block_length;
        let message_authentication_code_start = upload_key_block_end;
        let message_authentication_code_end = message_authentication_code_start + self.message_authentication_code_length;

        let upload_key_block = match set_of_session_keys.get_mut(..upload_key_block_length) {
            Some(upload_key_block) => upload_key_block,
            None => return Err(KeyManagementCryptographyError::InsufficientBufferLength),
        };

        upload_key_block.copy_from_slice(&protected_set_of_session_keys[upload_key_block_start..upload_key_block_end]);

        match self.cryptography.decrypt_upload_key_block(master_key, &protected_set_of_session_keys[initialization_vector_start..initialization_vector_end], upload_key_block, &protected_set_of_session_keys[message_authentication_code_start..message_authentication_code_end]) {
            Ok(true) => Ok(upload_key_block_length),
            Ok(false) => {
                upload_key_block.fill(0);

                Err(KeyManagementCryptographyError::AuthenticationFailure)
            },
            Err(cryptography_error) => {
                upload_key_block.fill(0);

                Err(KeyManagementCryptographyError::CryptographyError(cryptography_error))
            },
        }
    }

    /// CCSDS 355.1-B-1 - 5.4.2.1.2.2 OTAR command PDU
    fn session_key<'s>(&self, set_of_session_keys: &'s [u8], index: usize) -> Option<(Parameters::KeyIdentifier, &'s [u8])> {
        let key_identifier_start = index * self.pair_length();
        let key_identifier_end = key_identifier_start + self.key_identifier_length;
        let session_key_start = key_identifier_end;
        let session_key_end = session_key_start + self.upload_session_key_length;

        match (set_of_session_keys.get(key_identifier_start..key_identifier_end), set_of_session_keys.get(session_key_start..session_key_end)) {
            (Some(key_identifier), Some(session_key)) => match decode_key_identifier::<Parameters>(key_identifier) {
                Ok(key_identifier) => Some((key_identifier, session_key)),
                Err(_) => None,
            },
            _ => None,
        }
    }

    /// CCSDS 354.0-M-1 - 4.3.7.3.2 Generation of Session Keys
    fn generate_session_key(&mut self, _master_key: &[u8], _session_key_identifier: Parameters::KeyIdentifier, _session_key: &mut [u8]) -> Result<(), Self::Error> {
        Err(KeyManagementCryptographyError::UnsupportedProcedure)
    }
}

#[cfg(test)]
pub(crate) mod test {
    use core::convert::Infallible;

    use ccsds_skm_rs::function::Cryptography;

    use crate::function::key_management_cryptography::ExtendedProceduresCryptography;
    use crate::function::key_management_cryptography::KeyManagementCryptographyError;
    use crate::function::key_management_cryptography::key_management_cryptography::KeyManagementCryptography;
    use crate::service::security_association_management_service::test::TestParameters;

    pub(crate) struct ToyProcedureCryptography;

    impl ToyProcedureCryptography {
        fn digest(key: &[u8], data: &[u8]) -> u8 {
            key.iter().chain(data).fold(0x5Au8, |digest, octet| digest.wrapping_mul(31).wrapping_add(*octet))
        }

        fn apply_keystream(key: &[u8], initialization_vector: &[u8], data: &mut [u8]) {
            let keystream = key.iter().chain(initialization_vector).fold(0u8, |keystream, octet| keystream.wrapping_add(*octet));

            for octet in data.iter_mut() {
                *octet ^= keystream;
            }
        }
    }

    impl ExtendedProceduresCryptography<TestParameters> for ToyProcedureCryptography {
        type Error = Infallible;

        fn create_challenge(&mut self, key_identifier: u16) -> Result<[u8; 4], Self::Error> {
            let [high, low] = key_identifier.to_be_bytes();

            Ok([high, low, 0xC0, 0xDE])
        }

        fn compute_challenge_response(&mut self, key: &[u8], challenge: &[u8; 4]) -> Result<[u8; 12], Self::Error> {
            let mut challenge_response = [0u8; 12];

            challenge_response[4..8].copy_from_slice(challenge);
            ToyProcedureCryptography::apply_keystream(key, &[], &mut challenge_response[4..8]);
            challenge_response[8] = ToyProcedureCryptography::digest(key, challenge);

            Ok(challenge_response)
        }

        fn verify_challenge_response(&mut self, key: &[u8], challenge: &[u8; 4], challenge_response: &[u8; 12]) -> Result<bool, Self::Error> {
            match self.compute_challenge_response(key, challenge) {
                Ok(expected_challenge_response) => Ok(expected_challenge_response == *challenge_response),
                Err(cryptography_error) => Err(cryptography_error),
            }
        }

        fn encrypt_upload_key_block(&mut self, master_key: &[u8], initialization_vector: &mut [u8], upload_key_block: &mut [u8], message_authentication_code: &mut [u8]) -> Result<(), Self::Error> {
            initialization_vector.fill(0x01);
            ToyProcedureCryptography::apply_keystream(master_key, initialization_vector, upload_key_block);
            message_authentication_code.fill(ToyProcedureCryptography::digest(master_key, upload_key_block));

            Ok(())
        }

        fn decrypt_upload_key_block(&mut self, master_key: &[u8], initialization_vector: &[u8], upload_key_block: &mut [u8], message_authentication_code: &[u8]) -> Result<bool, Self::Error> {
            let digest = ToyProcedureCryptography::digest(master_key, upload_key_block);

            if message_authentication_code.iter().any(|octet| *octet != digest) {
                return Ok(false);
            }

            ToyProcedureCryptography::apply_keystream(master_key, initialization_vector, upload_key_block);

            Ok(true)
        }
    }

    pub(crate) fn key_management_cryptography() -> KeyManagementCryptography<TestParameters, ToyProcedureCryptography> {
        KeyManagementCryptography::new(ToyProcedureCryptography, 2, 4, 2, 2)
    }

    #[test]
    fn protects_and_processes_upload_key_block() {
        let mut key_management_cryptography = key_management_cryptography();
        let mut protected_set_of_session_keys = [0u8; 16];
        let mut set_of_session_keys = [0u8; 16];
        let session_key = [9u8, 8, 7, 6];

        assert_eq!(key_management_cryptography.protect_set_of_session_keys(&[0x11; 4], [(0x0102u16, &session_key[..])].into_iter(), &mut protected_set_of_session_keys), Ok(10));
        assert_ne!(protected_set_of_session_keys[2..8], [0x01, 0x02, 9, 8, 7, 6]);
        assert_eq!(key_management_cryptography.process_protected_set_of_session_keys(&[0x11; 4], &protected_set_of_session_keys[..10], &mut set_of_session_keys), Ok(6));
        assert_eq!(key_management_cryptography.session_key(&set_of_session_keys[..6], 0), Some((0x0102, &session_key[..])));
        assert_eq!(key_management_cryptography.session_key(&set_of_session_keys[..6], 1), None);
    }

    #[test]
    fn rejects_invalid_upload_key_blocks() {
        let mut key_management_cryptography = key_management_cryptography();
        let mut protected_set_of_session_keys = [0u8; 16];
        let mut set_of_session_keys = [0u8; 16];

        assert_eq!(key_management_cryptography.protect_set_of_session_keys(&[0x11; 4], [(1u16, &[1u8, 2][..])].into_iter(), &mut protected_set_of_session_keys), Err(KeyManagementCryptographyError::InvalidUploadSessionKeyLength));
        assert_eq!(key_management_cryptography.protect_set_of_session_keys(&[0x11; 4], [(1u16, &[1u8, 2, 3, 4][..])].into_iter(), &mut protected_set_of_session_keys[..9]), Err(KeyManagementCryptographyError::InsufficientBufferLength));
        assert_eq!(key_management_cryptography.protect_set_of_session_keys(&[0x11; 4], [(1u16, &[1u8, 2, 3, 4][..])].into_iter(), &mut protected_set_of_session_keys), Ok(10));
        assert_eq!(key_management_cryptography.process_protected_set_of_session_keys(&[0x11; 4], &protected_set_of_session_keys[..9], &mut set_of_session_keys), Err(KeyManagementCryptographyError::InvalidProtectedSetOfUploadSessionKeysLength));
        assert_eq!(key_management_cryptography.process_protected_set_of_session_keys(&[0x22; 4], &protected_set_of_session_keys[..10], &mut set_of_session_keys), Err(KeyManagementCryptographyError::AuthenticationFailure));
        assert_eq!(set_of_session_keys, [0u8; 16]);
        assert_eq!(key_management_cryptography.generate_session_key(&[0x11; 4], 1, &mut [0u8; 4]), Err(KeyManagementCryptographyError::UnsupportedProcedure));
    }
}
