use crate::service::SymmetricKeyManagementParameters;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyVerificationError {
    MismatchedNumberOfChallenges,
    MismatchedNumberOfChallengeResponses,
}

/// CCSDS 354.0-M-1 - 4.3.4.3.3 Signaling of Challenges and Key IDs to Be Verified
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyVerificationMessage<'a, Parameters: SymmetricKeyManagementParameters> {
    pub key_identifiers: &'a [Parameters::KeyIdentifier],
    pub challenges: &'a [Parameters::Challenge],
}

impl<'a, Parameters: SymmetricKeyManagementParameters> KeyVerificationMessage<'a, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.4.3.3 Signaling of Challenges and Key IDs to Be Verified
    pub fn new(key_identifiers: &'a [Parameters::KeyIdentifier], challenges: &'a [Parameters::Challenge]) -> Result<Self, KeyVerificationError> {
        if key_identifiers.len() != challenges.len() {
            return Err(KeyVerificationError::MismatchedNumberOfChallenges);
        }

        Ok(Self { key_identifiers, challenges })
    }
}

/// CCSDS 354.0-M-1 - 4.3.4.3.5 Signaling of Challenge Responses
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyVerificationResponseMessage<'a, Parameters: SymmetricKeyManagementParameters> {
    pub key_identifiers: &'a [Parameters::KeyIdentifier],
    pub challenge_responses: &'a [Parameters::ChallengeResponse],
}

impl<'a, Parameters: SymmetricKeyManagementParameters> KeyVerificationResponseMessage<'a, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.4.3.5 Signaling of Challenge Responses
    pub fn new(key_identifiers: &'a [Parameters::KeyIdentifier], challenge_responses: &'a [Parameters::ChallengeResponse]) -> Result<Self, KeyVerificationError> {
        if key_identifiers.len() != challenge_responses.len() {
            return Err(KeyVerificationError::MismatchedNumberOfChallengeResponses);
        }

        Ok(Self { key_identifiers, challenge_responses })
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::TestParameters;
    use crate::service::key_verification::KeyVerificationError;
    use crate::service::key_verification::KeyVerificationMessage;
    use crate::service::key_verification::KeyVerificationResponseMessage;

    #[test]
    fn creates_key_verification_message() {
        let key_identifiers = [10u16, 11];
        let challenges = [1u32, 2];

        assert_eq!(KeyVerificationMessage::<TestParameters>::new(&key_identifiers, &challenges).map(|key_verification_message| key_verification_message.challenges), Ok(&challenges[..]));
        assert_eq!(KeyVerificationMessage::<TestParameters>::new(&key_identifiers, &challenges[..1]), Err(KeyVerificationError::MismatchedNumberOfChallenges));
    }

    #[test]
    fn creates_key_verification_response_message() {
        let key_identifiers = [10u16, 11];
        let challenge_responses = [3u32, 4];

        assert_eq!(KeyVerificationResponseMessage::<TestParameters>::new(&key_identifiers, &challenge_responses).map(|key_verification_response_message| key_verification_response_message.challenge_responses), Ok(&challenge_responses[..]));
        assert_eq!(KeyVerificationResponseMessage::<TestParameters>::new(&key_identifiers[..1], &challenge_responses), Err(KeyVerificationError::MismatchedNumberOfChallengeResponses));
    }
}
