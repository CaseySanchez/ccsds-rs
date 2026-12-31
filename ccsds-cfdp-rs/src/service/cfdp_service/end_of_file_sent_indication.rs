use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 3.4.7.2 EOF-Sent.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndOfFileSentIndication {
    pub transaction_identifier: TransactionIdentifier,
}

impl EndOfFileSentIndication {
    /// CCSDS 727.0-B-5 - 3.4.7.2 EOF-Sent.indication
    pub fn new(transaction_identifier: TransactionIdentifier) -> Self {
        Self { transaction_identifier }
    }
}

#[cfg(test)]
mod test {
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::end_of_file_sent_indication::EndOfFileSentIndication;

    #[test]
    fn holds_parameters() {
        let end_of_file_sent_indication = EndOfFileSentIndication::new(TransactionIdentifier::new(1, 2));

        assert_eq!(end_of_file_sent_indication.transaction_identifier, TransactionIdentifier::new(1, 2));
    }
}
