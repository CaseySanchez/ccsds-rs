use crate::function::transaction::receiving_transaction::ReceivingTransactionState;
use crate::function::transaction::sending_transaction::SendingTransactionState;
use crate::service::cfdp_service::StatusReport;
use crate::service::cfdp_service::TransactionState;

/// CCSDS 727.0-B-5 - 4.6.8 Report Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReportProcedure;

impl ReportProcedure {
    /// CCSDS 727.0-B-5 - 4.6.8 Report Procedures
    pub fn report_sending(&self, state: &SendingTransactionState) -> StatusReport {
        let transaction_state = if state.canceled {
            TransactionState::Canceled
        } else if state.closing {
            TransactionState::Finished
        } else if state.suspended {
            TransactionState::Suspended
        } else {
            TransactionState::Active
        };

        StatusReport::new(transaction_state, state.progress)
    }

    /// CCSDS 727.0-B-5 - 4.6.8 Report Procedures
    pub fn report_receiving(&self, state: &ReceivingTransactionState) -> StatusReport {
        let transaction_state = if state.canceled {
            TransactionState::Canceled
        } else if state.is_finished() {
            TransactionState::Finished
        } else if state.suspended {
            TransactionState::Suspended
        } else {
            TransactionState::Active
        };

        StatusReport::new(transaction_state, state.progress)
    }
}

#[cfg(test)]
mod test {
    use crate::function::report_procedure::report_procedure::ReportProcedure;
    use crate::function::test_support::receiving_transaction_state;
    use crate::function::test_support::sending_transaction_state;
    use crate::function::transaction::receiving_transaction::ReceptionPhase;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::service::cfdp_service::StatusReport;
    use crate::service::cfdp_service::TransactionState;

    #[test]
    fn reports_transaction_state_and_progress() {
        let mut sending = sending_transaction_state(TransmissionMode::Acknowledged);
        let mut receiving = receiving_transaction_state(TransmissionMode::Acknowledged);

        sending.progress = 5;
        receiving.progress = 4;

        assert_eq!(ReportProcedure.report_sending(&sending), StatusReport::new(TransactionState::Active, 5));
        assert_eq!(ReportProcedure.report_receiving(&receiving), StatusReport::new(TransactionState::Active, 4));

        sending.suspended = true;
        receiving.suspended = true;

        assert_eq!(ReportProcedure.report_sending(&sending).transaction_state, TransactionState::Suspended);
        assert_eq!(ReportProcedure.report_receiving(&receiving).transaction_state, TransactionState::Suspended);

        sending.closing = true;
        receiving.reception_phase = ReceptionPhase::Finished;

        assert_eq!(ReportProcedure.report_sending(&sending).transaction_state, TransactionState::Finished);
        assert_eq!(ReportProcedure.report_receiving(&receiving).transaction_state, TransactionState::Finished);

        sending.canceled = true;
        receiving.canceled = true;

        assert_eq!(ReportProcedure.report_sending(&sending).transaction_state, TransactionState::Canceled);
        assert_eq!(ReportProcedure.report_receiving(&receiving).transaction_state, TransactionState::Canceled);
    }
}
