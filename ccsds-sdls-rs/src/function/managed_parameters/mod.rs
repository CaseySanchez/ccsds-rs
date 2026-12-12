/// CCSDS 355.1-B-1 - 5.4.2.1.2.2 OTAR command PDU
pub const FIELD_LENGTH_MINIMUM: usize = 1;

/// CCSDS 355.1-B-1 - 5.4.2.1.2.2 OTAR command PDU
pub const FIELD_LENGTH_MAXIMUM: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagedParametersError {
    InvalidKeyIdentifierLength,
    InvalidKeyStateLength,
    InvalidChallengeLength,
    InvalidChallengeResponseLength,
    InvalidNumberOfEventsLength,
    InvalidRemainingSpaceLength,
}

/// CCSDS 355.1-B-1 - 5.3.2.1.2 General
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManagedParameters {
    pub key_identifier_length: usize,
    pub key_state_length: usize,
    pub challenge_length: usize,
    pub challenge_response_length: usize,
    pub anti_replay_sequence_number_length: usize,
    pub initialization_vector_length: usize,
    pub number_of_events_length: usize,
    pub remaining_space_length: usize,
    pub remove_fill_bytes: bool,
}

impl ManagedParameters {
    /// CCSDS 355.1-B-1 - 5.3.2.1.2 General
    #[allow(clippy::too_many_arguments)]
    pub fn new(key_identifier_length: usize, key_state_length: usize, challenge_length: usize, challenge_response_length: usize, anti_replay_sequence_number_length: usize, initialization_vector_length: usize, number_of_events_length: usize, remaining_space_length: usize, remove_fill_bytes: bool) -> Result<Self, ManagedParametersError> {
        if !(FIELD_LENGTH_MINIMUM..=FIELD_LENGTH_MAXIMUM).contains(&key_identifier_length) {
            return Err(ManagedParametersError::InvalidKeyIdentifierLength);
        }

        if !(FIELD_LENGTH_MINIMUM..=FIELD_LENGTH_MAXIMUM).contains(&key_state_length) {
            return Err(ManagedParametersError::InvalidKeyStateLength);
        }

        if challenge_length == 0 {
            return Err(ManagedParametersError::InvalidChallengeLength);
        }

        if challenge_response_length == 0 {
            return Err(ManagedParametersError::InvalidChallengeResponseLength);
        }

        if !(FIELD_LENGTH_MINIMUM..=FIELD_LENGTH_MAXIMUM).contains(&number_of_events_length) {
            return Err(ManagedParametersError::InvalidNumberOfEventsLength);
        }

        if !(FIELD_LENGTH_MINIMUM..=FIELD_LENGTH_MAXIMUM).contains(&remaining_space_length) {
            return Err(ManagedParametersError::InvalidRemainingSpaceLength);
        }

        Ok(Self {
            key_identifier_length,
            key_state_length,
            challenge_length,
            challenge_response_length,
            anti_replay_sequence_number_length,
            initialization_vector_length,
            number_of_events_length,
            remaining_space_length,
            remove_fill_bytes,
        })
    }
}

#[cfg(test)]
pub(crate) mod test {
    use crate::function::managed_parameters::ManagedParameters;
    use crate::function::managed_parameters::ManagedParametersError;

    pub(crate) fn managed_parameters() -> ManagedParameters {
        ManagedParameters::new(2, 1, 4, 12, 4, 2, 2, 4, true).unwrap()
    }

    #[test]
    fn accepts_valid_lengths() {
        assert_eq!(managed_parameters().key_identifier_length, 2);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(ManagedParameters::new(0, 1, 4, 12, 4, 2, 2, 4, true), Err(ManagedParametersError::InvalidKeyIdentifierLength));
        assert_eq!(ManagedParameters::new(9, 1, 4, 12, 4, 2, 2, 4, true), Err(ManagedParametersError::InvalidKeyIdentifierLength));
        assert_eq!(ManagedParameters::new(2, 0, 4, 12, 4, 2, 2, 4, true), Err(ManagedParametersError::InvalidKeyStateLength));
        assert_eq!(ManagedParameters::new(2, 1, 0, 12, 4, 2, 2, 4, true), Err(ManagedParametersError::InvalidChallengeLength));
        assert_eq!(ManagedParameters::new(2, 1, 4, 0, 4, 2, 2, 4, true), Err(ManagedParametersError::InvalidChallengeResponseLength));
        assert_eq!(ManagedParameters::new(2, 1, 4, 12, 4, 2, 0, 4, true), Err(ManagedParametersError::InvalidNumberOfEventsLength));
        assert_eq!(ManagedParameters::new(2, 1, 4, 12, 4, 2, 2, 9, true), Err(ManagedParametersError::InvalidRemainingSpaceLength));
    }
}
