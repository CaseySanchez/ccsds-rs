use crate::service::cfdp_service::StatusReport;
use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 3.4.13.2 Report.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportIndication {
    pub transaction_identifier: TransactionIdentifier,
    pub status_report: StatusReport,
}

impl ReportIndication {
    /// CCSDS 727.0-B-5 - 3.4.13.2 Report.indication
    pub fn new(transaction_identifier: TransactionIdentifier, status_report: StatusReport) -> Self {
        Self { transaction_identifier, status_report }
    }
}

#[cfg(test)]
mod test {
    use crate::service::cfdp_service::StatusReport;
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::TransactionState;
    use crate::service::cfdp_service::report_indication::ReportIndication;

    #[test]
    fn holds_parameters() {
        let report_indication = ReportIndication::new(TransactionIdentifier::new(1, 2), StatusReport::new(TransactionState::Active, 9));

        assert_eq!(report_indication.transaction_identifier, TransactionIdentifier::new(1, 2));
        assert_eq!(report_indication.status_report, StatusReport::new(TransactionState::Active, 9));
    }
}
