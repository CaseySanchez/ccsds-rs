use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 4.4 Transaction Start Notification Procedure
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransactionStartNotificationProcedure {
    next_transaction_sequence_number: u64,
    transaction_sequence_number_maximum: u64,
}

impl TransactionStartNotificationProcedure {
    /// CCSDS 727.0-B-5 - 4.4.1 Transaction Start Notification Procedure
    pub fn new(next_transaction_sequence_number: u64, transaction_sequence_number_maximum: u64) -> Self {
        Self {
            next_transaction_sequence_number,
            transaction_sequence_number_maximum,
        }
    }

    pub fn next_transaction_sequence_number(&self) -> u64 {
        self.next_transaction_sequence_number
    }

    /// CCSDS 727.0-B-5 - 4.4.1 Transaction Start Notification Procedure
    pub fn issue(&mut self, source_entity_identifier: u64) -> TransactionIdentifier {
        let transaction_sequence_number = self.next_transaction_sequence_number;

        self.next_transaction_sequence_number = if transaction_sequence_number >= self.transaction_sequence_number_maximum { 0 } else { transaction_sequence_number + 1 };

        TransactionIdentifier::new(source_entity_identifier, transaction_sequence_number)
    }
}

#[cfg(test)]
mod test {
    use crate::function::transaction_start_notification_procedure::transaction_start_notification_procedure::TransactionStartNotificationProcedure;
    use crate::service::cfdp_service::TransactionIdentifier;

    #[test]
    fn issues_sequential_transaction_identifiers() {
        let mut transaction_start_notification_procedure = TransactionStartNotificationProcedure::new(254, 255);

        assert_eq!(transaction_start_notification_procedure.issue(1), TransactionIdentifier::new(1, 254));
        assert_eq!(transaction_start_notification_procedure.issue(1), TransactionIdentifier::new(1, 255));
        assert_eq!(transaction_start_notification_procedure.next_transaction_sequence_number(), 0);
        assert_eq!(transaction_start_notification_procedure.issue(1), TransactionIdentifier::new(1, 0));
    }
}
