use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 3.4.4.2 Resume.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResumeRequest {
    pub transaction_identifier: TransactionIdentifier,
}

impl ResumeRequest {
    /// CCSDS 727.0-B-5 - 3.4.4.2 Resume.request
    pub fn new(transaction_identifier: TransactionIdentifier) -> Self {
        Self { transaction_identifier }
    }
}

#[cfg(test)]
mod test {
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::resume_request::ResumeRequest;

    #[test]
    fn holds_parameters() {
        let resume_request = ResumeRequest::new(TransactionIdentifier::new(1, 2));

        assert_eq!(resume_request.transaction_identifier, TransactionIdentifier::new(1, 2));
    }
}
