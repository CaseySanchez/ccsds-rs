use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 3.4.5.2 Report.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportRequest {
    pub transaction_identifier: TransactionIdentifier,
}

impl ReportRequest {
    /// CCSDS 727.0-B-5 - 3.4.5.2 Report.request
    pub fn new(transaction_identifier: TransactionIdentifier) -> Self {
        Self { transaction_identifier }
    }
}

#[cfg(test)]
mod test {
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::report_request::ReportRequest;

    #[test]
    fn holds_parameters() {
        let report_request = ReportRequest::new(TransactionIdentifier::new(1, 2));

        assert_eq!(report_request.transaction_identifier, TransactionIdentifier::new(1, 2));
    }
}
