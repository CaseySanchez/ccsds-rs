use crate::function::transaction::receiving_transaction::ReceivingTransactionState;
use crate::function::transaction::sending_transaction::SendingTransactionState;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;

/// CCSDS 727.0-B-5 - 4.6.5 Keep Alive Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeepAliveProcedure;

impl KeepAliveProcedure {
    /// CCSDS 727.0-B-5 - 4.6.5.2 Keep Alive Procedures at the Receiving Entity
    pub fn request(&self, state: &mut ReceivingTransactionState) {
        if state.transmission_mode == TransmissionMode::Acknowledged && state.end_of_file.is_none() && !state.is_finished() {
            state.keep_alive_pending = true;
        }
    }

    /// CCSDS 727.0-B-5 - 4.6.5.2.3 Keep Alive Procedures at the Receiving Entity
    pub fn cease(&self, state: &mut ReceivingTransactionState) {
        state.keep_alive_pending = false;
        state.keep_alive_timer = None;
    }

    /// CCSDS 727.0-B-5 - 4.6.5.3.1 Keep Alive Procedures at the Sending Entity
    pub fn is_limit_reached(&self, state: &SendingTransactionState, progress: u64, keep_alive_discrepancy_limit: Option<u64>) -> bool {
        keep_alive_discrepancy_limit.is_some_and(|keep_alive_discrepancy_limit| state.progress.saturating_sub(progress) > keep_alive_discrepancy_limit)
    }
}

#[cfg(test)]
mod test {
    use crate::function::keep_alive_procedure::keep_alive_procedure::KeepAliveProcedure;
    use crate::function::test_support::receiving_transaction_state;
    use crate::function::test_support::sending_transaction_state;
    use crate::function::transaction::receiving_transaction::ReceivedEndOfFile;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;

    #[test]
    fn ceases_after_end_of_file() {
        let mut receiving = receiving_transaction_state(TransmissionMode::Acknowledged);

        KeepAliveProcedure.request(&mut receiving);

        assert!(receiving.keep_alive_pending);

        KeepAliveProcedure.cease(&mut receiving);
        receiving.end_of_file = Some(ReceivedEndOfFile { file_size: 0, file_checksum: 0 });
        KeepAliveProcedure.request(&mut receiving);

        assert!(!receiving.keep_alive_pending);
    }

    #[test]
    fn detects_excessive_discrepancy() {
        let mut sending = sending_transaction_state(TransmissionMode::Acknowledged);

        sending.progress = 100;

        assert!(!KeepAliveProcedure.is_limit_reached(&sending, 50, Some(50)));
        assert!(KeepAliveProcedure.is_limit_reached(&sending, 49, Some(50)));
        assert!(!KeepAliveProcedure.is_limit_reached(&sending, 0, None));
    }
}
