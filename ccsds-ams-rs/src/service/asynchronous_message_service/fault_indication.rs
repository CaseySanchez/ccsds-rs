pub use crate::service::asynchronous_message_service::FaultExpression;

/// CCSDS 735.1-B-1 - 3.1.17 FAULT.INDICATION
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaultIndication {
    pub fault_expression: FaultExpression,
}

impl FaultIndication {
    /// CCSDS 735.1-B-1 - 3.1.17.2 Semantics
    pub fn new(fault_expression: FaultExpression) -> Self {
        Self {
            fault_expression,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::fault_indication::FaultIndication;

    #[test]
    fn accepts_valid_parameters() {
        let fault_indication = FaultIndication::new(FaultExpression::QueryTimedOut { context: 7 });

        assert_eq!(fault_indication.fault_expression, FaultExpression::QueryTimedOut { context: 7 });
    }
}
