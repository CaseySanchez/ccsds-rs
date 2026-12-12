use crate::service::SymmetricKeyManagementParameters;

/// CCSDS 354.0-M-1 - 4.3.2.3.3 Signaling of Keys to Be Deactivated
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyDeactivationMessage<'a, Parameters: SymmetricKeyManagementParameters> {
    pub key_identifiers: &'a [Parameters::KeyIdentifier],
}

impl<'a, Parameters: SymmetricKeyManagementParameters> KeyDeactivationMessage<'a, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.2.3.3 Signaling of Keys to Be Deactivated
    pub fn new(key_identifiers: &'a [Parameters::KeyIdentifier]) -> Self {
        Self { key_identifiers }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::TestParameters;
    use crate::service::key_deactivation::KeyDeactivationMessage;

    #[test]
    fn creates_key_deactivation_message() {
        let key_identifiers = [10u16, 11];
        let key_deactivation_message = KeyDeactivationMessage::<TestParameters>::new(&key_identifiers);

        assert_eq!(key_deactivation_message.key_identifiers, [10, 11]);
    }
}
