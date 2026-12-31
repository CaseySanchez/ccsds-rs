use crate::function::management_information_base::DefaultFaultHandlers;
use crate::function::transaction::transaction_metadata::TransactionMetadata;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;

/// CCSDS 727.0-B-5 - 4.8 Fault Handling Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FaultHandlingProcedure;

impl FaultHandlingProcedure {
    /// CCSDS 727.0-B-5 - 4.8.1 Fault Handling Procedures
    pub fn select(&self, default_fault_handlers: &DefaultFaultHandlers, transaction_metadata: &TransactionMetadata<'_>, condition_code: ConditionCode) -> HandlerCode {
        match transaction_metadata.fault_handler_override(condition_code) {
            Some(handler_code) => handler_code,
            None => default_fault_handlers.default_fault_handler(condition_code),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::fault_handling_procedure::fault_handling_procedure::FaultHandlingProcedure;
    use crate::function::management_information_base::DefaultFaultHandlers;
    use crate::function::transaction::transaction_metadata::TransactionMetadata;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;

    #[test]
    fn prefers_fault_handler_override() {
        let default_fault_handlers = DefaultFaultHandlers::new(HandlerCode::IssueNoticeOfCancellation).unwrap();
        let mut buffer = [0u8; 16];
        let mut transaction_metadata = TransactionMetadata::new(&mut buffer);

        assert_eq!(FaultHandlingProcedure.select(&default_fault_handlers, &transaction_metadata, ConditionCode::InactivityDetected), HandlerCode::IssueNoticeOfCancellation);
        assert_eq!(transaction_metadata.store(b"", b"", &[4, 1, 0x84]), Ok(()));
        assert_eq!(FaultHandlingProcedure.select(&default_fault_handlers, &transaction_metadata, ConditionCode::InactivityDetected), HandlerCode::AbandonTransaction);
        assert_eq!(FaultHandlingProcedure.select(&default_fault_handlers, &transaction_metadata, ConditionCode::NakLimitReached), HandlerCode::IssueNoticeOfCancellation);
    }
}
