use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 3.4.6.2 Transaction.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransactionIndication {
    pub transaction_identifier: TransactionIdentifier,
}

impl TransactionIndication {
    /// CCSDS 727.0-B-5 - 3.4.6.2 Transaction.indication
    pub fn new(transaction_identifier: TransactionIdentifier) -> Self {
        Self { transaction_identifier }
    }
}

#[cfg(test)]
mod test {
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::transaction_indication::TransactionIndication;

    #[test]
    fn holds_parameters() {
        let transaction_indication = TransactionIndication::new(TransactionIdentifier::new(1, 2));

        assert_eq!(transaction_indication.transaction_identifier, TransactionIdentifier::new(1, 2));
    }
}
