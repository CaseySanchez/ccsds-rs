pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::invitation_list::InvitationList;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::subscription_list::SubscriptionList;

/// CCSDS 735.1-B-1 - 5.1.5.14 Declaration Structure
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeclarationStructure<'a> {
    buffer: &'a [u8],
}

impl<'a> DeclarationStructure<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.14 Declaration Structure
    pub fn new(buffer: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        match Self::length(buffer) {
            Ok(length) if length == buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(SupplementaryDataError::InvalidLength),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.14 Declaration Structure
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.5.14 Declaration Structure
    pub fn length(buffer: &[u8]) -> Result<usize, SupplementaryDataError> {
        let subscription_list_length = match SubscriptionList::length(buffer) {
            Ok(subscription_list_length) => subscription_list_length,
            Err(supplementary_data_error) => return Err(supplementary_data_error),
        };

        match InvitationList::length(&buffer[subscription_list_length..]) {
            Ok(invitation_list_length) => Ok(subscription_list_length + invitation_list_length),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.14 Declaration Structure
    pub fn subscription_list(&self) -> SubscriptionList<'a> {
        let subscription_list_end = self.subscription_list_end();
        let subscription_list_start = 0;

        match SubscriptionList::new(&self.buffer[subscription_list_start..subscription_list_end]) {
            Ok(subscription_list) => subscription_list,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.14 Declaration Structure
    pub fn invitation_list(&self) -> InvitationList<'a> {
        let invitation_list_start = self.subscription_list_end();
        let invitation_list_end = self.buffer.len();

        match InvitationList::new(&self.buffer[invitation_list_start..invitation_list_end]) {
            Ok(invitation_list) => invitation_list,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.14 Declaration Structure
    pub fn encode(subscription_list: SubscriptionList<'_>, invitation_list: InvitationList<'_>, buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
        let subscription_list_start = 0;
        let subscription_list_end = subscription_list_start + subscription_list.buffer().len();
        let invitation_list_start = subscription_list_end;
        let invitation_list_end = invitation_list_start + invitation_list.buffer().len();

        match buffer.get_mut(subscription_list_start..invitation_list_end) {
            Some(field) => {
                field[subscription_list_start..subscription_list_end].copy_from_slice(subscription_list.buffer());
                field[invitation_list_start..invitation_list_end].copy_from_slice(invitation_list.buffer());
            },
            None => return Err(SupplementaryDataError::InvalidLength),
        }

        Ok(invitation_list_end)
    }

    fn subscription_list_end(&self) -> usize {
        match SubscriptionList::length(self.buffer) {
            Ok(subscription_list_length) => subscription_list_length,
            Err(_) => self.buffer.len(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.14 Declaration Structure
    pub fn into_subscription_list(self) -> SubscriptionList<'a> {
        let subscription_list_end = self.subscription_list_end();
        let subscription_list_start = 0;

        match SubscriptionList::new(&self.buffer[subscription_list_start..subscription_list_end]) {
            Ok(subscription_list) => subscription_list,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.14 Declaration Structure
    pub fn into_invitation_list(self) -> InvitationList<'a> {
        let invitation_list_start = self.subscription_list_end();
        let invitation_list_end = self.buffer.len();

        match InvitationList::new(&self.buffer[invitation_list_start..invitation_list_end]) {
            Ok(invitation_list) => invitation_list,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::declaration_structure::DeclarationStructure;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::invitation_list::InvitationList;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::subscription_list::SubscriptionList;

    #[test]
    fn encodes_and_reads_declaration_structure() {
        let subscription_list_buffer = [0x00, 0x01, 0x00, 0x05, 0x00, 0x01, 0x00, 0x02, 0x03, 0x45, 0x06];
        let subscription_list = SubscriptionList::new(&subscription_list_buffer).unwrap();
        let invitation_list = InvitationList::new(&[0x00, 0x00]).unwrap();
        let mut buffer = [0u8; 13];
        let length = DeclarationStructure::encode(subscription_list, invitation_list, &mut buffer).unwrap();
        let declaration_structure = DeclarationStructure::new(&buffer[..length]).unwrap();

        assert_eq!(length, 13);
        assert_eq!(declaration_structure.subscription_list(), subscription_list);
        assert_eq!(declaration_structure.invitation_list(), invitation_list);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(DeclarationStructure::new(&[0x00, 0x00]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(DeclarationStructure::new(&[0x00, 0x00, 0x00, 0x00, 0x00]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(DeclarationStructure::encode(SubscriptionList::new(&[0x00, 0x00]).unwrap(), InvitationList::new(&[0x00, 0x00]).unwrap(), &mut [0u8; 3]), Err(SupplementaryDataError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let buffer = [0u8; 4];

        assert_eq!(DeclarationStructure::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_declaration_structure() {
        let buffer = [0x00, 0x01, 0x00, 0x05, 0x00, 0x01, 0x00, 0x02, 0x03, 0x45, 0x06, 0x00, 0x00];
        let subscription_list = DeclarationStructure::new(&buffer).unwrap().into_subscription_list();
        let invitation_list = DeclarationStructure::new(&buffer).unwrap().into_invitation_list();

        assert_eq!(subscription_list.buffer(), &[0x00, 0x01, 0x00, 0x05, 0x00, 0x01, 0x00, 0x02, 0x03, 0x45, 0x06][..]);
        assert_eq!(invitation_list.buffer(), &[0x00, 0x00][..]);
    }
}
