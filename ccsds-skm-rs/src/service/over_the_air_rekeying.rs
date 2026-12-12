use crate::service::SymmetricKeyManagementParameters;

/// CCSDS 354.0-M-1 - 4.3.5.3.3 Signaling of Set of Protected Session Keys
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverTheAirRekeyingMessage<'a, Parameters: SymmetricKeyManagementParameters> {
    pub master_key_identifier: Parameters::KeyIdentifier,
    pub protected_set_of_session_keys: &'a [u8],
}

impl<'a, Parameters: SymmetricKeyManagementParameters> OverTheAirRekeyingMessage<'a, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.5.3.3 Signaling of Set of Protected Session Keys
    pub fn new(master_key_identifier: Parameters::KeyIdentifier, protected_set_of_session_keys: &'a [u8]) -> Self {
        Self { master_key_identifier, protected_set_of_session_keys }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::TestParameters;
    use crate::service::over_the_air_rekeying::OverTheAirRekeyingMessage;

    #[test]
    fn creates_over_the_air_rekeying_message() {
        let protected_set_of_session_keys = [1u8, 2, 3];
        let over_the_air_rekeying_message = OverTheAirRekeyingMessage::<TestParameters>::new(1, &protected_set_of_session_keys);

        assert_eq!(over_the_air_rekeying_message.master_key_identifier, 1);
        assert_eq!(over_the_air_rekeying_message.protected_set_of_session_keys, [1, 2, 3]);
    }
}
