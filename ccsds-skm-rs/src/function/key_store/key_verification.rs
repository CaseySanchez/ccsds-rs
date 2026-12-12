use crate::function::Cryptography;
use crate::function::key::KeyState;
use crate::function::key_store::KeyStoreError;
use crate::function::key_store::key_store::KeyRequirement;
use crate::function::key_store::key_store::KeyStore;
use crate::service::SymmetricKeyManagementParameters;
use crate::service::key_verification::KeyVerificationError;
use crate::service::key_verification::KeyVerificationMessage;
use crate::service::key_verification::KeyVerificationResponseMessage;

impl<Parameters: SymmetricKeyManagementParameters> KeyStore<'_, '_, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.4.3.2 Challenge Creation
    pub fn create_challenges<'a, KeyManagementCryptography: Cryptography<Parameters>>(&self, key_identifiers: &'a [Parameters::KeyIdentifier], cryptography: &mut KeyManagementCryptography, challenges: &'a mut [Parameters::Challenge]) -> Result<KeyVerificationMessage<'a, Parameters>, KeyStoreError<KeyManagementCryptography::Error>> {
        if let Err(key_store_error) = self.check(key_identifiers, KeyRequirement::AnyKey, &[KeyState::Active]) {
            return Err(key_store_error);
        }

        let challenges = match challenges.get_mut(..key_identifiers.len()) {
            Some(challenges) => challenges,
            None => return Err(KeyStoreError::InsufficientBufferLength),
        };

        for (key_identifier, challenge) in key_identifiers.iter().zip(challenges.iter_mut()) {
            match cryptography.create_challenge(*key_identifier) {
                Ok(created_challenge) => *challenge = created_challenge,
                Err(cryptography_error) => return Err(KeyStoreError::CryptographyError(cryptography_error)),
            }
        }

        Ok(KeyVerificationMessage { key_identifiers, challenges })
    }

    /// CCSDS 354.0-M-1 - 4.3.4.3.4 Computation of Challenge Responses
    pub fn compute_challenge_responses<'a, KeyManagementCryptography: Cryptography<Parameters>>(&self, key_verification_message: &KeyVerificationMessage<'a, Parameters>, cryptography: &mut KeyManagementCryptography, challenge_responses: &'a mut [Parameters::ChallengeResponse]) -> Result<KeyVerificationResponseMessage<'a, Parameters>, KeyStoreError<KeyManagementCryptography::Error>> {
        let key_identifiers = key_verification_message.key_identifiers;

        if key_identifiers.len() != key_verification_message.challenges.len() {
            return Err(KeyStoreError::KeyVerificationError(KeyVerificationError::MismatchedNumberOfChallenges));
        }

        if let Err(key_store_error) = self.check(key_identifiers, KeyRequirement::AnyKey, &[KeyState::Active]) {
            return Err(key_store_error);
        }

        let challenge_responses = match challenge_responses.get_mut(..key_identifiers.len()) {
            Some(challenge_responses) => challenge_responses,
            None => return Err(KeyStoreError::InsufficientBufferLength),
        };

        for ((key_identifier, challenge), challenge_response) in key_identifiers.iter().zip(key_verification_message.challenges.iter()).zip(challenge_responses.iter_mut()) {
            let key = match self.get(*key_identifier) {
                Some(key) => key,
                None => return Err(KeyStoreError::UnknownKeyIdentifier),
            };

            match cryptography.compute_challenge_response(key.material(), challenge) {
                Ok(computed_challenge_response) => *challenge_response = computed_challenge_response,
                Err(cryptography_error) => return Err(KeyStoreError::CryptographyError(cryptography_error)),
            }
        }

        Ok(KeyVerificationResponseMessage { key_identifiers, challenge_responses })
    }

    /// CCSDS 354.0-M-1 - 4.3.4.3.6 Challenge Response Verification
    pub fn verify_challenge_responses<KeyManagementCryptography: Cryptography<Parameters>>(&self, key_verification_message: &KeyVerificationMessage<'_, Parameters>, key_verification_response_message: &KeyVerificationResponseMessage<'_, Parameters>, cryptography: &mut KeyManagementCryptography, verification_results: &mut [bool]) -> Result<(), KeyStoreError<KeyManagementCryptography::Error>> {
        let key_identifiers = key_verification_message.key_identifiers;

        if key_identifiers.len() != key_verification_message.challenges.len() {
            return Err(KeyStoreError::KeyVerificationError(KeyVerificationError::MismatchedNumberOfChallenges));
        }

        if key_verification_response_message.key_identifiers.len() != key_verification_response_message.challenge_responses.len() {
            return Err(KeyStoreError::KeyVerificationError(KeyVerificationError::MismatchedNumberOfChallengeResponses));
        }

        if key_verification_response_message.key_identifiers != key_identifiers {
            return Err(KeyStoreError::MismatchedKeyIdentifiers);
        }

        if let Err(key_store_error) = self.check(key_identifiers, KeyRequirement::AnyKey, &[KeyState::Active]) {
            return Err(key_store_error);
        }

        let verification_results = match verification_results.get_mut(..key_identifiers.len()) {
            Some(verification_results) => verification_results,
            None => return Err(KeyStoreError::InsufficientBufferLength),
        };

        for (((key_identifier, challenge), challenge_response), verification_result) in key_identifiers.iter().zip(key_verification_message.challenges.iter()).zip(key_verification_response_message.challenge_responses.iter()).zip(verification_results.iter_mut()) {
            let key = match self.get(*key_identifier) {
                Some(key) => key,
                None => return Err(KeyStoreError::UnknownKeyIdentifier),
            };

            match cryptography.verify_challenge_response(key.material(), challenge, challenge_response) {
                Ok(verified) => *verification_result = verified,
                Err(cryptography_error) => return Err(KeyStoreError::CryptographyError(cryptography_error)),
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::key_store::KeyStoreError;
    use crate::function::test::TestCryptography;
    use crate::function::test::TestCryptographyError;
    use crate::function::test::key_store_fixture;
    use crate::service::key_activation::KeyActivationMessage;
    use crate::service::key_verification::KeyVerificationError;
    use crate::service::key_verification::KeyVerificationMessage;
    use crate::service::key_verification::KeyVerificationResponseMessage;

    #[test]
    fn verifies_keys() {
        key_store_fixture!(initiator, false);
        key_store_fixture!(recipient, false);

        let mut cryptography = TestCryptography::new();
        let mut challenges = [0u32; 4];
        let mut challenge_responses = [0u32; 4];
        let mut verification_results = [false; 4];

        assert_eq!(initiator.activate_initiator_session_keys(&[10, 11]).map(|_| ()), Ok(()));
        assert_eq!(recipient.activate_recipient_session_keys(&KeyActivationMessage::new(&[10, 11])), Ok(()));

        let key_verification_message = initiator.create_challenges(&[10, 11], &mut cryptography, &mut challenges).unwrap();
        let key_verification_response_message = recipient.compute_challenge_responses(&key_verification_message, &mut cryptography, &mut challenge_responses).unwrap();

        assert_eq!(key_verification_message.challenges.len(), 2);
        assert_eq!(initiator.verify_challenge_responses(&key_verification_message, &key_verification_response_message, &mut cryptography, &mut verification_results), Ok(()));
        assert_eq!(verification_results, [true, true, false, false]);

        let corrupted_challenge_responses = [key_verification_response_message.challenge_responses[0], key_verification_response_message.challenge_responses[1] ^ 1];
        let corrupted_key_verification_response_message = KeyVerificationResponseMessage::new(&[10, 11], &corrupted_challenge_responses).unwrap();

        assert_eq!(initiator.verify_challenge_responses(&key_verification_message, &corrupted_key_verification_response_message, &mut cryptography, &mut verification_results), Ok(()));
        assert_eq!(verification_results[..2], [true, false]);
    }

    #[test]
    fn rejects_invalid_key_verification() {
        key_store_fixture!(key_store, false);

        let mut cryptography = TestCryptography::new();
        let mut challenges = [0u32; 1];
        let mut challenge_responses = [0u32; 1];
        let mut verification_results = [false; 1];

        assert_eq!(key_store.create_challenges(&[10], &mut cryptography, &mut challenges), Err(KeyStoreError::InvalidKeyState));
        assert_eq!(key_store.activate_initiator_session_keys(&[10, 11]).map(|_| ()), Ok(()));
        assert_eq!(key_store.create_challenges(&[10, 11], &mut cryptography, &mut challenges), Err(KeyStoreError::InsufficientBufferLength));
        assert_eq!(key_store.create_challenges(&[10], &mut TestCryptography::failing_after(0), &mut challenges), Err(KeyStoreError::CryptographyError(TestCryptographyError::Failure)));

        let mismatched_key_verification_message = KeyVerificationMessage { key_identifiers: &[10, 11], challenges: &[1] };

        assert_eq!(key_store.compute_challenge_responses(&mismatched_key_verification_message, &mut cryptography, &mut challenge_responses), Err(KeyStoreError::KeyVerificationError(KeyVerificationError::MismatchedNumberOfChallenges)));

        let key_verification_message = KeyVerificationMessage::new(&[10], &[1]).unwrap();
        let key_verification_response_message = KeyVerificationResponseMessage::new(&[11], &[1]).unwrap();

        assert_eq!(key_store.verify_challenge_responses(&key_verification_message, &key_verification_response_message, &mut cryptography, &mut verification_results), Err(KeyStoreError::MismatchedKeyIdentifiers));
    }
}
