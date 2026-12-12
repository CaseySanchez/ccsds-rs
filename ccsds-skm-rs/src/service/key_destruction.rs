use crate::service::SymmetricKeyManagementParameters;

/// CCSDS 354.0-M-1 - 4.3.3.3.3 Signaling of Keys to Be Destroyed
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyDestructionMessage<'a, Parameters: SymmetricKeyManagementParameters> {
    pub key_identifiers: &'a [Parameters::KeyIdentifier],
}

impl<'a, Parameters: SymmetricKeyManagementParameters> KeyDestructionMessage<'a, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.3.3.3 Signaling of Keys to Be Destroyed
    pub fn new(key_identifiers: &'a [Parameters::KeyIdentifier]) -> Self {
        Self { key_identifiers }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::TestParameters;
    use crate::service::key_destruction::KeyDestructionMessage;

    #[test]
    fn creates_key_destruction_message() {
        let key_identifiers = [10u16, 11];
        let key_destruction_message = KeyDestructionMessage::<TestParameters>::new(&key_identifiers);

        assert_eq!(key_destruction_message.key_identifiers, [10, 11]);
    }
}
