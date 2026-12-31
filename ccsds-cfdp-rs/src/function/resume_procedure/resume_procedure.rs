use core::time::Duration;

use crate::function::transaction::receiving_transaction::ReceivingTransactionState;
use crate::function::transaction::sending_transaction::SendingTransactionState;

/// CCSDS 727.0-B-5 - 4.6.7 Resume Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResumeProcedure;

impl ResumeProcedure {
    /// CCSDS 727.0-B-5 - 4.6.7.2 Resume Procedures at the Sending Entity
    pub fn resume_sending(&self, state: &mut SendingTransactionState, now: Duration) -> bool {
        if !state.suspended {
            return false;
        }

        state.suspended = false;

        if !state.frozen {
            state.resume_timers(now);
        }

        true
    }

    /// CCSDS 727.0-B-5 - 4.6.7.3 Resume Procedures at the Receiving Entity
    pub fn resume_receiving(&self, state: &mut ReceivingTransactionState, now: Duration) -> bool {
        if !state.suspended {
            return false;
        }

        state.suspended = false;

        if !state.frozen {
            state.resume_timers(now);
        }

        true
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::resume_procedure::resume_procedure::ResumeProcedure;
    use crate::function::test_support::receiving_transaction_state;
    use crate::function::test_support::sending_transaction_state;
    use crate::function::transaction::Timer;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;

    #[test]
    fn ignores_transaction_that_is_not_suspended() {
        assert!(!ResumeProcedure.resume_sending(&mut sending_transaction_state(TransmissionMode::Acknowledged), Duration::ZERO));
        assert!(!ResumeProcedure.resume_receiving(&mut receiving_transaction_state(TransmissionMode::Acknowledged), Duration::ZERO));
    }

    #[test]
    fn leaves_timers_of_frozen_transaction_suspended() {
        let mut sending = sending_transaction_state(TransmissionMode::Acknowledged);
        let mut receiving = receiving_transaction_state(TransmissionMode::Acknowledged);
        let mut timer = Timer::start(Duration::ZERO, Duration::from_secs(1));

        timer.suspend(Duration::ZERO);
        sending.inactivity_timer = Some(timer);
        receiving.inactivity_timer = Some(timer);

        for (frozen, expiration) in [(true, None), (false, Some(Duration::from_secs(6)))] {
            sending.suspended = true;
            sending.frozen = frozen;
            receiving.suspended = true;
            receiving.frozen = frozen;

            assert!(ResumeProcedure.resume_sending(&mut sending, Duration::from_secs(5)));
            assert!(ResumeProcedure.resume_receiving(&mut receiving, Duration::from_secs(5)));
            assert_eq!(sending.next_expiration(), expiration);
            assert_eq!(receiving.next_expiration(), expiration);
        }
    }
}
