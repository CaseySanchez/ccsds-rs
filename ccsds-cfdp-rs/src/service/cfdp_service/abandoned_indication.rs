use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 3.4.15.2 Abandoned.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbandonedIndication {
    pub transaction_identifier: TransactionIdentifier,
    pub condition_code: ConditionCode,
    pub progress: u64,
}

impl AbandonedIndication {
    /// CCSDS 727.0-B-5 - 3.4.15.2 Abandoned.indication
    pub fn new(transaction_identifier: TransactionIdentifier, condition_code: ConditionCode, progress: u64) -> Self {
        Self {
            transaction_identifier,
            condition_code,
            progress,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::abandoned_indication::AbandonedIndication;

    #[test]
    fn holds_parameters() {
        let abandoned_indication = AbandonedIndication::new(TransactionIdentifier::new(1, 2), ConditionCode::NakLimitReached, 9);

        assert_eq!(abandoned_indication.transaction_identifier, TransactionIdentifier::new(1, 2));
        assert_eq!(abandoned_indication.condition_code, ConditionCode::NakLimitReached);
        assert_eq!(abandoned_indication.progress, 9);
    }
}
