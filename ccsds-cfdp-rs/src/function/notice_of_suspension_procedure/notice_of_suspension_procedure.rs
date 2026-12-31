use core::time::Duration;

use crate::function::transaction::receiving_transaction::ReceivingTransactionState;
use crate::function::transaction::sending_transaction::SendingTransactionState;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;

/// CCSDS 727.0-B-5 - 4.11.2.5 General
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoticeOfSuspensionProcedure;

impl NoticeOfSuspensionProcedure {
    /// CCSDS 727.0-B-5 - 4.11.2.6 Notice of Suspension Procedures at the Sending Entity
    pub fn suspend_sending(&self, state: &mut SendingTransactionState, now: Duration) -> bool {
        if state.suspended {
            return false;
        }

        state.suspended = true;
        state.suspend_timers(now);

        true
    }

    /// CCSDS 727.0-B-5 - 4.11.2.7 Notice of Suspension Procedures at the Receiving Entity
    pub fn suspend_receiving(&self, state: &mut ReceivingTransactionState, now: Duration) -> bool {
        if state.suspended || state.transmission_mode == TransmissionMode::Unacknowledged {
            return false;
        }

        state.suspended = true;
        state.suspend_timers(now);

        true
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::notice_of_suspension_procedure::notice_of_suspension_procedure::NoticeOfSuspensionProcedure;
    use crate::function::test_support::receiving_transaction_state;
    use crate::function::test_support::sending_transaction_state;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;

    #[test]
    fn ignores_repeated_suspension() {
        let mut sending = sending_transaction_state(TransmissionMode::Unacknowledged);
        let mut receiving = receiving_transaction_state(TransmissionMode::Acknowledged);

        assert!(NoticeOfSuspensionProcedure.suspend_sending(&mut sending, Duration::ZERO));
        assert!(!NoticeOfSuspensionProcedure.suspend_sending(&mut sending, Duration::ZERO));
        assert!(NoticeOfSuspensionProcedure.suspend_receiving(&mut receiving, Duration::ZERO));
        assert!(!NoticeOfSuspensionProcedure.suspend_receiving(&mut receiving, Duration::ZERO));
    }

    #[test]
    fn ignores_suspension_of_unacknowledged_reception() {
        let mut receiving = receiving_transaction_state(TransmissionMode::Unacknowledged);

        assert!(!NoticeOfSuspensionProcedure.suspend_receiving(&mut receiving, Duration::ZERO));
        assert!(!receiving.suspended);
    }
}
