use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 3.4.14.2 Fault.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaultIndication {
    pub transaction_identifier: TransactionIdentifier,
    pub condition_code: ConditionCode,
    pub progress: u64,
}

impl FaultIndication {
    /// CCSDS 727.0-B-5 - 3.4.14.2 Fault.indication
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
    use crate::service::cfdp_service::fault_indication::FaultIndication;

    #[test]
    fn holds_parameters() {
        let fault_indication = FaultIndication::new(TransactionIdentifier::new(1, 2), ConditionCode::NakLimitReached, 9);

        assert_eq!(fault_indication.transaction_identifier, TransactionIdentifier::new(1, 2));
        assert_eq!(fault_indication.condition_code, ConditionCode::NakLimitReached);
        assert_eq!(fault_indication.progress, 9);
    }
}
