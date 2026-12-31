use crate::function::transaction::receiving_transaction::ReceivingTransactionState;
use crate::function::transaction::sending_transaction::SendingTransactionState;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;

/// CCSDS 727.0-B-5 - 4.11.2 Notice of Cancellation Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoticeOfCancellationProcedure;

impl NoticeOfCancellationProcedure {
    /// CCSDS 727.0-B-5 - 4.11.2.2 Notice of Cancellation Procedures at the Sending Entity
    pub fn cancel_sending(&self, state: &mut SendingTransactionState, condition_code: ConditionCode) {
        state.terminate();
        state.canceled = true;
        state.suspended = false;
        state.end_of_file_condition_code = Some(condition_code);
        state.end_of_file_pending = true;
    }

    /// CCSDS 727.0-B-5 - 4.11.2.3 Notice of Cancellation Procedures at the Receiving Entity
    pub fn cancel_receiving(&self, state: &mut ReceivingTransactionState, condition_code: ConditionCode, local_entity_identifier: u64) {
        state.disposition_pending = !state.is_finished();
        state.terminate();
        state.canceled = true;
        state.suspended = false;
        state.condition_code = condition_code;
        state.fault_location = Some(local_entity_identifier);
        state.finished_pending = state.transmission_mode == TransmissionMode::Acknowledged || (state.metadata_received && state.closure_requested == ClosureRequested::Requested);
        state.closing = !state.finished_pending;
    }
}

#[cfg(test)]
mod test {
    use crate::function::notice_of_cancellation_procedure::notice_of_cancellation_procedure::NoticeOfCancellationProcedure;
    use crate::function::test_support::receiving_transaction_state;
    use crate::function::test_support::sending_transaction_state;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;

    #[test]
    fn issues_end_of_file_on_cancellation_at_sending_entity() {
        let mut sending = sending_transaction_state(TransmissionMode::Acknowledged);

        sending.metadata_pending = true;
        NoticeOfCancellationProcedure.cancel_sending(&mut sending, ConditionCode::InactivityDetected);

        assert!(sending.canceled && sending.end_of_file_pending && !sending.metadata_pending);
        assert_eq!(sending.end_of_file_condition_code, Some(ConditionCode::InactivityDetected));
    }

    #[test]
    fn issues_finished_only_when_required_at_receiving_entity() {
        for (transmission_mode, metadata_received, closure_requested, finished_pending) in [
            (TransmissionMode::Acknowledged, false, ClosureRequested::NotRequested, true),
            (TransmissionMode::Unacknowledged, true, ClosureRequested::Requested, true),
            (TransmissionMode::Unacknowledged, true, ClosureRequested::NotRequested, false),
            (TransmissionMode::Unacknowledged, false, ClosureRequested::NotRequested, false),
        ] {
            let mut receiving = receiving_transaction_state(transmission_mode);

            receiving.metadata_received = metadata_received;
            receiving.closure_requested = closure_requested;
            NoticeOfCancellationProcedure.cancel_receiving(&mut receiving, ConditionCode::CancelRequestReceived, 2);

            assert_eq!(receiving.finished_pending, finished_pending);
            assert_eq!(receiving.closing, !finished_pending);
            assert!(receiving.disposition_pending);
            assert_eq!(receiving.fault_location, Some(2));
        }
    }
}
