use crate::service::SymmetricKeyManagementParameters;

/// CCSDS 354.0-M-1 - 4.3.9.3.3 Signaling of the Set of Key IDs of the Un-Suspended Keys
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyUnSuspensionMessage<'a, Parameters: SymmetricKeyManagementParameters> {
    pub key_identifiers: &'a [Parameters::KeyIdentifier],
}

impl<'a, Parameters: SymmetricKeyManagementParameters> KeyUnSuspensionMessage<'a, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.9.3.3 Signaling of the Set of Key IDs of the Un-Suspended Keys
    pub fn new(key_identifiers: &'a [Parameters::KeyIdentifier]) -> Self {
        Self { key_identifiers }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::TestParameters;
    use crate::service::key_un_suspension::KeyUnSuspensionMessage;

    #[test]
    fn creates_key_un_suspension_message() {
        let key_identifiers = [10u16, 11];
        let key_un_suspension_message = KeyUnSuspensionMessage::<TestParameters>::new(&key_identifiers);

        assert_eq!(key_un_suspension_message.key_identifiers, [10, 11]);
    }
}
