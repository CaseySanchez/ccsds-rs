use crate::function::transaction::extent_list::ExtentList;
use crate::function::transaction::receiving_transaction::ReceivingTransactionState;
use crate::function::transaction::sending_transaction::SendingTransactionState;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;

/// CCSDS 727.0-B-5 - 4.11.1 Notice of Completion Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoticeOfCompletionProcedure;

impl NoticeOfCompletionProcedure {
    /// CCSDS 727.0-B-5 - 4.11.1.1 Notice of Completion Procedures at the Sending Entity
    pub fn complete_sending(&self, state: &mut SendingTransactionState, retransmission_extents: &mut ExtentList<'_>) {
        state.terminate();
        state.closing = true;
        retransmission_extents.clear();
    }

    /// CCSDS 727.0-B-5 - 4.11.1.2 Notice of Completion Procedures at the Receiving Entity
    pub fn complete_receiving(&self, state: &mut ReceivingTransactionState) {
        state.terminate();
        state.finished_pending = state.transmission_mode == TransmissionMode::Acknowledged || state.closure_requested == ClosureRequested::Requested;
        state.closing = !state.finished_pending;
    }

    /// CCSDS 727.0-B-5 - 4.6.6.1 Cancel Response Procedures at the Receiving Entity
    pub fn cancel_receiving(&self, state: &mut ReceivingTransactionState, condition_code: ConditionCode, fault_location: Option<u64>) {
        state.disposition_pending = !state.is_finished();
        state.terminate();
        state.canceled = true;
        state.condition_code = condition_code;
        state.fault_location = fault_location;
        state.finished_pending = false;
        state.closing = true;
    }
}

#[cfg(test)]
mod test {
    use crate::function::notice_of_completion_procedure::notice_of_completion_procedure::NoticeOfCompletionProcedure;
    use crate::function::test_support::receiving_transaction_state;
    use crate::function::test_support::sending_transaction_state;
    use crate::function::transaction::Extent;
    use crate::function::transaction::extent_list::ExtentList;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;

    #[test]
    fn completes_sending_transaction() {
        let mut extents = [Extent::default(); 1];
        let mut retransmission_extents = ExtentList::new(&mut extents);
        let mut sending = sending_transaction_state(TransmissionMode::Acknowledged);

        assert_eq!(retransmission_extents.add(Extent::new(0, 1)), Ok(()));

        NoticeOfCompletionProcedure.complete_sending(&mut sending, &mut retransmission_extents);

        assert!(sending.closing);
        assert!(retransmission_extents.extents().is_empty());
    }

    #[test]
    fn issues_finished_only_when_required() {
        let mut acknowledged = receiving_transaction_state(TransmissionMode::Acknowledged);
        let mut unacknowledged = receiving_transaction_state(TransmissionMode::Unacknowledged);

        NoticeOfCompletionProcedure.complete_receiving(&mut acknowledged);
        NoticeOfCompletionProcedure.complete_receiving(&mut unacknowledged);

        assert!(acknowledged.finished_pending && !acknowledged.closing);
        assert!(!unacknowledged.finished_pending && unacknowledged.closing);
    }

    #[test]
    fn closes_on_cancellation_by_sending_entity() {
        let mut receiving = receiving_transaction_state(TransmissionMode::Acknowledged);

        NoticeOfCompletionProcedure.cancel_receiving(&mut receiving, ConditionCode::CancelRequestReceived, Some(1));

        assert!(receiving.closing && receiving.disposition_pending && !receiving.finished_pending);
    }
}
