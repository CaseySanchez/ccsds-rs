use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
use crate::protocol_data_unit::length_value_object::LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::FilestoreRequestError;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::filestore_request::FilestoreRequest;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::filestore_request_mut::FilestoreRequestMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::service::cfdp_service::transaction_indication::TransactionIndication;
use crate::service::cfdp_service::end_of_file_sent_indication::EndOfFileSentIndication;
use crate::service::cfdp_service::transaction_finished_indication::TransactionFinishedIndication;
use crate::service::cfdp_service::metadata_received_indication::MetadataReceivedIndication;
use crate::service::cfdp_service::file_segment_received_indication::FileSegmentReceivedIndication;
use crate::service::cfdp_service::suspended_indication::SuspendedIndication;
use crate::service::cfdp_service::resumed_indication::ResumedIndication;
use crate::service::cfdp_service::report_indication::ReportIndication;
use crate::service::cfdp_service::fault_indication::FaultIndication;
use crate::service::cfdp_service::abandoned_indication::AbandonedIndication;
use crate::service::cfdp_service::end_of_file_received_indication::EndOfFileReceivedIndication;

pub mod put_request;
pub mod cancel_request;
pub mod suspend_request;
pub mod resume_request;
pub mod report_request;
pub mod transaction_indication;
pub mod end_of_file_sent_indication;
pub mod transaction_finished_indication;
pub mod metadata_received_indication;
pub mod file_segment_received_indication;
pub mod suspended_indication;
pub mod resumed_indication;
pub mod report_indication;
pub mod fault_indication;
pub mod abandoned_indication;
pub mod end_of_file_received_indication;
pub mod messages_to_user;
pub mod filestore_responses;

/// CCSDS 727.0-B-5 - 3.2 Summary of Primitives
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CfdpServiceError {
    MissingFileName,
    InvalidFileNameLength,
    UnexpectedSegmentationControl,
    InvalidConditionCode,
    InvalidHandlerCode,
    InvalidFlowLabelLength,
    InvalidMessageToUserLength,
    MissingSecondFileName,
    UnexpectedSecondFileName,
}

/// CCSDS 727.0-B-5 - 3.2.9 Transaction ID
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransactionIdentifier {
    pub source_entity_identifier: u64,
    pub transaction_sequence_number: u64,
}

impl TransactionIdentifier {
    /// CCSDS 727.0-B-5 - 3.2.9 Transaction ID
    pub fn new(source_entity_identifier: u64, transaction_sequence_number: u64) -> Self {
        Self {
            source_entity_identifier,
            transaction_sequence_number,
        }
    }
}

/// CCSDS 727.0-B-5 - 3.2.11 Status Report
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionState {
    Finished,
    Canceled,
    Suspended,
    Active,
}

/// CCSDS 727.0-B-5 - 3.2.11 Status Report
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusReport {
    pub transaction_state: TransactionState,
    pub progress: u64,
}

impl StatusReport {
    /// CCSDS 727.0-B-5 - 3.2.11 Status Report
    pub fn new(transaction_state: TransactionState, progress: u64) -> Self {
        Self { transaction_state, progress }
    }
}

/// CCSDS 727.0-B-5 - 3.2.12 Fault Handler Overrides
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaultHandlerOverrideParameter {
    pub condition_code: ConditionCode,
    pub handler_code: HandlerCode,
}

/// CCSDS 727.0-B-5 - 3.2.15 Filestore Requests
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilestoreRequestParameter<'a> {
    pub action_code: ActionCode,
    pub first_file_name: &'a [u8],
    pub second_file_name: Option<&'a [u8]>,
}

impl<'a> FilestoreRequestParameter<'a> {
    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn read(filestore_request: &FilestoreRequest<'a>) -> Result<Self, FilestoreRequestError> {
        if let Err(filestore_request_error) = filestore_request.validate() {
            return Err(filestore_request_error);
        }

        match (filestore_request.action_code(), filestore_request.first_file_name(), filestore_request.second_file_name()) {
            (Ok(action_code), Ok(first_file_name), Ok(second_file_name)) => Ok(Self {
                action_code,
                first_file_name: first_file_name.value(),
                second_file_name: second_file_name.map(|second_file_name| second_file_name.value()),
            }),
            (Err(filestore_request_error), _, _) | (_, Err(filestore_request_error), _) | (_, _, Err(filestore_request_error)) => Err(filestore_request_error),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn write<'b>(&self, buffer: &'b mut [u8]) -> Result<&'b [u8], FilestoreRequestError> {
        let mut filestore_request_length = 1 + LENGTH_VALUE_OBJECT_MINIMUM_LENGTH + self.first_file_name.len();

        if let Some(second_file_name) = self.second_file_name {
            filestore_request_length += LENGTH_VALUE_OBJECT_MINIMUM_LENGTH + second_file_name.len();
        }

        let filestore_request_buffer = match buffer.get_mut(..filestore_request_length) {
            Some(filestore_request_buffer) => filestore_request_buffer,
            None => return Err(FilestoreRequestError::InvalidLength),
        };

        filestore_request_buffer.fill(0);

        let mut filestore_request = match FilestoreRequestMut::new(filestore_request_buffer) {
            Ok(filestore_request) => filestore_request,
            Err(filestore_request_error) => return Err(filestore_request_error),
        };

        filestore_request.set_action_code(self.action_code);

        if let Err(filestore_request_error) = filestore_request.set_first_file_name(self.first_file_name) {
            return Err(filestore_request_error);
        }

        if let Some(second_file_name) = self.second_file_name
            && let Err(filestore_request_error) = filestore_request.set_second_file_name(second_file_name)
        {
            return Err(filestore_request_error);
        }

        Ok(filestore_request_buffer)
    }
}

/// CCSDS 727.0-B-5 - 3.2.2 Summary of Primitives
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Indication<'a> {
    TransactionIndication(TransactionIndication),
    EndOfFileSentIndication(EndOfFileSentIndication),
    TransactionFinishedIndication(TransactionFinishedIndication<'a>),
    MetadataReceivedIndication(MetadataReceivedIndication<'a>),
    FileSegmentReceivedIndication(FileSegmentReceivedIndication<'a>),
    SuspendedIndication(SuspendedIndication),
    ResumedIndication(ResumedIndication),
    ReportIndication(ReportIndication),
    FaultIndication(FaultIndication),
    AbandonedIndication(AbandonedIndication),
    EndOfFileReceivedIndication(EndOfFileReceivedIndication),
}
