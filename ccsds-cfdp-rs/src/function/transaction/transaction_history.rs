use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::Direction;
use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminatedTransaction {
    pub transaction_identifier: TransactionIdentifier,
    /// The direction of the PDUs that the local entity received.
    pub direction: Direction,
}

/// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
#[derive(Debug)]
pub struct TransactionHistory<'s> {
    terminated_transactions: &'s mut [Option<TerminatedTransaction>],
    next: usize,
    overwritten: bool,
}

impl<'s> TransactionHistory<'s> {
    pub fn new(terminated_transactions: &'s mut [Option<TerminatedTransaction>]) -> Self {
        Self {
            terminated_transactions,
            next: 0,
            overwritten: false,
        }
    }

    /// Retains a terminated transaction, overwriting the oldest when the pool is full.
    pub fn retain(&mut self, terminated_transaction: TerminatedTransaction) {
        if self.terminated_transactions.is_empty() || self.contains(terminated_transaction) {
            return;
        }

        self.overwritten |= self.terminated_transactions[self.next].is_some();
        self.terminated_transactions[self.next] = Some(terminated_transaction);
        self.next = (self.next + 1) % self.terminated_transactions.len();
    }

    pub fn contains(&self, terminated_transaction: TerminatedTransaction) -> bool {
        self.terminated_transactions.contains(&Some(terminated_transaction))
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn transaction_status(&self, transaction: TerminatedTransaction) -> TransactionStatus {
        if self.contains(transaction) {
            return TransactionStatus::Terminated;
        }

        if self.terminated_transactions.is_empty() || self.overwritten {
            return TransactionStatus::Undefined;
        }

        TransactionStatus::Unrecognized
    }
}

#[cfg(test)]
mod test {
    use crate::function::transaction::transaction_history::TerminatedTransaction;
    use crate::function::transaction::transaction_history::TransactionHistory;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::Direction;
    use crate::service::cfdp_service::TransactionIdentifier;

    fn terminated_transaction(transaction_sequence_number: u64) -> TerminatedTransaction {
        TerminatedTransaction {
            transaction_identifier: TransactionIdentifier::new(1, transaction_sequence_number),
            direction: Direction::TowardFileReceiver,
        }
    }

    #[test]
    fn reports_undefined_without_history() {
        let mut transaction_history = TransactionHistory::new(&mut []);

        transaction_history.retain(terminated_transaction(1));

        assert_eq!(transaction_history.transaction_status(terminated_transaction(1)), TransactionStatus::Undefined);
    }

    #[test]
    fn stops_reporting_unrecognized_once_overwritten() {
        let mut terminated_transactions = [None; 2];
        let mut transaction_history = TransactionHistory::new(&mut terminated_transactions);

        transaction_history.retain(terminated_transaction(1));
        transaction_history.retain(terminated_transaction(1));
        transaction_history.retain(terminated_transaction(2));

        assert_eq!(transaction_history.transaction_status(terminated_transaction(1)), TransactionStatus::Terminated);
        assert_eq!(transaction_history.transaction_status(terminated_transaction(3)), TransactionStatus::Unrecognized);

        transaction_history.retain(terminated_transaction(3));

        assert_eq!(transaction_history.transaction_status(terminated_transaction(1)), TransactionStatus::Undefined);
        assert_eq!(transaction_history.transaction_status(terminated_transaction(3)), TransactionStatus::Terminated);
    }
}
