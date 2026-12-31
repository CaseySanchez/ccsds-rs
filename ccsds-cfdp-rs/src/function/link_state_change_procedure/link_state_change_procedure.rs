use core::time::Duration;

use crate::function::transaction::receiving_transaction::ReceivingTransactionState;
use crate::function::transaction::sending_transaction::SendingTransactionState;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;

/// CCSDS 727.0-B-5 - 4.12 Link State Change Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LinkStateChangeProcedure;

impl LinkStateChangeProcedure {
    /// CCSDS 727.0-B-5 - 4.12.2.1 Transmission Opportunity Procedures
    pub fn freeze_transmission(&self, state: &mut SendingTransactionState, now: Duration) {
        state.frozen = true;
        state.suspend_timers(now);
    }

    /// CCSDS 727.0-B-5 - 4.12.2.3 Transmission Opportunity Procedures
    pub fn thaw_transmission(&self, state: &mut SendingTransactionState, now: Duration) {
        state.frozen = false;

        if !state.suspended {
            state.resume_timers(now);
        }
    }

    /// CCSDS 727.0-B-5 - 4.12.2.6 Reception Opportunity Procedures
    pub fn freeze_reception(&self, state: &mut ReceivingTransactionState, now: Duration) {
        if state.transmission_mode == TransmissionMode::Unacknowledged {
            return;
        }

        state.frozen = true;
        state.suspend_timers(now);
    }

    /// CCSDS 727.0-B-5 - 4.12.2.8 Reception Opportunity Procedures
    pub fn thaw_reception(&self, state: &mut ReceivingTransactionState, now: Duration) {
        if state.transmission_mode == TransmissionMode::Unacknowledged {
            return;
        }

        state.frozen = false;

        if !state.suspended {
            state.resume_timers(now);
        }
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::link_state_change_procedure::link_state_change_procedure::LinkStateChangeProcedure;
    use crate::function::test_support::receiving_transaction_state;
    use crate::function::test_support::sending_transaction_state;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;

    #[test]
    fn freezes_and_thaws_without_changing_suspension() {
        let mut sending = sending_transaction_state(TransmissionMode::Unacknowledged);
        let mut receiving = receiving_transaction_state(TransmissionMode::Acknowledged);

        sending.suspended = true;
        receiving.suspended = true;
        LinkStateChangeProcedure.freeze_transmission(&mut sending, Duration::ZERO);
        LinkStateChangeProcedure.freeze_reception(&mut receiving, Duration::ZERO);

        assert!(sending.frozen && receiving.frozen);

        LinkStateChangeProcedure.thaw_transmission(&mut sending, Duration::ZERO);
        LinkStateChangeProcedure.thaw_reception(&mut receiving, Duration::ZERO);

        assert!(!sending.frozen && !receiving.frozen);
        assert!(sending.is_inhibited() && receiving.is_inhibited());
    }

    #[test]
    fn excludes_unacknowledged_reception() {
        let mut receiving = receiving_transaction_state(TransmissionMode::Unacknowledged);

        LinkStateChangeProcedure.freeze_reception(&mut receiving, Duration::ZERO);

        assert!(!receiving.frozen);
    }
}
