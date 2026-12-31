use crate::function::protocol_data_unit_generation_procedure::minimum_length;
use crate::function::user_operation::UserOperationError;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::protocol_data_unit::entity_identifier::ENTITY_IDENTIFIER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::length_value_object::LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;
use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::length_value_object::length_value_object_mut::LengthValueObjectMut;
use crate::protocol_data_unit::reserved_cfdp_message::MESSAGE_IDENTIFIER;
use crate::protocol_data_unit::reserved_cfdp_message::MessageContent;
use crate::protocol_data_unit::reserved_cfdp_message::MessageContentMut;
use crate::protocol_data_unit::reserved_cfdp_message::MessageType;
use crate::protocol_data_unit::reserved_cfdp_message::RESERVED_CFDP_MESSAGE_HEADER_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::RESERVED_CFDP_MESSAGE_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_response::ListingResponseCode;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_closure_request::PROXY_CLOSURE_REQUEST_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_response::PROXY_PUT_RESPONSE_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::PROXY_SEGMENTATION_CONTROL_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::RecordBoundaries;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_transmission_mode::PROXY_TRANSMISSION_MODE_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::ReportResponseCode;
use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_response::SuspensionIndicator;
use crate::protocol_data_unit::reserved_cfdp_message::reserved_cfdp_message::ReservedCfdpMessage;
use crate::protocol_data_unit::reserved_cfdp_message::reserved_cfdp_message_mut::ReservedCfdpMessageMut;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report::store_and_forward_overlay_report::StoreAndForwardOverlayReport;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportCode;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportDirection;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::STORE_AND_FORWARD_OVERLAY_REPORT_FIXED_FIELDS_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::TraceControlFlag;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::store_and_forward_overlay_request::StoreAndForwardOverlayRequest;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number::TransactionSequenceNumber;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::FAULT_HANDLER_OVERRIDE_LENGTH;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::FILESTORE_REQUEST_MAXIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::filestore_request::FilestoreRequest;
use crate::service::cfdp_service::FaultHandlerOverrideParameter;
use crate::service::cfdp_service::FilestoreRequestParameter;
use crate::service::cfdp_service::TransactionIdentifier;
use crate::service::cfdp_service::messages_to_user::MessagesToUser;

/// CCSDS 727.0-B-5 - B2.4.2 SFO Request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreAndForwardOverlayRequestParameter<'a> {
    pub trace_control_flag: TraceControlFlag,
    pub transmission_mode: TransmissionMode,
    pub segmentation_control: SegmentationControl,
    pub closure_request: ClosureRequested,
    pub prior_waypoints_count: u8,
    pub request_label: &'a [u8],
    pub source_entity_identifier: u64,
    pub destination_entity_identifier: u64,
    pub source_file_name: Option<&'a [u8]>,
    pub destination_file_name: Option<&'a [u8]>,
}

/// CCSDS 727.0-B-5 - B2.6.2 SFO Report
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreAndForwardOverlayReportParameter<'a> {
    pub request_label: &'a [u8],
    pub source_entity_identifier: u64,
    pub destination_entity_identifier: u64,
    pub reporting_entity_identifier: u64,
    pub prior_waypoints_count: u8,
    pub prior_waypoints_count_of_request: u8,
    pub report_code: ReportCode,
    pub condition_code: ConditionCode,
    pub direction: ReportDirection,
    pub delivery_code: DeliveryCode,
    pub file_status: FileStatus,
}

/// CCSDS 727.0-B-5 - 6.1 Reserved CFDP Message Format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserOperationMessage<'a> {
    OriginatingTransactionIdentifier(TransactionIdentifier),
    ProxyPutRequest {
        destination_entity_identifier: u64,
        source_file_name: Option<&'a [u8]>,
        destination_file_name: Option<&'a [u8]>,
    },
    ProxyMessageToUser(&'a [u8]),
    ProxyFilestoreRequest(FilestoreRequestParameter<'a>),
    ProxyFaultHandlerOverride(FaultHandlerOverrideParameter),
    ProxyTransmissionMode(TransmissionMode),
    ProxyFlowLabel(&'a [u8]),
    ProxySegmentationControl(SegmentationControl),
    ProxyClosureRequest(ClosureRequested),
    ProxyPutResponse {
        condition_code: ConditionCode,
        delivery_code: DeliveryCode,
        file_status: FileStatus,
    },
    ProxyFilestoreResponse(&'a [u8]),
    ProxyPutCancel,
    DirectoryListingRequest {
        directory_name: &'a [u8],
        directory_file_name: &'a [u8],
    },
    DirectoryListingResponse {
        listing_response_code: ListingResponseCode,
        directory_name: &'a [u8],
        directory_file_name: &'a [u8],
    },
    RemoteStatusReportRequest {
        transaction_identifier: TransactionIdentifier,
        report_file_name: &'a [u8],
    },
    RemoteStatusReportResponse {
        transaction_status: TransactionStatus,
        report_response_code: ReportResponseCode,
        transaction_identifier: TransactionIdentifier,
    },
    RemoteSuspendRequest(TransactionIdentifier),
    RemoteSuspendResponse {
        suspension_indicator: SuspensionIndicator,
        transaction_status: TransactionStatus,
        transaction_identifier: TransactionIdentifier,
    },
    RemoteResumeRequest(TransactionIdentifier),
    RemoteResumeResponse {
        suspension_indicator: SuspensionIndicator,
        transaction_status: TransactionStatus,
        transaction_identifier: TransactionIdentifier,
    },
    StoreAndForwardOverlayRequest(StoreAndForwardOverlayRequestParameter<'a>),
    StoreAndForwardOverlayMessageToUser(&'a [u8]),
    StoreAndForwardOverlayFlowLabel(&'a [u8]),
    StoreAndForwardOverlayFaultHandlerOverride(FaultHandlerOverrideParameter),
    StoreAndForwardOverlayFilestoreRequest(FilestoreRequestParameter<'a>),
    StoreAndForwardOverlayReport(StoreAndForwardOverlayReportParameter<'a>),
    StoreAndForwardOverlayFilestoreResponse(&'a [u8]),
}

impl<'a> UserOperationMessage<'a> {
    /// CCSDS 727.0-B-5 - 6.1 Reserved CFDP Message Format
    pub fn read(message_to_user: &'a [u8]) -> Option<Self> {
        let reserved_cfdp_message = match ReservedCfdpMessage::new(message_to_user) {
            Ok(reserved_cfdp_message) => reserved_cfdp_message,
            Err(_) => return None,
        };

        if reserved_cfdp_message.validate().is_err() {
            return None;
        }

        let message_content = match reserved_cfdp_message.message_content() {
            Ok(message_content) => message_content,
            Err(_) => return None,
        };

        match message_content {
            MessageContent::OriginatingTransactionIdentifier(originating_transaction_identifier) => transaction_identifier(originating_transaction_identifier.source_entity_identifier(), originating_transaction_identifier.transaction_sequence_number()).map(UserOperationMessage::OriginatingTransactionIdentifier),
            MessageContent::ProxyPutRequest(proxy_put_request) => match (proxy_put_request.destination_entity_identifier(), proxy_put_request.source_file_name(), proxy_put_request.destination_file_name()) {
                (Ok(destination_entity_identifier), Ok(source_file_name), Ok(destination_file_name)) => entity_identifier(&destination_entity_identifier).map(|destination_entity_identifier| UserOperationMessage::ProxyPutRequest {
                    destination_entity_identifier,
                    source_file_name: file_name(&source_file_name),
                    destination_file_name: file_name(&destination_file_name),
                }),
                _ => None,
            },
            MessageContent::ProxyMessageToUser(length_value_object) => Some(UserOperationMessage::ProxyMessageToUser(length_value_object.value())),
            MessageContent::ProxyFlowLabel(length_value_object) => Some(UserOperationMessage::ProxyFlowLabel(length_value_object.value())),
            MessageContent::ProxyFilestoreRequest(length_value_object) => filestore_request(&length_value_object).map(UserOperationMessage::ProxyFilestoreRequest),
            MessageContent::ProxyFilestoreResponse(length_value_object) => Some(UserOperationMessage::ProxyFilestoreResponse(length_value_object.value())),
            MessageContent::ProxyFaultHandlerOverride(fault_handler_override) => Some(UserOperationMessage::ProxyFaultHandlerOverride(FaultHandlerOverrideParameter {
                condition_code: fault_handler_override.condition_code(),
                handler_code: fault_handler_override.handler_code(),
            })),
            MessageContent::StoreAndForwardOverlayMessageToUser(length_value_object) => Some(UserOperationMessage::StoreAndForwardOverlayMessageToUser(length_value_object.value())),
            MessageContent::StoreAndForwardOverlayFlowLabel(length_value_object) => Some(UserOperationMessage::StoreAndForwardOverlayFlowLabel(length_value_object.value())),
            MessageContent::StoreAndForwardOverlayFilestoreRequest(length_value_object) => filestore_request(&length_value_object).map(UserOperationMessage::StoreAndForwardOverlayFilestoreRequest),
            MessageContent::StoreAndForwardOverlayFilestoreResponse(length_value_object) => Some(UserOperationMessage::StoreAndForwardOverlayFilestoreResponse(length_value_object.value())),
            MessageContent::StoreAndForwardOverlayFaultHandlerOverride(fault_handler_override) => Some(UserOperationMessage::StoreAndForwardOverlayFaultHandlerOverride(FaultHandlerOverrideParameter {
                condition_code: fault_handler_override.condition_code(),
                handler_code: fault_handler_override.handler_code(),
            })),
            MessageContent::ProxyTransmissionMode(proxy_transmission_mode) => Some(UserOperationMessage::ProxyTransmissionMode(proxy_transmission_mode.transmission_mode())),
            MessageContent::ProxySegmentationControl(proxy_segmentation_control) => Some(UserOperationMessage::ProxySegmentationControl(SegmentationControl::from(proxy_segmentation_control.segmentation_control()))),
            MessageContent::ProxyClosureRequest(proxy_closure_request) => Some(UserOperationMessage::ProxyClosureRequest(proxy_closure_request.closure_requested())),
            MessageContent::ProxyPutResponse(proxy_put_response) => Some(UserOperationMessage::ProxyPutResponse {
                condition_code: proxy_put_response.condition_code(),
                delivery_code: proxy_put_response.delivery_code(),
                file_status: proxy_put_response.file_status(),
            }),
            MessageContent::ProxyPutCancel => Some(UserOperationMessage::ProxyPutCancel),
            MessageContent::DirectoryListingRequest(directory_listing_request) => match (directory_listing_request.directory_name(), directory_listing_request.directory_file_name()) {
                (Ok(directory_name), Ok(directory_file_name)) => Some(UserOperationMessage::DirectoryListingRequest {
                    directory_name: directory_name.value(),
                    directory_file_name: directory_file_name.value(),
                }),
                _ => None,
            },
            MessageContent::DirectoryListingResponse(directory_listing_response) => match (directory_listing_response.directory_name(), directory_listing_response.directory_file_name()) {
                (Ok(directory_name), Ok(directory_file_name)) => Some(UserOperationMessage::DirectoryListingResponse {
                    listing_response_code: directory_listing_response.listing_response_code(),
                    directory_name: directory_name.value(),
                    directory_file_name: directory_file_name.value(),
                }),
                _ => None,
            },
            MessageContent::RemoteStatusReportRequest(remote_status_report_request) => match (transaction_identifier(remote_status_report_request.source_entity_identifier(), remote_status_report_request.transaction_sequence_number()), remote_status_report_request.report_file_name()) {
                (Some(transaction_identifier), Ok(report_file_name)) => Some(UserOperationMessage::RemoteStatusReportRequest {
                    transaction_identifier,
                    report_file_name: report_file_name.value(),
                }),
                _ => None,
            },
            MessageContent::RemoteStatusReportResponse(remote_status_report_response) => transaction_identifier(remote_status_report_response.source_entity_identifier(), remote_status_report_response.transaction_sequence_number()).map(|transaction_identifier| UserOperationMessage::RemoteStatusReportResponse {
                transaction_status: remote_status_report_response.transaction_status(),
                report_response_code: remote_status_report_response.report_response_code(),
                transaction_identifier,
            }),
            MessageContent::RemoteSuspendRequest(remote_suspend_request) => transaction_identifier(remote_suspend_request.source_entity_identifier(), remote_suspend_request.transaction_sequence_number()).map(UserOperationMessage::RemoteSuspendRequest),
            MessageContent::RemoteSuspendResponse(remote_suspend_response) => transaction_identifier(remote_suspend_response.source_entity_identifier(), remote_suspend_response.transaction_sequence_number()).map(|transaction_identifier| UserOperationMessage::RemoteSuspendResponse {
                suspension_indicator: remote_suspend_response.suspension_indicator(),
                transaction_status: remote_suspend_response.transaction_status(),
                transaction_identifier,
            }),
            MessageContent::RemoteResumeRequest(remote_resume_request) => transaction_identifier(remote_resume_request.source_entity_identifier(), remote_resume_request.transaction_sequence_number()).map(UserOperationMessage::RemoteResumeRequest),
            MessageContent::RemoteResumeResponse(remote_resume_response) => transaction_identifier(remote_resume_response.source_entity_identifier(), remote_resume_response.transaction_sequence_number()).map(|transaction_identifier| UserOperationMessage::RemoteResumeResponse {
                suspension_indicator: remote_resume_response.suspension_indicator(),
                transaction_status: remote_resume_response.transaction_status(),
                transaction_identifier,
            }),
            MessageContent::StoreAndForwardOverlayRequest(store_and_forward_overlay_request) => store_and_forward_overlay_request_parameter(&store_and_forward_overlay_request).map(UserOperationMessage::StoreAndForwardOverlayRequest),
            MessageContent::StoreAndForwardOverlayReport(store_and_forward_overlay_report) => store_and_forward_overlay_report_parameter(&store_and_forward_overlay_report).map(UserOperationMessage::StoreAndForwardOverlayReport),
        }
    }

    /// CCSDS 727.0-B-5 - 6.1 Reserved CFDP Message Format
    pub fn message_type(&self) -> MessageType {
        match self {
            UserOperationMessage::OriginatingTransactionIdentifier(_) => MessageType::OriginatingTransactionIdentifier,
            UserOperationMessage::RemoteSuspendRequest(_) => MessageType::RemoteSuspendRequest,
            UserOperationMessage::RemoteResumeRequest(_) => MessageType::RemoteResumeRequest,
            UserOperationMessage::RemoteStatusReportRequest { .. } => MessageType::RemoteStatusReportRequest,
            UserOperationMessage::RemoteStatusReportResponse { .. } => MessageType::RemoteStatusReportResponse,
            UserOperationMessage::RemoteSuspendResponse { .. } => MessageType::RemoteSuspendResponse,
            UserOperationMessage::RemoteResumeResponse { .. } => MessageType::RemoteResumeResponse,
            UserOperationMessage::ProxyPutRequest { .. } => MessageType::ProxyPutRequest,
            UserOperationMessage::ProxyMessageToUser(_) => MessageType::ProxyMessageToUser,
            UserOperationMessage::ProxyFlowLabel(_) => MessageType::ProxyFlowLabel,
            UserOperationMessage::ProxyFilestoreResponse(_) => MessageType::ProxyFilestoreResponse,
            UserOperationMessage::ProxyFilestoreRequest(_) => MessageType::ProxyFilestoreRequest,
            UserOperationMessage::ProxyFaultHandlerOverride(_) => MessageType::ProxyFaultHandlerOverride,
            UserOperationMessage::StoreAndForwardOverlayMessageToUser(_) => MessageType::StoreAndForwardOverlayMessageToUser,
            UserOperationMessage::StoreAndForwardOverlayFlowLabel(_) => MessageType::StoreAndForwardOverlayFlowLabel,
            UserOperationMessage::StoreAndForwardOverlayFilestoreResponse(_) => MessageType::StoreAndForwardOverlayFilestoreResponse,
            UserOperationMessage::StoreAndForwardOverlayFilestoreRequest(_) => MessageType::StoreAndForwardOverlayFilestoreRequest,
            UserOperationMessage::StoreAndForwardOverlayFaultHandlerOverride(_) => MessageType::StoreAndForwardOverlayFaultHandlerOverride,
            UserOperationMessage::ProxyTransmissionMode(_) => MessageType::ProxyTransmissionMode,
            UserOperationMessage::ProxySegmentationControl(_) => MessageType::ProxySegmentationControl,
            UserOperationMessage::ProxyClosureRequest(_) => MessageType::ProxyClosureRequest,
            UserOperationMessage::ProxyPutResponse { .. } => MessageType::ProxyPutResponse,
            UserOperationMessage::ProxyPutCancel => MessageType::ProxyPutCancel,
            UserOperationMessage::DirectoryListingRequest { .. } => MessageType::DirectoryListingRequest,
            UserOperationMessage::DirectoryListingResponse { .. } => MessageType::DirectoryListingResponse,
            UserOperationMessage::StoreAndForwardOverlayRequest(_) => MessageType::StoreAndForwardOverlayRequest,
            UserOperationMessage::StoreAndForwardOverlayReport(_) => MessageType::StoreAndForwardOverlayReport,
        }
    }

    fn content_length(&self) -> Result<usize, UserOperationError> {
        let content_length = match self {
            UserOperationMessage::OriginatingTransactionIdentifier(transaction_identifier) => transaction_identifier_length(transaction_identifier),
            UserOperationMessage::RemoteSuspendRequest(transaction_identifier) => transaction_identifier_length(transaction_identifier),
            UserOperationMessage::RemoteResumeRequest(transaction_identifier) => transaction_identifier_length(transaction_identifier),
            UserOperationMessage::RemoteStatusReportRequest { transaction_identifier, report_file_name } => transaction_identifier_length(transaction_identifier) + length_value_length(report_file_name),
            UserOperationMessage::RemoteStatusReportResponse { transaction_identifier, .. } => 1 + transaction_identifier_length(transaction_identifier),
            UserOperationMessage::RemoteSuspendResponse { transaction_identifier, .. } => 1 + transaction_identifier_length(transaction_identifier),
            UserOperationMessage::RemoteResumeResponse { transaction_identifier, .. } => 1 + transaction_identifier_length(transaction_identifier),
            UserOperationMessage::ProxyPutRequest { destination_entity_identifier, source_file_name, destination_file_name } => 1 + usize::from(minimum_length(*destination_entity_identifier)) + length_value_length(source_file_name.unwrap_or_default()) + length_value_length(destination_file_name.unwrap_or_default()),
            UserOperationMessage::ProxyMessageToUser(value) => length_value_length(value),
            UserOperationMessage::ProxyFlowLabel(value) => length_value_length(value),
            UserOperationMessage::ProxyFilestoreResponse(value) => length_value_length(value),
            UserOperationMessage::ProxyFilestoreRequest(filestore_request) => match filestore_request.write(&mut [0; FILESTORE_REQUEST_MAXIMUM_LENGTH]) {
                Ok(filestore_request) => length_value_length(filestore_request),
                Err(_) => return Err(UserOperationError::MessageTooLong),
            },
            UserOperationMessage::ProxyFaultHandlerOverride(_) => FAULT_HANDLER_OVERRIDE_LENGTH,
            UserOperationMessage::StoreAndForwardOverlayMessageToUser(value) => length_value_length(value),
            UserOperationMessage::StoreAndForwardOverlayFlowLabel(value) => length_value_length(value),
            UserOperationMessage::StoreAndForwardOverlayFilestoreResponse(value) => length_value_length(value),
            UserOperationMessage::StoreAndForwardOverlayFilestoreRequest(filestore_request) => match filestore_request.write(&mut [0; FILESTORE_REQUEST_MAXIMUM_LENGTH]) {
                Ok(filestore_request) => length_value_length(filestore_request),
                Err(_) => return Err(UserOperationError::MessageTooLong),
            },
            UserOperationMessage::StoreAndForwardOverlayFaultHandlerOverride(_) => FAULT_HANDLER_OVERRIDE_LENGTH,
            UserOperationMessage::ProxyTransmissionMode(_) => PROXY_TRANSMISSION_MODE_LENGTH,
            UserOperationMessage::ProxySegmentationControl(_) => PROXY_SEGMENTATION_CONTROL_LENGTH,
            UserOperationMessage::ProxyClosureRequest(_) => PROXY_CLOSURE_REQUEST_LENGTH,
            UserOperationMessage::ProxyPutResponse { .. } => PROXY_PUT_RESPONSE_LENGTH,
            UserOperationMessage::ProxyPutCancel => 0,
            UserOperationMessage::DirectoryListingRequest { directory_name, directory_file_name } => length_value_length(directory_name) + length_value_length(directory_file_name),
            UserOperationMessage::DirectoryListingResponse { directory_name, directory_file_name, .. } => 1 + length_value_length(directory_name) + length_value_length(directory_file_name),
            UserOperationMessage::StoreAndForwardOverlayRequest(parameter) => 2 + length_value_length(parameter.request_label) + 1 + usize::from(minimum_length(parameter.source_entity_identifier)) + 1 + usize::from(minimum_length(parameter.destination_entity_identifier)) + length_value_length(parameter.source_file_name.unwrap_or_default()) + length_value_length(parameter.destination_file_name.unwrap_or_default()),
            UserOperationMessage::StoreAndForwardOverlayReport(parameter) => length_value_length(parameter.request_label) + 1 + usize::from(minimum_length(parameter.source_entity_identifier)) + 1 + usize::from(minimum_length(parameter.destination_entity_identifier)) + 1 + usize::from(minimum_length(parameter.reporting_entity_identifier)) + STORE_AND_FORWARD_OVERLAY_REPORT_FIXED_FIELDS_LENGTH,
        };

        Ok(content_length)
    }

    /// CCSDS 727.0-B-5 - 6.1 Reserved CFDP Message Format
    pub fn write<'b>(&self, buffer: &'b mut [u8]) -> Result<&'b mut [u8], UserOperationError> {
        let content_length = match self.content_length() {
            Ok(content_length) => content_length,
            Err(user_operation_error) => return Err(user_operation_error),
        };

        let reserved_cfdp_message_length = RESERVED_CFDP_MESSAGE_HEADER_LENGTH + content_length;

        if reserved_cfdp_message_length > RESERVED_CFDP_MESSAGE_MAXIMUM_LENGTH {
            return Err(UserOperationError::MessageTooLong);
        }

        let reserved_cfdp_message_buffer = match buffer.get_mut(..reserved_cfdp_message_length) {
            Some(reserved_cfdp_message_buffer) => reserved_cfdp_message_buffer,
            None => return Err(UserOperationError::BufferTooSmall),
        };

        reserved_cfdp_message_buffer.fill(0);

        let mut reserved_cfdp_message = match ReservedCfdpMessageMut::new(reserved_cfdp_message_buffer) {
            Ok(reserved_cfdp_message) => reserved_cfdp_message,
            Err(_) => return Err(UserOperationError::MessageTooLong),
        };

        reserved_cfdp_message.set_message_identifier(MESSAGE_IDENTIFIER);
        reserved_cfdp_message.set_message_type(self.message_type());

        let message_content = match reserved_cfdp_message.message_content_mut() {
            Ok(message_content) => message_content,
            Err(_) => return Err(UserOperationError::MessageTooLong),
        };

        let written = match (message_content, self) {
            (MessageContentMut::OriginatingTransactionIdentifier(mut originating_transaction_identifier), UserOperationMessage::OriginatingTransactionIdentifier(transaction_identifier)) => {
                originating_transaction_identifier.set_length_of_entity_identifier(minimum_length(transaction_identifier.source_entity_identifier)).is_ok()
                    && originating_transaction_identifier.set_length_of_transaction_sequence_number(minimum_length(transaction_identifier.transaction_sequence_number)).is_ok()
                    && originating_transaction_identifier.source_entity_identifier_mut().is_ok_and(|mut source_entity_identifier| source_entity_identifier.set_value(transaction_identifier.source_entity_identifier).is_ok())
                    && originating_transaction_identifier.transaction_sequence_number_mut().is_ok_and(|mut transaction_sequence_number| transaction_sequence_number.set_value(transaction_identifier.transaction_sequence_number).is_ok())
            },
            (MessageContentMut::RemoteSuspendRequest(mut remote_suspend_request), UserOperationMessage::RemoteSuspendRequest(transaction_identifier)) => {
                remote_suspend_request.set_length_of_entity_identifier(minimum_length(transaction_identifier.source_entity_identifier)).is_ok()
                    && remote_suspend_request.set_length_of_transaction_sequence_number(minimum_length(transaction_identifier.transaction_sequence_number)).is_ok()
                    && remote_suspend_request.source_entity_identifier_mut().is_ok_and(|mut source_entity_identifier| source_entity_identifier.set_value(transaction_identifier.source_entity_identifier).is_ok())
                    && remote_suspend_request.transaction_sequence_number_mut().is_ok_and(|mut transaction_sequence_number| transaction_sequence_number.set_value(transaction_identifier.transaction_sequence_number).is_ok())
            },
            (MessageContentMut::RemoteResumeRequest(mut remote_resume_request), UserOperationMessage::RemoteResumeRequest(transaction_identifier)) => {
                remote_resume_request.set_length_of_entity_identifier(minimum_length(transaction_identifier.source_entity_identifier)).is_ok()
                    && remote_resume_request.set_length_of_transaction_sequence_number(minimum_length(transaction_identifier.transaction_sequence_number)).is_ok()
                    && remote_resume_request.source_entity_identifier_mut().is_ok_and(|mut source_entity_identifier| source_entity_identifier.set_value(transaction_identifier.source_entity_identifier).is_ok())
                    && remote_resume_request.transaction_sequence_number_mut().is_ok_and(|mut transaction_sequence_number| transaction_sequence_number.set_value(transaction_identifier.transaction_sequence_number).is_ok())
            },
            (MessageContentMut::RemoteStatusReportRequest(mut remote_status_report_request), UserOperationMessage::RemoteStatusReportRequest { transaction_identifier, report_file_name }) => {
                remote_status_report_request.set_length_of_entity_identifier(minimum_length(transaction_identifier.source_entity_identifier)).is_ok()
                    && remote_status_report_request.set_length_of_transaction_sequence_number(minimum_length(transaction_identifier.transaction_sequence_number)).is_ok()
                    && remote_status_report_request.source_entity_identifier_mut().is_ok_and(|mut source_entity_identifier| source_entity_identifier.set_value(transaction_identifier.source_entity_identifier).is_ok())
                    && remote_status_report_request.transaction_sequence_number_mut().is_ok_and(|mut transaction_sequence_number| transaction_sequence_number.set_value(transaction_identifier.transaction_sequence_number).is_ok())
                    && remote_status_report_request.set_report_file_name(report_file_name).is_ok()
            },
            (MessageContentMut::RemoteStatusReportResponse(mut remote_status_report_response), UserOperationMessage::RemoteStatusReportResponse { transaction_status, report_response_code, transaction_identifier }) => {
                remote_status_report_response.set_transaction_status(*transaction_status);
                remote_status_report_response.set_report_response_code(*report_response_code);

                remote_status_report_response.set_length_of_entity_identifier(minimum_length(transaction_identifier.source_entity_identifier)).is_ok()
                    && remote_status_report_response.set_length_of_transaction_sequence_number(minimum_length(transaction_identifier.transaction_sequence_number)).is_ok()
                    && remote_status_report_response.source_entity_identifier_mut().is_ok_and(|mut source_entity_identifier| source_entity_identifier.set_value(transaction_identifier.source_entity_identifier).is_ok())
                    && remote_status_report_response.transaction_sequence_number_mut().is_ok_and(|mut transaction_sequence_number| transaction_sequence_number.set_value(transaction_identifier.transaction_sequence_number).is_ok())
            },
            (MessageContentMut::RemoteSuspendResponse(mut remote_suspend_response), UserOperationMessage::RemoteSuspendResponse { suspension_indicator, transaction_status, transaction_identifier }) => {
                remote_suspend_response.set_suspension_indicator(*suspension_indicator);
                remote_suspend_response.set_transaction_status(*transaction_status);

                remote_suspend_response.set_length_of_entity_identifier(minimum_length(transaction_identifier.source_entity_identifier)).is_ok()
                    && remote_suspend_response.set_length_of_transaction_sequence_number(minimum_length(transaction_identifier.transaction_sequence_number)).is_ok()
                    && remote_suspend_response.source_entity_identifier_mut().is_ok_and(|mut source_entity_identifier| source_entity_identifier.set_value(transaction_identifier.source_entity_identifier).is_ok())
                    && remote_suspend_response.transaction_sequence_number_mut().is_ok_and(|mut transaction_sequence_number| transaction_sequence_number.set_value(transaction_identifier.transaction_sequence_number).is_ok())
            },
            (MessageContentMut::RemoteResumeResponse(mut remote_resume_response), UserOperationMessage::RemoteResumeResponse { suspension_indicator, transaction_status, transaction_identifier }) => {
                remote_resume_response.set_suspension_indicator(*suspension_indicator);
                remote_resume_response.set_transaction_status(*transaction_status);

                remote_resume_response.set_length_of_entity_identifier(minimum_length(transaction_identifier.source_entity_identifier)).is_ok()
                    && remote_resume_response.set_length_of_transaction_sequence_number(minimum_length(transaction_identifier.transaction_sequence_number)).is_ok()
                    && remote_resume_response.source_entity_identifier_mut().is_ok_and(|mut source_entity_identifier| source_entity_identifier.set_value(transaction_identifier.source_entity_identifier).is_ok())
                    && remote_resume_response.transaction_sequence_number_mut().is_ok_and(|mut transaction_sequence_number| transaction_sequence_number.set_value(transaction_identifier.transaction_sequence_number).is_ok())
            },
            (MessageContentMut::ProxyPutRequest(mut proxy_put_request), UserOperationMessage::ProxyPutRequest { destination_entity_identifier, source_file_name, destination_file_name }) => {
                proxy_put_request.set_destination_entity_identifier(entity_identifier_octets(*destination_entity_identifier, &mut [0; ENTITY_IDENTIFIER_MAXIMUM_LENGTH])).is_ok()
                    && proxy_put_request.set_source_file_name(source_file_name.unwrap_or_default()).is_ok()
                    && proxy_put_request.set_destination_file_name(destination_file_name.unwrap_or_default()).is_ok()
            },
            (MessageContentMut::ProxyMessageToUser(mut length_value_object), UserOperationMessage::ProxyMessageToUser(value)) => set_value(&mut length_value_object, value),
            (MessageContentMut::ProxyFlowLabel(mut length_value_object), UserOperationMessage::ProxyFlowLabel(value)) => set_value(&mut length_value_object, value),
            (MessageContentMut::ProxyFilestoreResponse(mut length_value_object), UserOperationMessage::ProxyFilestoreResponse(value)) => set_value(&mut length_value_object, value),
            (MessageContentMut::ProxyFilestoreRequest(mut length_value_object), UserOperationMessage::ProxyFilestoreRequest(filestore_request)) => match filestore_request.write(&mut [0; FILESTORE_REQUEST_MAXIMUM_LENGTH]) {
                Ok(filestore_request) => set_value(&mut length_value_object, filestore_request),
                Err(_) => false,
            },
            (MessageContentMut::ProxyFaultHandlerOverride(mut fault_handler_override), UserOperationMessage::ProxyFaultHandlerOverride(parameter)) => {
                fault_handler_override.set_condition_code(parameter.condition_code);
                fault_handler_override.set_handler_code(parameter.handler_code);

                true
            },
            (MessageContentMut::StoreAndForwardOverlayMessageToUser(mut length_value_object), UserOperationMessage::StoreAndForwardOverlayMessageToUser(value)) => set_value(&mut length_value_object, value),
            (MessageContentMut::StoreAndForwardOverlayFlowLabel(mut length_value_object), UserOperationMessage::StoreAndForwardOverlayFlowLabel(value)) => set_value(&mut length_value_object, value),
            (MessageContentMut::StoreAndForwardOverlayFilestoreResponse(mut length_value_object), UserOperationMessage::StoreAndForwardOverlayFilestoreResponse(value)) => set_value(&mut length_value_object, value),
            (MessageContentMut::StoreAndForwardOverlayFilestoreRequest(mut length_value_object), UserOperationMessage::StoreAndForwardOverlayFilestoreRequest(filestore_request)) => match filestore_request.write(&mut [0; FILESTORE_REQUEST_MAXIMUM_LENGTH]) {
                Ok(filestore_request) => set_value(&mut length_value_object, filestore_request),
                Err(_) => false,
            },
            (MessageContentMut::StoreAndForwardOverlayFaultHandlerOverride(mut fault_handler_override), UserOperationMessage::StoreAndForwardOverlayFaultHandlerOverride(parameter)) => {
                fault_handler_override.set_condition_code(parameter.condition_code);
                fault_handler_override.set_handler_code(parameter.handler_code);

                true
            },
            (MessageContentMut::ProxyTransmissionMode(mut proxy_transmission_mode), UserOperationMessage::ProxyTransmissionMode(transmission_mode)) => {
                proxy_transmission_mode.set_transmission_mode(*transmission_mode);

                true
            },
            (MessageContentMut::ProxySegmentationControl(mut proxy_segmentation_control), UserOperationMessage::ProxySegmentationControl(segmentation_control)) => {
                proxy_segmentation_control.set_segmentation_control(RecordBoundaries::from(*segmentation_control));

                true
            },
            (MessageContentMut::ProxyClosureRequest(mut proxy_closure_request), UserOperationMessage::ProxyClosureRequest(closure_requested)) => {
                proxy_closure_request.set_closure_requested(*closure_requested);

                true
            },
            (MessageContentMut::ProxyPutResponse(mut proxy_put_response), UserOperationMessage::ProxyPutResponse { condition_code, delivery_code, file_status }) => {
                proxy_put_response.set_condition_code(*condition_code);
                proxy_put_response.set_delivery_code(*delivery_code);
                proxy_put_response.set_file_status(*file_status);

                true
            },
            (MessageContentMut::ProxyPutCancel, UserOperationMessage::ProxyPutCancel) => true,
            (MessageContentMut::DirectoryListingRequest(mut directory_listing_request), UserOperationMessage::DirectoryListingRequest { directory_name, directory_file_name }) => {
                directory_listing_request.set_directory_name(directory_name).is_ok()
                    && directory_listing_request.set_directory_file_name(directory_file_name).is_ok()
            },
            (MessageContentMut::DirectoryListingResponse(mut directory_listing_response), UserOperationMessage::DirectoryListingResponse { listing_response_code, directory_name, directory_file_name }) => {
                directory_listing_response.set_listing_response_code(*listing_response_code);

                directory_listing_response.set_directory_name(directory_name).is_ok()
                    && directory_listing_response.set_directory_file_name(directory_file_name).is_ok()
            },
            (MessageContentMut::StoreAndForwardOverlayRequest(mut store_and_forward_overlay_request), UserOperationMessage::StoreAndForwardOverlayRequest(parameter)) => {
                store_and_forward_overlay_request.set_trace_control_flag(parameter.trace_control_flag);
                store_and_forward_overlay_request.set_transmission_mode(parameter.transmission_mode);
                store_and_forward_overlay_request.set_segmentation_control(parameter.segmentation_control);
                store_and_forward_overlay_request.set_closure_request(parameter.closure_request);
                store_and_forward_overlay_request.set_prior_waypoints_count(parameter.prior_waypoints_count);

                store_and_forward_overlay_request.set_request_label(parameter.request_label).is_ok()
                    && store_and_forward_overlay_request.set_source_entity_identifier(entity_identifier_octets(parameter.source_entity_identifier, &mut [0; ENTITY_IDENTIFIER_MAXIMUM_LENGTH])).is_ok()
                    && store_and_forward_overlay_request.set_destination_entity_identifier(entity_identifier_octets(parameter.destination_entity_identifier, &mut [0; ENTITY_IDENTIFIER_MAXIMUM_LENGTH])).is_ok()
                    && store_and_forward_overlay_request.set_source_file_name(parameter.source_file_name.unwrap_or_default()).is_ok()
                    && store_and_forward_overlay_request.set_destination_file_name(parameter.destination_file_name.unwrap_or_default()).is_ok()
            },
            (MessageContentMut::StoreAndForwardOverlayReport(mut store_and_forward_overlay_report), UserOperationMessage::StoreAndForwardOverlayReport(parameter)) => {
                let written = store_and_forward_overlay_report.set_request_label(parameter.request_label).is_ok()
                    && store_and_forward_overlay_report.set_source_entity_identifier(entity_identifier_octets(parameter.source_entity_identifier, &mut [0; ENTITY_IDENTIFIER_MAXIMUM_LENGTH])).is_ok()
                    && store_and_forward_overlay_report.set_destination_entity_identifier(entity_identifier_octets(parameter.destination_entity_identifier, &mut [0; ENTITY_IDENTIFIER_MAXIMUM_LENGTH])).is_ok()
                    && store_and_forward_overlay_report.set_reporting_entity_identifier(entity_identifier_octets(parameter.reporting_entity_identifier, &mut [0; ENTITY_IDENTIFIER_MAXIMUM_LENGTH])).is_ok();

                match store_and_forward_overlay_report.fixed_fields_mut() {
                    Ok(mut fixed_fields) => {
                        fixed_fields.set_prior_waypoints_count(parameter.prior_waypoints_count);
                        fixed_fields.set_prior_waypoints_count_of_request(parameter.prior_waypoints_count_of_request);
                        fixed_fields.set_report_code(parameter.report_code);
                        fixed_fields.set_condition_code(parameter.condition_code);
                        fixed_fields.set_direction(parameter.direction);
                        fixed_fields.set_delivery_code(parameter.delivery_code);
                        fixed_fields.set_file_status(parameter.file_status);

                        written
                    },
                    Err(_) => false,
                }
            },
            _ => false,
        };

        if written { Ok(reserved_cfdp_message.into_buffer_mut()) } else { Err(UserOperationError::MessageTooLong) }
    }
}

/// CCSDS 727.0-B-5 - 6.1 Reserved CFDP Message Format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserOperationMessages<'a> {
    messages_to_user: MessagesToUser<'a>,
}

impl<'a> UserOperationMessages<'a> {
    /// CCSDS 727.0-B-5 - 6.1 Reserved CFDP Message Format
    pub fn new(messages_to_user: MessagesToUser<'a>) -> Self {
        Self { messages_to_user }
    }
}

impl<'a> Iterator for UserOperationMessages<'a> {
    type Item = UserOperationMessage<'a>;

    /// CCSDS 727.0-B-5 - 6.1 Reserved CFDP Message Format
    fn next(&mut self) -> Option<Self::Item> {
        self.messages_to_user.by_ref().find_map(UserOperationMessage::read)
    }
}

fn length_value_length(value: &[u8]) -> usize {
    LENGTH_VALUE_OBJECT_MINIMUM_LENGTH + value.len()
}

fn transaction_identifier_length(transaction_identifier: &TransactionIdentifier) -> usize {
    1 + usize::from(minimum_length(transaction_identifier.source_entity_identifier)) + usize::from(minimum_length(transaction_identifier.transaction_sequence_number))
}

fn entity_identifier_octets(entity_identifier: u64, octets: &mut [u8; ENTITY_IDENTIFIER_MAXIMUM_LENGTH]) -> &[u8] {
    *octets = entity_identifier.to_be_bytes();

    let entity_identifier_start = octets.len() - usize::from(minimum_length(entity_identifier));

    &octets[entity_identifier_start..]
}

fn set_value(length_value_object: &mut LengthValueObjectMut<'_>, value: &[u8]) -> bool {
    let length = match u8::try_from(value.len()) {
        Ok(length) => length,
        Err(_) => return false,
    };

    length_value_object.set_length(length);

    let value_buffer = length_value_object.value_mut();

    if value_buffer.len() != value.len() {
        return false;
    }

    value_buffer.copy_from_slice(value);

    true
}

fn entity_identifier(length_value_object: &LengthValueObject<'_>) -> Option<u64> {
    match EntityIdentifier::new(length_value_object.value()) {
        Ok(entity_identifier) => Some(entity_identifier.value()),
        Err(_) => None,
    }
}

fn file_name<'a>(length_value_object: &LengthValueObject<'a>) -> Option<&'a [u8]> {
    if length_value_object.value().is_empty() { None } else { Some(length_value_object.value()) }
}

fn filestore_request<'a>(length_value_object: &LengthValueObject<'a>) -> Option<FilestoreRequestParameter<'a>> {
    match FilestoreRequest::new(length_value_object.value()) {
        Ok(filestore_request) => FilestoreRequestParameter::read(&filestore_request).ok(),
        Err(_) => None,
    }
}

fn transaction_identifier<EntityError, SequenceError>(source_entity_identifier: Result<EntityIdentifier<'_>, EntityError>, transaction_sequence_number: Result<TransactionSequenceNumber<'_>, SequenceError>) -> Option<TransactionIdentifier> {
    match (source_entity_identifier, transaction_sequence_number) {
        (Ok(source_entity_identifier), Ok(transaction_sequence_number)) => Some(TransactionIdentifier::new(source_entity_identifier.value(), transaction_sequence_number.value())),
        _ => None,
    }
}

fn store_and_forward_overlay_request_parameter<'a>(request: &StoreAndForwardOverlayRequest<'a>) -> Option<StoreAndForwardOverlayRequestParameter<'a>> {
    let (request_label, source_file_name, destination_file_name) = match (request.request_label(), request.source_file_name(), request.destination_file_name()) {
        (Ok(request_label), Ok(source_file_name), Ok(destination_file_name)) => (request_label, source_file_name, destination_file_name),
        _ => return None,
    };

    let (source_entity_identifier, destination_entity_identifier) = match (request.source_entity_identifier(), request.destination_entity_identifier()) {
        (Ok(source_entity_identifier), Ok(destination_entity_identifier)) => (entity_identifier(&source_entity_identifier), entity_identifier(&destination_entity_identifier)),
        _ => return None,
    };

    match (source_entity_identifier, destination_entity_identifier) {
        (Some(source_entity_identifier), Some(destination_entity_identifier)) => Some(StoreAndForwardOverlayRequestParameter {
            trace_control_flag: request.trace_control_flag(),
            transmission_mode: request.transmission_mode(),
            segmentation_control: request.segmentation_control(),
            closure_request: request.closure_request(),
            prior_waypoints_count: request.prior_waypoints_count(),
            request_label: request_label.value(),
            source_entity_identifier,
            destination_entity_identifier,
            source_file_name: file_name(&source_file_name),
            destination_file_name: file_name(&destination_file_name),
        }),
        _ => None,
    }
}

fn store_and_forward_overlay_report_parameter<'a>(report: &StoreAndForwardOverlayReport<'a>) -> Option<StoreAndForwardOverlayReportParameter<'a>> {
    let (request_label, fixed_fields) = match (report.request_label(), report.fixed_fields()) {
        (Ok(request_label), Ok(fixed_fields)) => (request_label, fixed_fields),
        _ => return None,
    };

    let entity_identifiers = match (report.source_entity_identifier(), report.destination_entity_identifier(), report.reporting_entity_identifier()) {
        (Ok(source_entity_identifier), Ok(destination_entity_identifier), Ok(reporting_entity_identifier)) => (
            entity_identifier(&source_entity_identifier),
            entity_identifier(&destination_entity_identifier),
            entity_identifier(&reporting_entity_identifier),
        ),
        _ => return None,
    };

    match (entity_identifiers, fixed_fields.report_code()) {
        ((Some(source_entity_identifier), Some(destination_entity_identifier), Some(reporting_entity_identifier)), Ok(report_code)) => Some(StoreAndForwardOverlayReportParameter {
            request_label: request_label.value(),
            source_entity_identifier,
            destination_entity_identifier,
            reporting_entity_identifier,
            prior_waypoints_count: fixed_fields.prior_waypoints_count(),
            prior_waypoints_count_of_request: fixed_fields.prior_waypoints_count_of_request(),
            report_code,
            condition_code: fixed_fields.condition_code(),
            direction: fixed_fields.direction(),
            delivery_code: fixed_fields.delivery_code(),
            file_status: fixed_fields.file_status(),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod test {
    use crate::function::user_operation::UserOperationError;
    use crate::function::user_operation::user_operation_message::StoreAndForwardOverlayReportParameter;
    use crate::function::user_operation::user_operation_message::StoreAndForwardOverlayRequestParameter;
    use crate::function::user_operation::user_operation_message::UserOperationMessage;
    use crate::function::user_operation::user_operation_message::UserOperationMessages;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_response::ListingResponseCode;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::ReportResponseCode;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_response::SuspensionIndicator;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportCode;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportDirection;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::TraceControlFlag;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
    use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;
    use crate::service::cfdp_service::FaultHandlerOverrideParameter;
    use crate::service::cfdp_service::FilestoreRequestParameter;
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::messages_to_user::MessagesToUser;

    const TRANSACTION_IDENTIFIER: TransactionIdentifier = TransactionIdentifier {
        source_entity_identifier: 0x0102,
        transaction_sequence_number: 0x03_0405,
    };
    const FILESTORE_REQUEST: FilestoreRequestParameter<'static> = FilestoreRequestParameter {
        action_code: ActionCode::RenameFile,
        first_file_name: b"a",
        second_file_name: Some(b"bc"),
    };
    const FAULT_HANDLER_OVERRIDE: FaultHandlerOverrideParameter = FaultHandlerOverrideParameter {
        condition_code: ConditionCode::NakLimitReached,
        handler_code: HandlerCode::AbandonTransaction,
    };
    const REQUEST: StoreAndForwardOverlayRequestParameter<'static> = StoreAndForwardOverlayRequestParameter {
        trace_control_flag: TraceControlFlag::TraceTowardSourceOnly,
        transmission_mode: TransmissionMode::Unacknowledged,
        segmentation_control: SegmentationControl::RecordBoundariesPreserved,
        closure_request: ClosureRequested::Requested,
        prior_waypoints_count: 3,
        request_label: b"label",
        source_entity_identifier: 1,
        destination_entity_identifier: 0x0203,
        source_file_name: Some(b"source"),
        destination_file_name: None,
    };
    const REPORT: StoreAndForwardOverlayReportParameter<'static> = StoreAndForwardOverlayReportParameter {
        request_label: b"label",
        source_entity_identifier: 1,
        destination_entity_identifier: 0x0203,
        reporting_entity_identifier: 4,
        prior_waypoints_count: 5,
        prior_waypoints_count_of_request: 6,
        report_code: ReportCode::RelayTransactionFailed,
        condition_code: ConditionCode::InactivityDetected,
        direction: ReportDirection::TowardDestination,
        delivery_code: DeliveryCode::DataIncomplete,
        file_status: FileStatus::Unreported,
    };

    fn messages() -> [UserOperationMessage<'static>; 27] {
        [
            UserOperationMessage::OriginatingTransactionIdentifier(TRANSACTION_IDENTIFIER),
            UserOperationMessage::ProxyPutRequest {
                destination_entity_identifier: 0x0102,
                source_file_name: Some(b"source"),
                destination_file_name: None,
            },
            UserOperationMessage::ProxyMessageToUser(b"message"),
            UserOperationMessage::ProxyFilestoreRequest(FILESTORE_REQUEST),
            UserOperationMessage::ProxyFaultHandlerOverride(FAULT_HANDLER_OVERRIDE),
            UserOperationMessage::ProxyTransmissionMode(TransmissionMode::Unacknowledged),
            UserOperationMessage::ProxyFlowLabel(b"flow"),
            UserOperationMessage::ProxySegmentationControl(SegmentationControl::RecordBoundariesPreserved),
            UserOperationMessage::ProxyClosureRequest(ClosureRequested::Requested),
            UserOperationMessage::ProxyPutResponse {
                condition_code: ConditionCode::NakLimitReached,
                delivery_code: DeliveryCode::DataIncomplete,
                file_status: FileStatus::Unreported,
            },
            UserOperationMessage::ProxyFilestoreResponse(&[0x00, 1, 0x61, 0]),
            UserOperationMessage::ProxyPutCancel,
            UserOperationMessage::DirectoryListingRequest {
                directory_name: b"directory",
                directory_file_name: b"file",
            },
            UserOperationMessage::DirectoryListingResponse {
                listing_response_code: ListingResponseCode::Unsuccessful,
                directory_name: b"directory",
                directory_file_name: b"file",
            },
            UserOperationMessage::RemoteStatusReportRequest {
                transaction_identifier: TRANSACTION_IDENTIFIER,
                report_file_name: b"file",
            },
            UserOperationMessage::RemoteStatusReportResponse {
                transaction_status: TransactionStatus::Terminated,
                report_response_code: ReportResponseCode::Successful,
                transaction_identifier: TRANSACTION_IDENTIFIER,
            },
            UserOperationMessage::RemoteSuspendRequest(TRANSACTION_IDENTIFIER),
            UserOperationMessage::RemoteSuspendResponse {
                suspension_indicator: SuspensionIndicator::Suspended,
                transaction_status: TransactionStatus::Active,
                transaction_identifier: TRANSACTION_IDENTIFIER,
            },
            UserOperationMessage::RemoteResumeRequest(TRANSACTION_IDENTIFIER),
            UserOperationMessage::RemoteResumeResponse {
                suspension_indicator: SuspensionIndicator::NotSuspended,
                transaction_status: TransactionStatus::Unrecognized,
                transaction_identifier: TRANSACTION_IDENTIFIER,
            },
            UserOperationMessage::StoreAndForwardOverlayRequest(REQUEST),
            UserOperationMessage::StoreAndForwardOverlayMessageToUser(b"message"),
            UserOperationMessage::StoreAndForwardOverlayFlowLabel(b"flow"),
            UserOperationMessage::StoreAndForwardOverlayFaultHandlerOverride(FAULT_HANDLER_OVERRIDE),
            UserOperationMessage::StoreAndForwardOverlayFilestoreRequest(FILESTORE_REQUEST),
            UserOperationMessage::StoreAndForwardOverlayReport(REPORT),
            UserOperationMessage::StoreAndForwardOverlayFilestoreResponse(&[0x00, 1, 0x61, 0]),
        ]
    }

    #[test]
    fn reads_every_message_written() {
        for user_operation_message in messages() {
            let mut buffer = [0xFFu8; 64];

            let length = user_operation_message.write(&mut buffer).unwrap().len();

            assert_eq!(buffer[4], u8::from(user_operation_message.message_type()));
            assert_eq!(UserOperationMessage::read(&buffer[..length]), Some(user_operation_message));
            assert_eq!(user_operation_message.write(&mut buffer[..length - 1]), Err(UserOperationError::BufferTooSmall));
        }
    }

    #[test]
    fn writes_record_boundaries_as_printed() {
        let mut buffer = [0u8; 8];

        assert_eq!(UserOperationMessage::ProxySegmentationControl(SegmentationControl::RecordBoundariesPreserved).write(&mut buffer).unwrap(), &[0x63, 0x66, 0x64, 0x70, 6, 0]);
        assert_eq!(UserOperationMessage::ProxySegmentationControl(SegmentationControl::RecordBoundariesNotPreserved).write(&mut buffer).unwrap(), &[0x63, 0x66, 0x64, 0x70, 6, 1]);
    }

    #[test]
    fn rejects_messages_that_do_not_fit() {
        let mut buffer = [0u8; 512];

        assert!(UserOperationMessage::ProxyMessageToUser(&[0; 249]).write(&mut buffer).is_ok());
        assert_eq!(UserOperationMessage::ProxyMessageToUser(&[0; 250]).write(&mut buffer), Err(UserOperationError::MessageTooLong));
        assert_eq!(
            UserOperationMessage::ProxyFilestoreRequest(FilestoreRequestParameter {
                action_code: ActionCode::CreateFile,
                first_file_name: &[0; 300],
                second_file_name: None,
            })
            .write(&mut buffer),
            Err(UserOperationError::MessageTooLong)
        );
    }

    #[test]
    fn ignores_other_messages_to_user() {
        assert_eq!(UserOperationMessage::read(b"cfd"), None);
        assert_eq!(UserOperationMessage::read(b"other message"), None);
        assert_eq!(UserOperationMessage::read(&[0x63, 0x66, 0x64, 0x70, 0x09, 1]), None);

        let options = [2, 1, 7, 2, 5, 0x63, 0x66, 0x64, 0x70, 0x09];

        assert!(UserOperationMessages::new(MessagesToUser::new(&options)).eq([UserOperationMessage::ProxyPutCancel]));
    }
}
