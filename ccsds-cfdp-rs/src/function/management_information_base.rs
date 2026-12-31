use core::time::Duration;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagementInformationBaseError {
    InvalidConditionCode,
    InvalidHandlerCode,
    InvalidInactivityHandlerCode,
}

/// CCSDS 727.0-B-5 - 8.2 Local Entity Configuration Information
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefaultFaultHandlers {
    handler_codes: [HandlerCode; 16],
}

impl DefaultFaultHandlers {
    /// CCSDS 727.0-B-5 - 8.2 Local Entity Configuration Information
    pub fn new(handler_code: HandlerCode) -> Result<Self, ManagementInformationBaseError> {
        if let HandlerCode::Reserved(_) = handler_code {
            return Err(ManagementInformationBaseError::InvalidHandlerCode);
        }

        let mut handler_codes = [handler_code; 16];

        handler_codes[usize::from(u8::from(ConditionCode::InactivityDetected))] = HandlerCode::IssueNoticeOfCancellation;

        Ok(Self { handler_codes })
    }

    /// CCSDS 727.0-B-5 - 8.2 Local Entity Configuration Information
    pub fn set_default_fault_handler(&mut self, condition_code: ConditionCode, handler_code: HandlerCode) -> Result<(), ManagementInformationBaseError> {
        if !condition_code.is_fault() {
            return Err(ManagementInformationBaseError::InvalidConditionCode);
        }

        if let HandlerCode::Reserved(_) = handler_code {
            return Err(ManagementInformationBaseError::InvalidHandlerCode);
        }

        if condition_code == ConditionCode::InactivityDetected && handler_code != HandlerCode::IssueNoticeOfCancellation {
            return Err(ManagementInformationBaseError::InvalidInactivityHandlerCode);
        }

        self.handler_codes[usize::from(u8::from(condition_code))] = handler_code;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 8.2 Local Entity Configuration Information
    pub fn default_fault_handler(&self, condition_code: ConditionCode) -> HandlerCode {
        match self.handler_codes.get(usize::from(u8::from(condition_code))) {
            Some(handler_code) => *handler_code,
            None => HandlerCode::IssueNoticeOfCancellation,
        }
    }
}

/// CCSDS 727.0-B-5 - 8.2 Local Entity Configuration Information
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalEntityConfigurationInformation {
    pub local_entity_identifier: u64,
    pub end_of_file_sent_indication_required: bool,
    pub end_of_file_received_indication_required: bool,
    pub file_segment_received_indication_required: bool,
    pub transaction_finished_indication_required_when_acting_as_receiving_entity: bool,
    pub suspended_indication_required_when_acting_as_receiving_entity: bool,
    pub resumed_indication_required_when_acting_as_receiving_entity: bool,
    pub default_fault_handlers: DefaultFaultHandlers,
}

/// CCSDS 727.0-B-5 - 8.3 Remote Entity Configuration Information
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispositionOfIncompleteReceivedFile {
    Discard,
    Retain,
}

/// CCSDS 727.0-B-5 - 8.3 Remote Entity Configuration Information
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoteEntityConfigurationInformation<Address> {
    pub remote_entity_identifier: u64,
    pub protocol_version_number: u8,
    pub unitdata_transfer_address: Address,
    pub positive_acknowledgment_timer_interval: Option<Duration>,
    pub negative_acknowledgment_timer_interval: Option<Duration>,
    pub keep_alive_interval: Option<Duration>,
    pub immediate_negative_acknowledgment_mode_enabled: bool,
    pub default_transmission_mode: TransmissionMode,
    pub transaction_closure_requested: ClosureRequested,
    pub check_limit: u64,
    pub default_type_of_checksum: u8,
    pub disposition_of_incomplete_received_file: DispositionOfIncompleteReceivedFile,
    pub cyclic_redundancy_checks_required_on_transmission: bool,
    pub maximum_file_segment_length: usize,
    pub keep_alive_discrepancy_limit: Option<u64>,
    pub positive_acknowledgment_timer_expiration_limit: u64,
    pub negative_acknowledgment_timer_expiration_limit: u64,
    pub transaction_inactivity_limit: Duration,
}

/// CCSDS 727.0-B-5 - 8.1 General
pub trait ManagementInformationBase {
    type Address: Copy;

    /// CCSDS 727.0-B-5 - 8.2 Local Entity Configuration Information
    fn local_entity_configuration_information(&self) -> LocalEntityConfigurationInformation;

    /// CCSDS 727.0-B-5 - 8.3 Remote Entity Configuration Information
    fn remote_entity_configuration_information(&self, remote_entity_identifier: u64) -> Option<RemoteEntityConfigurationInformation<Self::Address>>;

    /// CCSDS 727.0-B-5 - 4.6.3 Unacknowledged Mode Procedures
    fn check_timer_interval(&self, remote_entity_identifier: u64) -> Duration;
}

#[cfg(test)]
mod test {
    use crate::function::management_information_base::DefaultFaultHandlers;
    use crate::function::management_information_base::ManagementInformationBaseError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;

    #[test]
    fn selects_default_fault_handlers() {
        let mut default_fault_handlers = DefaultFaultHandlers::new(HandlerCode::IgnoreError).unwrap();

        assert_eq!(default_fault_handlers.default_fault_handler(ConditionCode::NakLimitReached), HandlerCode::IgnoreError);
        assert_eq!(default_fault_handlers.default_fault_handler(ConditionCode::InactivityDetected), HandlerCode::IssueNoticeOfCancellation);
        assert_eq!(default_fault_handlers.set_default_fault_handler(ConditionCode::NakLimitReached, HandlerCode::AbandonTransaction), Ok(()));
        assert_eq!(default_fault_handlers.default_fault_handler(ConditionCode::NakLimitReached), HandlerCode::AbandonTransaction);
    }

    #[test]
    fn rejects_invalid_default_fault_handlers() {
        let mut default_fault_handlers = DefaultFaultHandlers::new(HandlerCode::IgnoreError).unwrap();

        assert_eq!(DefaultFaultHandlers::new(HandlerCode::Reserved(0)), Err(ManagementInformationBaseError::InvalidHandlerCode));
        assert_eq!(default_fault_handlers.set_default_fault_handler(ConditionCode::NoError, HandlerCode::IgnoreError), Err(ManagementInformationBaseError::InvalidConditionCode));
        assert_eq!(default_fault_handlers.set_default_fault_handler(ConditionCode::NakLimitReached, HandlerCode::Reserved(5)), Err(ManagementInformationBaseError::InvalidHandlerCode));
        assert_eq!(default_fault_handlers.set_default_fault_handler(ConditionCode::InactivityDetected, HandlerCode::IgnoreError), Err(ManagementInformationBaseError::InvalidInactivityHandlerCode));
    }
}
