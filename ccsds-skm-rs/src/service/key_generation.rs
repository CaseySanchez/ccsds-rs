use crate::service::SymmetricKeyManagementParameters;

/// CCSDS 354.0-M-1 - 4.3.7.3.2.1 Signaling of Master Key ID for Session Key Generation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyGenerationMessage<'a, Parameters: SymmetricKeyManagementParameters> {
    pub master_key_identifier: Parameters::KeyIdentifier,
    pub session_key_identifiers: &'a [Parameters::KeyIdentifier],
}

impl<'a, Parameters: SymmetricKeyManagementParameters> KeyGenerationMessage<'a, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.7.3.2.1 Signaling of Master Key ID for Session Key Generation
    pub fn new(master_key_identifier: Parameters::KeyIdentifier, session_key_identifiers: &'a [Parameters::KeyIdentifier]) -> Self {
        Self { master_key_identifier, session_key_identifiers }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::TestParameters;
    use crate::service::key_generation::KeyGenerationMessage;

    #[test]
    fn creates_key_generation_message() {
        let session_key_identifiers = [12u16, 13];
        let key_generation_message = KeyGenerationMessage::<TestParameters>::new(1, &session_key_identifiers);

        assert_eq!(key_generation_message.master_key_identifier, 1);
        assert_eq!(key_generation_message.session_key_identifiers, [12, 13]);
    }
}
