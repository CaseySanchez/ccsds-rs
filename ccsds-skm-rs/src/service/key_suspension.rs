use crate::service::SymmetricKeyManagementParameters;

/// CCSDS 354.0-M-1 - 4.3.8.3.3 Signaling of the Set of Key IDs of the Suspended Set of Keys
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeySuspensionMessage<'a, Parameters: SymmetricKeyManagementParameters> {
    pub key_identifiers: &'a [Parameters::KeyIdentifier],
}

impl<'a, Parameters: SymmetricKeyManagementParameters> KeySuspensionMessage<'a, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.8.3.3 Signaling of the Set of Key IDs of the Suspended Set of Keys
    pub fn new(key_identifiers: &'a [Parameters::KeyIdentifier]) -> Self {
        Self { key_identifiers }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::TestParameters;
    use crate::service::key_suspension::KeySuspensionMessage;

    #[test]
    fn creates_key_suspension_message() {
        let key_identifiers = [10u16, 11];
        let key_suspension_message = KeySuspensionMessage::<TestParameters>::new(&key_identifiers);

        assert_eq!(key_suspension_message.key_identifiers, [10, 11]);
    }
}
