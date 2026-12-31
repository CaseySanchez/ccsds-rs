use crate::service::cfdp_service::TransactionIdentifier;
use crate::service::cfdp_service::messages_to_user::MessagesToUser;

/// CCSDS 727.0-B-5 - 3.4.9.2 Metadata-Recv.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetadataReceivedIndication<'a> {
    pub transaction_identifier: TransactionIdentifier,
    pub source_entity_identifier: u64,
    pub file_size: Option<u64>,
    pub source_file_name: Option<&'a [u8]>,
    pub destination_file_name: Option<&'a [u8]>,
    pub messages_to_user: MessagesToUser<'a>,
}

impl<'a> MetadataReceivedIndication<'a> {
    /// CCSDS 727.0-B-5 - 3.4.9.2 Metadata-Recv.indication
    pub fn new(transaction_identifier: TransactionIdentifier, source_entity_identifier: u64, file_size: Option<u64>, source_file_name: Option<&'a [u8]>, destination_file_name: Option<&'a [u8]>, messages_to_user: MessagesToUser<'a>) -> Self {
        Self {
            transaction_identifier,
            source_entity_identifier,
            file_size,
            source_file_name,
            destination_file_name,
            messages_to_user,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::messages_to_user::MessagesToUser;
    use crate::service::cfdp_service::metadata_received_indication::MetadataReceivedIndication;

    #[test]
    fn holds_parameters() {
        let metadata_received_indication = MetadataReceivedIndication::new(TransactionIdentifier::new(1, 2), 1, Some(9), Some(&b"a"[..]), Some(&b"b"[..]), MessagesToUser::new(&[2, 1, 7]));

        assert_eq!(metadata_received_indication.transaction_identifier, TransactionIdentifier::new(1, 2));
        assert_eq!(metadata_received_indication.source_entity_identifier, 1);
        assert_eq!(metadata_received_indication.file_size, Some(9));
        assert_eq!(metadata_received_indication.source_file_name, Some(&b"a"[..]));
        assert_eq!(metadata_received_indication.destination_file_name, Some(&b"b"[..]));
        assert_eq!(metadata_received_indication.messages_to_user, MessagesToUser::new(&[2, 1, 7]));
    }
}
