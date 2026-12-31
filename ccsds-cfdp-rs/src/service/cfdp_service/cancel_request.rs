use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 3.4.2.2 Cancel.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancelRequest {
    pub transaction_identifier: TransactionIdentifier,
}

impl CancelRequest {
    /// CCSDS 727.0-B-5 - 3.4.2.2 Cancel.request
    pub fn new(transaction_identifier: TransactionIdentifier) -> Self {
        Self { transaction_identifier }
    }
}

#[cfg(test)]
mod test {
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::cancel_request::CancelRequest;

    #[test]
    fn holds_parameters() {
        let cancel_request = CancelRequest::new(TransactionIdentifier::new(1, 2));

        assert_eq!(cancel_request.transaction_identifier, TransactionIdentifier::new(1, 2));
    }
}
