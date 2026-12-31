use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 3.4.3.2 Suspend.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SuspendRequest {
    pub transaction_identifier: TransactionIdentifier,
}

impl SuspendRequest {
    /// CCSDS 727.0-B-5 - 3.4.3.2 Suspend.request
    pub fn new(transaction_identifier: TransactionIdentifier) -> Self {
        Self { transaction_identifier }
    }
}

#[cfg(test)]
mod test {
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::suspend_request::SuspendRequest;

    #[test]
    fn holds_parameters() {
        let suspend_request = SuspendRequest::new(TransactionIdentifier::new(1, 2));

        assert_eq!(suspend_request.transaction_identifier, TransactionIdentifier::new(1, 2));
    }
}
