pub mod managed_parameters;
pub mod key;
pub mod key_store;

use crate::service::SymmetricKeyManagementParameters;

/// CCSDS 354.0-M-1 - 4.3 Key Management Service Procedures
pub trait Cryptography<Parameters: SymmetricKeyManagementParameters> {
    type Error: Copy + core::fmt::Debug + PartialEq + Eq;

    /// CCSDS 354.0-M-1 - 4.3.4.3.2 Challenge Creation
    fn create_challenge(&mut self, key_identifier: Parameters::KeyIdentifier) -> Result<Parameters::Challenge, Self::Error>;

    /// CCSDS 354.0-M-1 - 4.3.4.3.4 Computation of Challenge Responses
    fn compute_challenge_response(&mut self, key: &[u8], challenge: &Parameters::Challenge) -> Result<Parameters::ChallengeResponse, Self::Error>;

    /// CCSDS 354.0-M-1 - 4.3.4.3.6 Challenge Response Verification
    fn verify_challenge_response(&mut self, key: &[u8], challenge: &Parameters::Challenge, challenge_response: &Parameters::ChallengeResponse) -> Result<bool, Self::Error>;

    /// CCSDS 354.0-M-1 - 4.3.5.3.2 Protection of Set of Session Keys
    fn protect_set_of_session_keys<'k>(&mut self, master_key: &[u8], set_of_session_keys: impl Iterator<Item = (Parameters::KeyIdentifier, &'k [u8])>, protected_set_of_session_keys: &mut [u8]) -> Result<usize, Self::Error>;

    /// CCSDS 354.0-M-1 - 4.3.5.3.4 Processing of Set of Protected Session Keys
    fn process_protected_set_of_session_keys(&mut self, master_key: &[u8], protected_set_of_session_keys: &[u8], set_of_session_keys: &mut [u8]) -> Result<usize, Self::Error>;

    /// CCSDS 354.0-M-1 - 4.3.5.3.4 Processing of Set of Protected Session Keys
    fn session_key<'s>(&self, set_of_session_keys: &'s [u8], index: usize) -> Option<(Parameters::KeyIdentifier, &'s [u8])>;

    /// CCSDS 354.0-M-1 - 4.3.7.3.2 Generation of Session Keys
    fn generate_session_key(&mut self, master_key: &[u8], session_key_identifier: Parameters::KeyIdentifier, session_key: &mut [u8]) -> Result<(), Self::Error>;
}

#[cfg(test)]
pub(crate) mod test {
    use crate::function::Cryptography;
    use crate::service::SymmetricKeyManagementParameters;

    pub(crate) const KEY_LENGTH: usize = 4;
    pub(crate) const MASTER_KEY_IDENTIFIER: u16 = 1;
    pub(crate) const COMMAND_MASTER_KEY_IDENTIFIER: u16 = 2;
    const PAIR_HEADER_LENGTH: usize = 3;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) struct TestParameters;

    impl SymmetricKeyManagementParameters for TestParameters {
        type KeyIdentifier = u16;
        type Challenge = u32;
        type ChallengeResponse = u32;
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum TestCryptographyError {
        Failure,
        AuthenticationFailure,
    }

    pub(crate) struct TestCryptography {
        pub(crate) next_challenge: u32,
        pub(crate) failing_after: Option<usize>,
        pub(crate) operations: usize,
    }

    impl TestCryptography {
        pub(crate) fn new() -> Self {
            Self { next_challenge: 0x0100, failing_after: None, operations: 0 }
        }

        pub(crate) fn failing_after(operations: usize) -> Self {
            Self { next_challenge: 0x0100, failing_after: Some(operations), operations: 0 }
        }

        fn operate(&mut self) -> Result<(), TestCryptographyError> {
            if self.failing_after == Some(self.operations) {
                return Err(TestCryptographyError::Failure);
            }

            self.operations += 1;
            Ok(())
        }
    }

    fn checksum(key: &[u8]) -> u32 {
        key.iter().fold(0u32, |checksum, octet| checksum.wrapping_add(u32::from(*octet)))
    }

    fn mask(master_key: &[u8], index: usize) -> u8 {
        master_key.get(index % master_key.len()).copied().unwrap_or(0)
    }

    impl Cryptography<TestParameters> for TestCryptography {
        type Error = TestCryptographyError;

        fn create_challenge(&mut self, key_identifier: u16) -> Result<u32, Self::Error> {
            if let Err(error) = self.operate() {
                return Err(error);
            }

            self.next_challenge += 1;
            Ok(self.next_challenge ^ u32::from(key_identifier))
        }

        fn compute_challenge_response(&mut self, key: &[u8], challenge: &u32) -> Result<u32, Self::Error> {
            if let Err(error) = self.operate() {
                return Err(error);
            }

            Ok(challenge ^ checksum(key))
        }

        fn verify_challenge_response(&mut self, key: &[u8], challenge: &u32, challenge_response: &u32) -> Result<bool, Self::Error> {
            if let Err(error) = self.operate() {
                return Err(error);
            }

            Ok(*challenge_response == challenge ^ checksum(key))
        }

        fn protect_set_of_session_keys<'k>(&mut self, master_key: &[u8], set_of_session_keys: impl Iterator<Item = (u16, &'k [u8])>, protected_set_of_session_keys: &mut [u8]) -> Result<usize, Self::Error> {
            if let Err(error) = self.operate() {
                return Err(error);
            }

            let mut length = 0usize;

            for (key_identifier, key) in set_of_session_keys {
                let pair_start = length;
                let pair_end = pair_start + PAIR_HEADER_LENGTH + key.len();

                let pair = match protected_set_of_session_keys.get_mut(pair_start..pair_end) {
                    Some(pair) => pair,
                    None => return Err(TestCryptographyError::Failure),
                };

                pair[..2].copy_from_slice(&key_identifier.to_be_bytes());
                pair[2] = key.len() as u8;
                pair[PAIR_HEADER_LENGTH..].copy_from_slice(key);
                length = pair_end;
            }

            let message_authentication_code = checksum(&protected_set_of_session_keys[..length]) as u8 ^ mask(master_key, 0);

            for (index, octet) in protected_set_of_session_keys[..length].iter_mut().enumerate() {
                *octet ^= mask(master_key, index);
            }

            match protected_set_of_session_keys.get_mut(length) {
                Some(octet) => *octet = message_authentication_code,
                None => return Err(TestCryptographyError::Failure),
            }

            Ok(length + 1)
        }

        fn process_protected_set_of_session_keys(&mut self, master_key: &[u8], protected_set_of_session_keys: &[u8], set_of_session_keys: &mut [u8]) -> Result<usize, Self::Error> {
            if let Err(error) = self.operate() {
                return Err(error);
            }

            let length = match protected_set_of_session_keys.len().checked_sub(1) {
                Some(length) => length,
                None => return Err(TestCryptographyError::AuthenticationFailure),
            };

            if set_of_session_keys.len() < length {
                return Err(TestCryptographyError::Failure);
            }

            for (index, octet) in protected_set_of_session_keys[..length].iter().enumerate() {
                set_of_session_keys[index] = octet ^ mask(master_key, index);
            }

            if checksum(&set_of_session_keys[..length]) as u8 ^ mask(master_key, 0) != protected_set_of_session_keys[length] {
                set_of_session_keys[..length].fill(0);
                return Err(TestCryptographyError::AuthenticationFailure);
            }

            Ok(length)
        }

        fn session_key<'s>(&self, set_of_session_keys: &'s [u8], index: usize) -> Option<(u16, &'s [u8])> {
            let mut pair_start = 0usize;

            for pair_index in 0..=index {
                let key_start = pair_start + PAIR_HEADER_LENGTH;

                let key_length = match set_of_session_keys.get(pair_start + 2) {
                    Some(key_length) => usize::from(*key_length),
                    None => return None,
                };

                let key_end = key_start + key_length;

                if pair_index == index {
                    let key_identifier = u16::from_be_bytes([set_of_session_keys[pair_start], set_of_session_keys[pair_start + 1]]);

                    return set_of_session_keys.get(key_start..key_end).map(|key| (key_identifier, key));
                }

                pair_start = key_end;
            }

            None
        }

        fn generate_session_key(&mut self, master_key: &[u8], session_key_identifier: u16, session_key: &mut [u8]) -> Result<(), Self::Error> {
            if let Err(error) = self.operate() {
                return Err(error);
            }

            for (index, octet) in session_key.iter_mut().enumerate() {
                *octet = mask(master_key, index) ^ (session_key_identifier as u8) ^ (index as u8);
            }

            Ok(())
        }
    }

    macro_rules! key_store_fixture {
        ($key_store:ident, $suspended_state_used:expr) => {
            let mut key_buffers = [[0u8; crate::function::test::KEY_LENGTH]; 6];

            key_buffers[0] = [0x11; crate::function::test::KEY_LENGTH];
            key_buffers[1] = [0x22; crate::function::test::KEY_LENGTH];
            key_buffers[2] = [0x33; crate::function::test::KEY_LENGTH];
            key_buffers[3] = [0x44; crate::function::test::KEY_LENGTH];

            let [master_key_buffer, command_master_key_buffer, session_key_buffer_1, session_key_buffer_2, session_key_buffer_3, session_key_buffer_4] = key_buffers.each_mut();

            let mut keys = [
                crate::function::key::key::Key::<crate::function::test::TestParameters>::new(crate::function::test::MASTER_KEY_IDENTIFIER, crate::function::key::KeyType::MasterKey(crate::function::key::MasterKeyPurpose::SessionKeyProtection), master_key_buffer).unwrap(),
                crate::function::key::key::Key::new(crate::function::test::COMMAND_MASTER_KEY_IDENTIFIER, crate::function::key::KeyType::MasterKey(crate::function::key::MasterKeyPurpose::CryptoUnitCommandProtection), command_master_key_buffer).unwrap(),
                crate::function::key::key::Key::new(10, crate::function::key::KeyType::SessionKey(crate::function::key::SessionKeyPurpose::Encryption), session_key_buffer_1).unwrap(),
                crate::function::key::key::Key::new(11, crate::function::key::KeyType::SessionKey(crate::function::key::SessionKeyPurpose::Authentication), session_key_buffer_2).unwrap(),
                crate::function::key::key::Key::empty(12, crate::function::key::KeyType::SessionKey(crate::function::key::SessionKeyPurpose::Encryption), session_key_buffer_3).unwrap(),
                crate::function::key::key::Key::empty(13, crate::function::key::KeyType::SessionKey(crate::function::key::SessionKeyPurpose::Encryption), session_key_buffer_4).unwrap(),
            ];

            #[allow(unused_mut)]
            let mut $key_store = crate::function::key_store::key_store::KeyStore::new(crate::function::managed_parameters::ManagedParameters { maximum_number_of_key_identifiers: 4, suspended_state_used: $suspended_state_used }, &mut keys).unwrap();
        };
    }

    pub(crate) use key_store_fixture;

    #[test]
    fn protects_and_processes_set_of_session_keys() {
        let mut cryptography = TestCryptography::new();
        let session_keys = [(10u16, &[1u8, 2, 3, 4][..]), (11, &[5, 6, 7, 8][..])];
        let mut protected_set_of_session_keys = [0u8; 32];
        let mut set_of_session_keys = [0u8; 32];
        let length = cryptography.protect_set_of_session_keys(&[0x11; 4], session_keys.into_iter(), &mut protected_set_of_session_keys).unwrap();
        let set_of_session_keys_length = cryptography.process_protected_set_of_session_keys(&[0x11; 4], &protected_set_of_session_keys[..length], &mut set_of_session_keys).unwrap();

        assert_eq!(cryptography.session_key(&set_of_session_keys[..set_of_session_keys_length], 1), Some((11, &[5u8, 6, 7, 8][..])));
        assert_eq!(cryptography.session_key(&set_of_session_keys[..set_of_session_keys_length], 2), None);
        assert_eq!(cryptography.process_protected_set_of_session_keys(&[0x22; 4], &protected_set_of_session_keys[..length], &mut set_of_session_keys), Err(TestCryptographyError::AuthenticationFailure));
    }
}
