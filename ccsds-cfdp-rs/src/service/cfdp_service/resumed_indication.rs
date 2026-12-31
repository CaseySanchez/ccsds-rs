use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 3.4.12.2 Resumed.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResumedIndication {
    pub transaction_identifier: TransactionIdentifier,
    pub progress: u64,
}

impl ResumedIndication {
    /// CCSDS 727.0-B-5 - 3.4.12.2 Resumed.indication
    pub fn new(transaction_identifier: TransactionIdentifier, progress: u64) -> Self {
        Self { transaction_identifier, progress }
    }
}

#[cfg(test)]
mod test {
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::resumed_indication::ResumedIndication;

    #[test]
    fn holds_parameters() {
        let resumed_indication = ResumedIndication::new(TransactionIdentifier::new(1, 2), 9);

        assert_eq!(resumed_indication.transaction_identifier, TransactionIdentifier::new(1, 2));
        assert_eq!(resumed_indication.progress, 9);
    }
}
