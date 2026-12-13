use crate::service::delay_tolerant_payload_conditioning_service::FaultExpression;

/// CCSDS 734.2-B-1 - E2.1.5.5 Fault.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaultIndication {
    pub fault_expression: FaultExpression,
}

impl FaultIndication {
    /// CCSDS 734.2-B-1 - E2.1.5.5 Fault.indication
    pub fn new(fault_expression: FaultExpression) -> Self {
        Self { fault_expression }
    }
}

#[cfg(test)]
mod test {
    use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
    use crate::service::delay_tolerant_payload_conditioning_service::FaultExpression;
    use crate::service::delay_tolerant_payload_conditioning_service::fault_indication::FaultIndication;

    #[test]
    fn creates_a_fault_indication() {
        let fault_expression = FaultExpression::ProcedureError(DelayTolerantPayloadConditioningProcedureError::UnknownTransmissionProfile);

        assert_eq!(FaultIndication::new(fault_expression).fault_expression, fault_expression);
    }
}
