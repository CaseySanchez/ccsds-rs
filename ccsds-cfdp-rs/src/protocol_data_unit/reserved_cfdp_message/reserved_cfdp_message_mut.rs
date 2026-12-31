pub use crate::protocol_data_unit::reserved_cfdp_message::ReservedCfdpMessageError;

use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::length_value_object::length_value_object_mut::LengthValueObjectMut;
use crate::protocol_data_unit::reserved_cfdp_message::MESSAGE_IDENTIFIER;
use crate::protocol_data_unit::reserved_cfdp_message::MessageContent;
use crate::protocol_data_unit::reserved_cfdp_message::MessageContentMut;
use crate::protocol_data_unit::reserved_cfdp_message::MessageType;
use crate::protocol_data_unit::reserved_cfdp_message::RESERVED_CFDP_MESSAGE_HEADER_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::RESERVED_CFDP_MESSAGE_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_request::directory_listing_request::DirectoryListingRequest;
use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_request::directory_listing_request_mut::DirectoryListingRequestMut;
use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_response::directory_listing_response::DirectoryListingResponse;
use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_response::directory_listing_response_mut::DirectoryListingResponseMut;
use crate::protocol_data_unit::reserved_cfdp_message::originating_transaction_identifier::originating_transaction_identifier::OriginatingTransactionIdentifier;
use crate::protocol_data_unit::reserved_cfdp_message::originating_transaction_identifier::originating_transaction_identifier_mut::OriginatingTransactionIdentifierMut;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_closure_request::proxy_closure_request::ProxyClosureRequest;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_closure_request::proxy_closure_request_mut::ProxyClosureRequestMut;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_request::proxy_put_request::ProxyPutRequest;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_request::proxy_put_request_mut::ProxyPutRequestMut;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_response::proxy_put_response::ProxyPutResponse;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_response::proxy_put_response_mut::ProxyPutResponseMut;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::proxy_segmentation_control::ProxySegmentationControl;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::proxy_segmentation_control_mut::ProxySegmentationControlMut;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_transmission_mode::proxy_transmission_mode::ProxyTransmissionMode;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_transmission_mode::proxy_transmission_mode_mut::ProxyTransmissionModeMut;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_request::remote_resume_request::RemoteResumeRequest;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_request::remote_resume_request_mut::RemoteResumeRequestMut;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_response::remote_resume_response::RemoteResumeResponse;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_response::remote_resume_response_mut::RemoteResumeResponseMut;
use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_request::remote_status_report_request::RemoteStatusReportRequest;
use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_request::remote_status_report_request_mut::RemoteStatusReportRequestMut;
use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::remote_status_report_response::RemoteStatusReportResponse;
use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::remote_status_report_response_mut::RemoteStatusReportResponseMut;
use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_request::remote_suspend_request::RemoteSuspendRequest;
use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_request::remote_suspend_request_mut::RemoteSuspendRequestMut;
use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_response::remote_suspend_response::RemoteSuspendResponse;
use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_response::remote_suspend_response_mut::RemoteSuspendResponseMut;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report::store_and_forward_overlay_report::StoreAndForwardOverlayReport;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report::store_and_forward_overlay_report_mut::StoreAndForwardOverlayReportMut;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::store_and_forward_overlay_request::StoreAndForwardOverlayRequest;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::store_and_forward_overlay_request_mut::StoreAndForwardOverlayRequestMut;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::fault_handler_override::FaultHandlerOverride;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::fault_handler_override_mut::FaultHandlerOverrideMut;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::filestore_request::FilestoreRequest;
use crate::protocol_data_unit::type_length_value_parameter::filestore_response::filestore_response::FilestoreResponse;

/// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
pub struct ReservedCfdpMessageMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> ReservedCfdpMessageMut<'a> {
    /// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, ReservedCfdpMessageError> {
        if buffer.len() < RESERVED_CFDP_MESSAGE_HEADER_LENGTH || buffer.len() > RESERVED_CFDP_MESSAGE_MAXIMUM_LENGTH {
            return Err(ReservedCfdpMessageError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
    pub fn validate(&self) -> Result<(), ReservedCfdpMessageError> {
        if self.message_identifier() != MESSAGE_IDENTIFIER {
            return Err(ReservedCfdpMessageError::InvalidMessageIdentifier);
        }

        let message_content = match self.message_content() {
            Ok(message_content) => message_content,
            Err(reserved_cfdp_message_error) => return Err(reserved_cfdp_message_error),
        };

        let valid = match message_content {
            MessageContent::ProxyPutRequest(proxy_put_request) => proxy_put_request.validate().is_ok(),
            MessageContent::ProxyMessageToUser(length_value_object) => length_value_object.validate().is_ok(),
            MessageContent::ProxyFilestoreRequest(length_value_object) => length_value_object.validate().is_ok() && FilestoreRequest::new(length_value_object.value()).is_ok_and(|filestore_request| filestore_request.validate().is_ok()),
            MessageContent::ProxyFaultHandlerOverride(fault_handler_override) => fault_handler_override.validate().is_ok(),
            MessageContent::ProxyTransmissionMode(proxy_transmission_mode) => proxy_transmission_mode.validate().is_ok(),
            MessageContent::ProxyFlowLabel(length_value_object) => length_value_object.validate().is_ok(),
            MessageContent::ProxySegmentationControl(proxy_segmentation_control) => proxy_segmentation_control.validate().is_ok(),
            MessageContent::ProxyPutResponse(proxy_put_response) => proxy_put_response.validate().is_ok(),
            MessageContent::ProxyFilestoreResponse(length_value_object) => length_value_object.validate().is_ok() && FilestoreResponse::new(length_value_object.value()).is_ok_and(|filestore_response| filestore_response.validate().is_ok()),
            MessageContent::ProxyPutCancel => true,
            MessageContent::OriginatingTransactionIdentifier(originating_transaction_identifier) => originating_transaction_identifier.validate().is_ok(),
            MessageContent::ProxyClosureRequest(proxy_closure_request) => proxy_closure_request.validate().is_ok(),
            MessageContent::DirectoryListingRequest(directory_listing_request) => directory_listing_request.validate().is_ok(),
            MessageContent::DirectoryListingResponse(directory_listing_response) => directory_listing_response.validate().is_ok(),
            MessageContent::RemoteStatusReportRequest(remote_status_report_request) => remote_status_report_request.validate().is_ok(),
            MessageContent::RemoteStatusReportResponse(remote_status_report_response) => remote_status_report_response.validate().is_ok(),
            MessageContent::RemoteSuspendRequest(remote_suspend_request) => remote_suspend_request.validate().is_ok(),
            MessageContent::RemoteSuspendResponse(remote_suspend_response) => remote_suspend_response.validate().is_ok(),
            MessageContent::RemoteResumeRequest(remote_resume_request) => remote_resume_request.validate().is_ok(),
            MessageContent::RemoteResumeResponse(remote_resume_response) => remote_resume_response.validate().is_ok(),
            MessageContent::StoreAndForwardOverlayRequest(store_and_forward_overlay_request) => store_and_forward_overlay_request.validate().is_ok(),
            MessageContent::StoreAndForwardOverlayMessageToUser(length_value_object) => length_value_object.validate().is_ok(),
            MessageContent::StoreAndForwardOverlayFlowLabel(length_value_object) => length_value_object.validate().is_ok(),
            MessageContent::StoreAndForwardOverlayFaultHandlerOverride(fault_handler_override) => fault_handler_override.validate().is_ok(),
            MessageContent::StoreAndForwardOverlayFilestoreRequest(length_value_object) => length_value_object.validate().is_ok() && FilestoreRequest::new(length_value_object.value()).is_ok_and(|filestore_request| filestore_request.validate().is_ok()),
            MessageContent::StoreAndForwardOverlayReport(store_and_forward_overlay_report) => store_and_forward_overlay_report.validate().is_ok(),
            MessageContent::StoreAndForwardOverlayFilestoreResponse(length_value_object) => length_value_object.validate().is_ok() && FilestoreResponse::new(length_value_object.value()).is_ok_and(|filestore_response| filestore_response.validate().is_ok()),
        };

        if valid { Ok(()) } else { Err(ReservedCfdpMessageError::InvalidMessageContent) }
    }

    /// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
    pub fn message_identifier(&self) -> u32 {
        let mut message_identifier = 0u32;

        message_identifier |= (self.buffer[0] as u32) << 24;
        message_identifier |= (self.buffer[1] as u32) << 16;
        message_identifier |= (self.buffer[2] as u32) << 8;
        message_identifier |= self.buffer[3] as u32;

        message_identifier
    }

    /// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
    pub fn set_message_identifier(&mut self, message_identifier: u32) {
        self.buffer[0] = (message_identifier >> 24) as u8;
        self.buffer[1] = (message_identifier >> 16) as u8;
        self.buffer[2] = (message_identifier >> 8) as u8;
        self.buffer[3] = message_identifier as u8;
    }

    /// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
    pub fn message_type(&self) -> Result<MessageType, ReservedCfdpMessageError> {
        let mut message_type = 0u8;

        message_type |= self.buffer[4];

        match MessageType::try_from(message_type) {
            Ok(message_type) => Ok(message_type),
            Err(_) => Err(ReservedCfdpMessageError::InvalidMessageType),
        }
    }

    /// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
    pub fn set_message_type(&mut self, message_type: MessageType) {
        self.buffer[4] = u8::from(message_type);
    }

    /// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
    pub fn message_content(&self) -> Result<MessageContent<'_>, ReservedCfdpMessageError> {
        let message_type = match self.message_type() {
            Ok(message_type) => message_type,
            Err(reserved_cfdp_message_error) => return Err(reserved_cfdp_message_error),
        };

        let message_content = &self.buffer[RESERVED_CFDP_MESSAGE_HEADER_LENGTH..];

        match message_type {
            MessageType::ProxyPutRequest => match ProxyPutRequest::new(message_content) {
                Ok(proxy_put_request) => Ok(MessageContent::ProxyPutRequest(proxy_put_request)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyMessageToUser => match LengthValueObject::new(message_content) {
                Ok(length_value_object) => Ok(MessageContent::ProxyMessageToUser(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyFilestoreRequest => match LengthValueObject::new(message_content) {
                Ok(length_value_object) => Ok(MessageContent::ProxyFilestoreRequest(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyFaultHandlerOverride => match FaultHandlerOverride::new(message_content) {
                Ok(fault_handler_override) => Ok(MessageContent::ProxyFaultHandlerOverride(fault_handler_override)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyTransmissionMode => match ProxyTransmissionMode::new(message_content) {
                Ok(proxy_transmission_mode) => Ok(MessageContent::ProxyTransmissionMode(proxy_transmission_mode)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyFlowLabel => match LengthValueObject::new(message_content) {
                Ok(length_value_object) => Ok(MessageContent::ProxyFlowLabel(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxySegmentationControl => match ProxySegmentationControl::new(message_content) {
                Ok(proxy_segmentation_control) => Ok(MessageContent::ProxySegmentationControl(proxy_segmentation_control)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyPutResponse => match ProxyPutResponse::new(message_content) {
                Ok(proxy_put_response) => Ok(MessageContent::ProxyPutResponse(proxy_put_response)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyFilestoreResponse => match LengthValueObject::new(message_content) {
                Ok(length_value_object) => Ok(MessageContent::ProxyFilestoreResponse(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyPutCancel if message_content.is_empty() => Ok(MessageContent::ProxyPutCancel),
            MessageType::ProxyPutCancel => Err(ReservedCfdpMessageError::InvalidLength),
            MessageType::OriginatingTransactionIdentifier => match OriginatingTransactionIdentifier::new(message_content) {
                Ok(originating_transaction_identifier) => Ok(MessageContent::OriginatingTransactionIdentifier(originating_transaction_identifier)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyClosureRequest => match ProxyClosureRequest::new(message_content) {
                Ok(proxy_closure_request) => Ok(MessageContent::ProxyClosureRequest(proxy_closure_request)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::DirectoryListingRequest => match DirectoryListingRequest::new(message_content) {
                Ok(directory_listing_request) => Ok(MessageContent::DirectoryListingRequest(directory_listing_request)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::DirectoryListingResponse => match DirectoryListingResponse::new(message_content) {
                Ok(directory_listing_response) => Ok(MessageContent::DirectoryListingResponse(directory_listing_response)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::RemoteStatusReportRequest => match RemoteStatusReportRequest::new(message_content) {
                Ok(remote_status_report_request) => Ok(MessageContent::RemoteStatusReportRequest(remote_status_report_request)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::RemoteStatusReportResponse => match RemoteStatusReportResponse::new(message_content) {
                Ok(remote_status_report_response) => Ok(MessageContent::RemoteStatusReportResponse(remote_status_report_response)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::RemoteSuspendRequest => match RemoteSuspendRequest::new(message_content) {
                Ok(remote_suspend_request) => Ok(MessageContent::RemoteSuspendRequest(remote_suspend_request)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::RemoteSuspendResponse => match RemoteSuspendResponse::new(message_content) {
                Ok(remote_suspend_response) => Ok(MessageContent::RemoteSuspendResponse(remote_suspend_response)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::RemoteResumeRequest => match RemoteResumeRequest::new(message_content) {
                Ok(remote_resume_request) => Ok(MessageContent::RemoteResumeRequest(remote_resume_request)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::RemoteResumeResponse => match RemoteResumeResponse::new(message_content) {
                Ok(remote_resume_response) => Ok(MessageContent::RemoteResumeResponse(remote_resume_response)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::StoreAndForwardOverlayRequest => match StoreAndForwardOverlayRequest::new(message_content) {
                Ok(store_and_forward_overlay_request) => Ok(MessageContent::StoreAndForwardOverlayRequest(store_and_forward_overlay_request)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::StoreAndForwardOverlayMessageToUser => match LengthValueObject::new(message_content) {
                Ok(length_value_object) => Ok(MessageContent::StoreAndForwardOverlayMessageToUser(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::StoreAndForwardOverlayFlowLabel => match LengthValueObject::new(message_content) {
                Ok(length_value_object) => Ok(MessageContent::StoreAndForwardOverlayFlowLabel(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::StoreAndForwardOverlayFaultHandlerOverride => match FaultHandlerOverride::new(message_content) {
                Ok(fault_handler_override) => Ok(MessageContent::StoreAndForwardOverlayFaultHandlerOverride(fault_handler_override)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::StoreAndForwardOverlayFilestoreRequest => match LengthValueObject::new(message_content) {
                Ok(length_value_object) => Ok(MessageContent::StoreAndForwardOverlayFilestoreRequest(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::StoreAndForwardOverlayReport => match StoreAndForwardOverlayReport::new(message_content) {
                Ok(store_and_forward_overlay_report) => Ok(MessageContent::StoreAndForwardOverlayReport(store_and_forward_overlay_report)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::StoreAndForwardOverlayFilestoreResponse => match LengthValueObject::new(message_content) {
                Ok(length_value_object) => Ok(MessageContent::StoreAndForwardOverlayFilestoreResponse(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
        }
    }

    /// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
    pub fn message_content_mut(&mut self) -> Result<MessageContentMut<'_>, ReservedCfdpMessageError> {
        let message_type = match self.message_type() {
            Ok(message_type) => message_type,
            Err(reserved_cfdp_message_error) => return Err(reserved_cfdp_message_error),
        };

        let message_content = &mut self.buffer[RESERVED_CFDP_MESSAGE_HEADER_LENGTH..];

        match message_type {
            MessageType::ProxyPutRequest => match ProxyPutRequestMut::new(message_content) {
                Ok(proxy_put_request) => Ok(MessageContentMut::ProxyPutRequest(proxy_put_request)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyMessageToUser => match LengthValueObjectMut::new(message_content) {
                Ok(length_value_object) => Ok(MessageContentMut::ProxyMessageToUser(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyFilestoreRequest => match LengthValueObjectMut::new(message_content) {
                Ok(length_value_object) => Ok(MessageContentMut::ProxyFilestoreRequest(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyFaultHandlerOverride => match FaultHandlerOverrideMut::new(message_content) {
                Ok(fault_handler_override) => Ok(MessageContentMut::ProxyFaultHandlerOverride(fault_handler_override)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyTransmissionMode => match ProxyTransmissionModeMut::new(message_content) {
                Ok(proxy_transmission_mode) => Ok(MessageContentMut::ProxyTransmissionMode(proxy_transmission_mode)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyFlowLabel => match LengthValueObjectMut::new(message_content) {
                Ok(length_value_object) => Ok(MessageContentMut::ProxyFlowLabel(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxySegmentationControl => match ProxySegmentationControlMut::new(message_content) {
                Ok(proxy_segmentation_control) => Ok(MessageContentMut::ProxySegmentationControl(proxy_segmentation_control)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyPutResponse => match ProxyPutResponseMut::new(message_content) {
                Ok(proxy_put_response) => Ok(MessageContentMut::ProxyPutResponse(proxy_put_response)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyFilestoreResponse => match LengthValueObjectMut::new(message_content) {
                Ok(length_value_object) => Ok(MessageContentMut::ProxyFilestoreResponse(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyPutCancel if message_content.is_empty() => Ok(MessageContentMut::ProxyPutCancel),
            MessageType::ProxyPutCancel => Err(ReservedCfdpMessageError::InvalidLength),
            MessageType::OriginatingTransactionIdentifier => match OriginatingTransactionIdentifierMut::new(message_content) {
                Ok(originating_transaction_identifier) => Ok(MessageContentMut::OriginatingTransactionIdentifier(originating_transaction_identifier)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::ProxyClosureRequest => match ProxyClosureRequestMut::new(message_content) {
                Ok(proxy_closure_request) => Ok(MessageContentMut::ProxyClosureRequest(proxy_closure_request)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::DirectoryListingRequest => match DirectoryListingRequestMut::new(message_content) {
                Ok(directory_listing_request) => Ok(MessageContentMut::DirectoryListingRequest(directory_listing_request)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::DirectoryListingResponse => match DirectoryListingResponseMut::new(message_content) {
                Ok(directory_listing_response) => Ok(MessageContentMut::DirectoryListingResponse(directory_listing_response)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::RemoteStatusReportRequest => match RemoteStatusReportRequestMut::new(message_content) {
                Ok(remote_status_report_request) => Ok(MessageContentMut::RemoteStatusReportRequest(remote_status_report_request)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::RemoteStatusReportResponse => match RemoteStatusReportResponseMut::new(message_content) {
                Ok(remote_status_report_response) => Ok(MessageContentMut::RemoteStatusReportResponse(remote_status_report_response)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::RemoteSuspendRequest => match RemoteSuspendRequestMut::new(message_content) {
                Ok(remote_suspend_request) => Ok(MessageContentMut::RemoteSuspendRequest(remote_suspend_request)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::RemoteSuspendResponse => match RemoteSuspendResponseMut::new(message_content) {
                Ok(remote_suspend_response) => Ok(MessageContentMut::RemoteSuspendResponse(remote_suspend_response)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::RemoteResumeRequest => match RemoteResumeRequestMut::new(message_content) {
                Ok(remote_resume_request) => Ok(MessageContentMut::RemoteResumeRequest(remote_resume_request)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::RemoteResumeResponse => match RemoteResumeResponseMut::new(message_content) {
                Ok(remote_resume_response) => Ok(MessageContentMut::RemoteResumeResponse(remote_resume_response)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::StoreAndForwardOverlayRequest => match StoreAndForwardOverlayRequestMut::new(message_content) {
                Ok(store_and_forward_overlay_request) => Ok(MessageContentMut::StoreAndForwardOverlayRequest(store_and_forward_overlay_request)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::StoreAndForwardOverlayMessageToUser => match LengthValueObjectMut::new(message_content) {
                Ok(length_value_object) => Ok(MessageContentMut::StoreAndForwardOverlayMessageToUser(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::StoreAndForwardOverlayFlowLabel => match LengthValueObjectMut::new(message_content) {
                Ok(length_value_object) => Ok(MessageContentMut::StoreAndForwardOverlayFlowLabel(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::StoreAndForwardOverlayFaultHandlerOverride => match FaultHandlerOverrideMut::new(message_content) {
                Ok(fault_handler_override) => Ok(MessageContentMut::StoreAndForwardOverlayFaultHandlerOverride(fault_handler_override)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::StoreAndForwardOverlayFilestoreRequest => match LengthValueObjectMut::new(message_content) {
                Ok(length_value_object) => Ok(MessageContentMut::StoreAndForwardOverlayFilestoreRequest(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::StoreAndForwardOverlayReport => match StoreAndForwardOverlayReportMut::new(message_content) {
                Ok(store_and_forward_overlay_report) => Ok(MessageContentMut::StoreAndForwardOverlayReport(store_and_forward_overlay_report)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
            MessageType::StoreAndForwardOverlayFilestoreResponse => match LengthValueObjectMut::new(message_content) {
                Ok(length_value_object) => Ok(MessageContentMut::StoreAndForwardOverlayFilestoreResponse(length_value_object)),
                Err(_) => Err(ReservedCfdpMessageError::InvalidLength),
            },
        }
    }

    /// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::protocol_data_unit::reserved_cfdp_message::MESSAGE_IDENTIFIER;
    use crate::protocol_data_unit::reserved_cfdp_message::MessageContent;
    use crate::protocol_data_unit::reserved_cfdp_message::MessageContentMut;
    use crate::protocol_data_unit::reserved_cfdp_message::MessageType;
    use crate::protocol_data_unit::reserved_cfdp_message::ReservedCfdpMessageError;
    use crate::protocol_data_unit::reserved_cfdp_message::reserved_cfdp_message_mut::ReservedCfdpMessageMut;

    const OCTETS: [u8; 6] = [0x63, 0x66, 0x64, 0x70, 0x04, 0x01];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let reserved_cfdp_message = ReservedCfdpMessageMut::new(&mut buffer).unwrap();

        assert_eq!(reserved_cfdp_message.buffer(), &OCTETS);
        assert_eq!(reserved_cfdp_message.message_identifier(), MESSAGE_IDENTIFIER);
        assert_eq!(reserved_cfdp_message.message_type(), Ok(MessageType::ProxyTransmissionMode));
        assert!(matches!(reserved_cfdp_message.message_content(), Ok(MessageContent::ProxyTransmissionMode(_))));
        assert_eq!(reserved_cfdp_message.validate(), Ok(()));
    }

    #[test]
    fn views_every_message_type() {
        let cases: [(u8, &[u8]); 27] = [
            (0x00, &[1, 3, 0, 0]),
            (0x01, &[1, 0xAA]),
            (0x02, &[2, 0x00, 0]),
            (0x03, &[0x73]),
            (0x04, &[0]),
            (0x05, &[0]),
            (0x06, &[1]),
            (0x07, &[0x02]),
            (0x08, &[3, 0x00, 0, 0]),
            (0x09, &[]),
            (0x0A, &[0x00, 1, 2]),
            (0x0B, &[1]),
            (0x10, &[0, 0]),
            (0x11, &[0, 0, 0]),
            (0x20, &[0x00, 1, 2, 0]),
            (0x21, &[0x00, 0x00, 1, 2]),
            (0x30, &[0x00, 1, 2]),
            (0x31, &[0x00, 0x00, 1, 2]),
            (0x38, &[0x00, 1, 2]),
            (0x39, &[0x00, 0x00, 1, 2]),
            (0x40, &[0, 0, 0, 1, 1, 1, 2, 0, 0]),
            (0x41, &[0]),
            (0x42, &[0]),
            (0x43, &[0x73]),
            (0x44, &[2, 0x00, 0]),
            (0x45, &[0, 1, 1, 1, 2, 1, 3, 0, 0, 1, 0]),
            (0x46, &[3, 0x00, 0, 0]),
        ];

        for (message_type, message_content) in cases {
            let mut buffer = [0u8; 32];
            let reserved_cfdp_message_length = 5 + message_content.len();

            buffer[..4].copy_from_slice(b"cfdp");
            buffer[4] = message_type;
            buffer[5..reserved_cfdp_message_length].copy_from_slice(message_content);

            let mut reserved_cfdp_message = ReservedCfdpMessageMut::new(&mut buffer[..reserved_cfdp_message_length]).unwrap();

            assert_eq!(reserved_cfdp_message.message_type().map(u8::from), Ok(message_type));
            assert_eq!(reserved_cfdp_message.validate(), Ok(()));
            assert!(reserved_cfdp_message.message_content_mut().is_ok());
    }
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&mut [u8], ReservedCfdpMessageError); 6] = [
            (&mut [0x43, 0x66, 0x64, 0x70, 0x09], ReservedCfdpMessageError::InvalidMessageIdentifier),
            (&mut [0x63, 0x66, 0x64, 0x70, 0x0C], ReservedCfdpMessageError::InvalidMessageType),
            (&mut [0x63, 0x66, 0x64, 0x70, 0x09, 0], ReservedCfdpMessageError::InvalidLength),
            (&mut [0x63, 0x66, 0x64, 0x70, 0x04], ReservedCfdpMessageError::InvalidLength),
            (&mut [0x63, 0x66, 0x64, 0x70, 0x04, 2], ReservedCfdpMessageError::InvalidMessageContent),
            (&mut [0x63, 0x66, 0x64, 0x70, 0x02, 2, 0x90, 0], ReservedCfdpMessageError::InvalidMessageContent),
        ];

        for (buffer, expected) in cases {
            assert_eq!(ReservedCfdpMessageMut::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(ReservedCfdpMessageMut::new(&mut [0u8; 0]).err(), Some(ReservedCfdpMessageError::InvalidLength));
        assert_eq!(ReservedCfdpMessageMut::new(&mut [0u8; 4]).err(), Some(ReservedCfdpMessageError::InvalidLength));
        assert_eq!(ReservedCfdpMessageMut::new(&mut [0u8; 256]).err(), Some(ReservedCfdpMessageError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 6];
        let mut reserved_cfdp_message = ReservedCfdpMessageMut::new(&mut buffer).unwrap();

        reserved_cfdp_message.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(reserved_cfdp_message.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 6];
        let mut reserved_cfdp_message = ReservedCfdpMessageMut::new(&mut buffer).unwrap();

        reserved_cfdp_message.set_message_identifier(MESSAGE_IDENTIFIER);
        reserved_cfdp_message.set_message_type(MessageType::ProxyTransmissionMode);

        match reserved_cfdp_message.message_content_mut() {
            Ok(MessageContentMut::ProxyTransmissionMode(mut proxy_transmission_mode)) => proxy_transmission_mode.set_transmission_mode(TransmissionMode::Unacknowledged),
            _ => panic!("missing proxy transmission mode"),
        }
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = ReservedCfdpMessageMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
