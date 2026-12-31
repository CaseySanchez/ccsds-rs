use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 3.4.11.2 Suspended.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SuspendedIndication {
    pub transaction_identifier: TransactionIdentifier,
    pub condition_code: ConditionCode,
}

impl SuspendedIndication {
    /// CCSDS 727.0-B-5 - 3.4.11.2 Suspended.indication
    pub fn new(transaction_identifier: TransactionIdentifier, condition_code: ConditionCode) -> Self {
        Self { transaction_identifier, condition_code }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::suspended_indication::SuspendedIndication;

    #[test]
    fn holds_parameters() {
        let suspended_indication = SuspendedIndication::new(TransactionIdentifier::new(1, 2), ConditionCode::NakLimitReached);

        assert_eq!(suspended_indication.transaction_identifier, TransactionIdentifier::new(1, 2));
        assert_eq!(suspended_indication.condition_code, ConditionCode::NakLimitReached);
    }
}
