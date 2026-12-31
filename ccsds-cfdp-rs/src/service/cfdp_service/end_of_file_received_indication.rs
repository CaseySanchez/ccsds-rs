use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 3.4.16.2 EOF-Recv.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndOfFileReceivedIndication {
    pub transaction_identifier: TransactionIdentifier,
}

impl EndOfFileReceivedIndication {
    /// CCSDS 727.0-B-5 - 3.4.16.2 EOF-Recv.indication
    pub fn new(transaction_identifier: TransactionIdentifier) -> Self {
        Self { transaction_identifier }
    }
}

#[cfg(test)]
mod test {
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::end_of_file_received_indication::EndOfFileReceivedIndication;

    #[test]
    fn holds_parameters() {
        let end_of_file_received_indication = EndOfFileReceivedIndication::new(TransactionIdentifier::new(1, 2));

        assert_eq!(end_of_file_received_indication.transaction_identifier, TransactionIdentifier::new(1, 2));
    }
}
