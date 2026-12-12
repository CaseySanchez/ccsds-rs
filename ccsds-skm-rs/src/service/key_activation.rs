use crate::service::SymmetricKeyManagementParameters;

/// CCSDS 354.0-M-1 - 4.3.1.3.3 Signaling of Keys to Be Activated
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyActivationMessage<'a, Parameters: SymmetricKeyManagementParameters> {
    pub key_identifiers: &'a [Parameters::KeyIdentifier],
}

impl<'a, Parameters: SymmetricKeyManagementParameters> KeyActivationMessage<'a, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.1.3.3 Signaling of Keys to Be Activated
    pub fn new(key_identifiers: &'a [Parameters::KeyIdentifier]) -> Self {
        Self { key_identifiers }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::TestParameters;
    use crate::service::key_activation::KeyActivationMessage;

    #[test]
    fn creates_key_activation_message() {
        let key_identifiers = [10u16, 11];
        let key_activation_message = KeyActivationMessage::<TestParameters>::new(&key_identifiers);

        assert_eq!(key_activation_message.key_identifiers, [10, 11]);
    }
}
