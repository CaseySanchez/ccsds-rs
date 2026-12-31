pub mod originating_transaction_identifier;
pub mod proxy_put_request;
pub mod proxy_transmission_mode;
pub mod proxy_segmentation_control;
pub mod proxy_closure_request;
pub mod proxy_put_response;
pub mod directory_listing_request;
pub mod directory_listing_response;
pub mod remote_status_report_request;
pub mod remote_status_report_response;
pub mod remote_suspend_request;
pub mod remote_suspend_response;
pub mod remote_resume_request;
pub mod remote_resume_response;
pub mod store_and_forward_overlay_request;
pub mod store_and_forward_overlay_report_fixed_fields;
pub mod store_and_forward_overlay_report;

pub mod reserved_cfdp_message;
pub mod reserved_cfdp_message_mut;

use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::length_value_object::length_value_object_mut::LengthValueObjectMut;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReservedCfdpMessageError {
    InvalidLength,
    InvalidMessageIdentifier,
    InvalidMessageType,
    InvalidMessageContent,
}

pub const RESERVED_CFDP_MESSAGE_HEADER_LENGTH: usize = 5;
pub const RESERVED_CFDP_MESSAGE_MAXIMUM_LENGTH: usize = 255;

/// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
pub const MESSAGE_IDENTIFIER: u32 = u32::from_be_bytes(*b"cfdp");

pub const MESSAGE_TYPE_PROXY_PUT_REQUEST: u8 = 0x00;
pub const MESSAGE_TYPE_PROXY_MESSAGE_TO_USER: u8 = 0x01;
pub const MESSAGE_TYPE_PROXY_FILESTORE_REQUEST: u8 = 0x02;
pub const MESSAGE_TYPE_PROXY_FAULT_HANDLER_OVERRIDE: u8 = 0x03;
pub const MESSAGE_TYPE_PROXY_TRANSMISSION_MODE: u8 = 0x04;
pub const MESSAGE_TYPE_PROXY_FLOW_LABEL: u8 = 0x05;
pub const MESSAGE_TYPE_PROXY_SEGMENTATION_CONTROL: u8 = 0x06;
pub const MESSAGE_TYPE_PROXY_PUT_RESPONSE: u8 = 0x07;
pub const MESSAGE_TYPE_PROXY_FILESTORE_RESPONSE: u8 = 0x08;
pub const MESSAGE_TYPE_PROXY_PUT_CANCEL: u8 = 0x09;
pub const MESSAGE_TYPE_ORIGINATING_TRANSACTION_IDENTIFIER: u8 = 0x0A;
pub const MESSAGE_TYPE_PROXY_CLOSURE_REQUEST: u8 = 0x0B;
pub const MESSAGE_TYPE_DIRECTORY_LISTING_REQUEST: u8 = 0x10;
pub const MESSAGE_TYPE_DIRECTORY_LISTING_RESPONSE: u8 = 0x11;
pub const MESSAGE_TYPE_REMOTE_STATUS_REPORT_REQUEST: u8 = 0x20;
pub const MESSAGE_TYPE_REMOTE_STATUS_REPORT_RESPONSE: u8 = 0x21;
pub const MESSAGE_TYPE_REMOTE_SUSPEND_REQUEST: u8 = 0x30;
pub const MESSAGE_TYPE_REMOTE_SUSPEND_RESPONSE: u8 = 0x31;
pub const MESSAGE_TYPE_REMOTE_RESUME_REQUEST: u8 = 0x38;
pub const MESSAGE_TYPE_REMOTE_RESUME_RESPONSE: u8 = 0x39;
pub const MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_REQUEST: u8 = 0x40;
pub const MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_MESSAGE_TO_USER: u8 = 0x41;
pub const MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_FLOW_LABEL: u8 = 0x42;
pub const MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_FAULT_HANDLER_OVERRIDE: u8 = 0x43;
pub const MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_FILESTORE_REQUEST: u8 = 0x44;
pub const MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_REPORT: u8 = 0x45;
pub const MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_FILESTORE_RESPONSE: u8 = 0x46;

/// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageType {
    ProxyPutRequest,
    ProxyMessageToUser,
    ProxyFilestoreRequest,
    ProxyFaultHandlerOverride,
    ProxyTransmissionMode,
    ProxyFlowLabel,
    ProxySegmentationControl,
    ProxyPutResponse,
    ProxyFilestoreResponse,
    ProxyPutCancel,
    OriginatingTransactionIdentifier,
    ProxyClosureRequest,
    DirectoryListingRequest,
    DirectoryListingResponse,
    RemoteStatusReportRequest,
    RemoteStatusReportResponse,
    RemoteSuspendRequest,
    RemoteSuspendResponse,
    RemoteResumeRequest,
    RemoteResumeResponse,
    StoreAndForwardOverlayRequest,
    StoreAndForwardOverlayMessageToUser,
    StoreAndForwardOverlayFlowLabel,
    StoreAndForwardOverlayFaultHandlerOverride,
    StoreAndForwardOverlayFilestoreRequest,
    StoreAndForwardOverlayReport,
    StoreAndForwardOverlayFilestoreResponse,
}

impl TryFrom<u8> for MessageType {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
    fn try_from(message_type: u8) -> Result<Self, Self::Error> {
        match message_type {
            MESSAGE_TYPE_PROXY_PUT_REQUEST => Ok(MessageType::ProxyPutRequest),
            MESSAGE_TYPE_PROXY_MESSAGE_TO_USER => Ok(MessageType::ProxyMessageToUser),
            MESSAGE_TYPE_PROXY_FILESTORE_REQUEST => Ok(MessageType::ProxyFilestoreRequest),
            MESSAGE_TYPE_PROXY_FAULT_HANDLER_OVERRIDE => Ok(MessageType::ProxyFaultHandlerOverride),
            MESSAGE_TYPE_PROXY_TRANSMISSION_MODE => Ok(MessageType::ProxyTransmissionMode),
            MESSAGE_TYPE_PROXY_FLOW_LABEL => Ok(MessageType::ProxyFlowLabel),
            MESSAGE_TYPE_PROXY_SEGMENTATION_CONTROL => Ok(MessageType::ProxySegmentationControl),
            MESSAGE_TYPE_PROXY_PUT_RESPONSE => Ok(MessageType::ProxyPutResponse),
            MESSAGE_TYPE_PROXY_FILESTORE_RESPONSE => Ok(MessageType::ProxyFilestoreResponse),
            MESSAGE_TYPE_PROXY_PUT_CANCEL => Ok(MessageType::ProxyPutCancel),
            MESSAGE_TYPE_ORIGINATING_TRANSACTION_IDENTIFIER => Ok(MessageType::OriginatingTransactionIdentifier),
            MESSAGE_TYPE_PROXY_CLOSURE_REQUEST => Ok(MessageType::ProxyClosureRequest),
            MESSAGE_TYPE_DIRECTORY_LISTING_REQUEST => Ok(MessageType::DirectoryListingRequest),
            MESSAGE_TYPE_DIRECTORY_LISTING_RESPONSE => Ok(MessageType::DirectoryListingResponse),
            MESSAGE_TYPE_REMOTE_STATUS_REPORT_REQUEST => Ok(MessageType::RemoteStatusReportRequest),
            MESSAGE_TYPE_REMOTE_STATUS_REPORT_RESPONSE => Ok(MessageType::RemoteStatusReportResponse),
            MESSAGE_TYPE_REMOTE_SUSPEND_REQUEST => Ok(MessageType::RemoteSuspendRequest),
            MESSAGE_TYPE_REMOTE_SUSPEND_RESPONSE => Ok(MessageType::RemoteSuspendResponse),
            MESSAGE_TYPE_REMOTE_RESUME_REQUEST => Ok(MessageType::RemoteResumeRequest),
            MESSAGE_TYPE_REMOTE_RESUME_RESPONSE => Ok(MessageType::RemoteResumeResponse),
            MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_REQUEST => Ok(MessageType::StoreAndForwardOverlayRequest),
            MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_MESSAGE_TO_USER => Ok(MessageType::StoreAndForwardOverlayMessageToUser),
            MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_FLOW_LABEL => Ok(MessageType::StoreAndForwardOverlayFlowLabel),
            MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_FAULT_HANDLER_OVERRIDE => Ok(MessageType::StoreAndForwardOverlayFaultHandlerOverride),
            MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_FILESTORE_REQUEST => Ok(MessageType::StoreAndForwardOverlayFilestoreRequest),
            MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_REPORT => Ok(MessageType::StoreAndForwardOverlayReport),
            MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_FILESTORE_RESPONSE => Ok(MessageType::StoreAndForwardOverlayFilestoreResponse),
            _ => Err(message_type),
        }
    }
}

impl From<MessageType> for u8 {
    /// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
    fn from(message_type: MessageType) -> u8 {
        match message_type {
            MessageType::ProxyPutRequest => MESSAGE_TYPE_PROXY_PUT_REQUEST,
            MessageType::ProxyMessageToUser => MESSAGE_TYPE_PROXY_MESSAGE_TO_USER,
            MessageType::ProxyFilestoreRequest => MESSAGE_TYPE_PROXY_FILESTORE_REQUEST,
            MessageType::ProxyFaultHandlerOverride => MESSAGE_TYPE_PROXY_FAULT_HANDLER_OVERRIDE,
            MessageType::ProxyTransmissionMode => MESSAGE_TYPE_PROXY_TRANSMISSION_MODE,
            MessageType::ProxyFlowLabel => MESSAGE_TYPE_PROXY_FLOW_LABEL,
            MessageType::ProxySegmentationControl => MESSAGE_TYPE_PROXY_SEGMENTATION_CONTROL,
            MessageType::ProxyPutResponse => MESSAGE_TYPE_PROXY_PUT_RESPONSE,
            MessageType::ProxyFilestoreResponse => MESSAGE_TYPE_PROXY_FILESTORE_RESPONSE,
            MessageType::ProxyPutCancel => MESSAGE_TYPE_PROXY_PUT_CANCEL,
            MessageType::OriginatingTransactionIdentifier => MESSAGE_TYPE_ORIGINATING_TRANSACTION_IDENTIFIER,
            MessageType::ProxyClosureRequest => MESSAGE_TYPE_PROXY_CLOSURE_REQUEST,
            MessageType::DirectoryListingRequest => MESSAGE_TYPE_DIRECTORY_LISTING_REQUEST,
            MessageType::DirectoryListingResponse => MESSAGE_TYPE_DIRECTORY_LISTING_RESPONSE,
            MessageType::RemoteStatusReportRequest => MESSAGE_TYPE_REMOTE_STATUS_REPORT_REQUEST,
            MessageType::RemoteStatusReportResponse => MESSAGE_TYPE_REMOTE_STATUS_REPORT_RESPONSE,
            MessageType::RemoteSuspendRequest => MESSAGE_TYPE_REMOTE_SUSPEND_REQUEST,
            MessageType::RemoteSuspendResponse => MESSAGE_TYPE_REMOTE_SUSPEND_RESPONSE,
            MessageType::RemoteResumeRequest => MESSAGE_TYPE_REMOTE_RESUME_REQUEST,
            MessageType::RemoteResumeResponse => MESSAGE_TYPE_REMOTE_RESUME_RESPONSE,
            MessageType::StoreAndForwardOverlayRequest => MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_REQUEST,
            MessageType::StoreAndForwardOverlayMessageToUser => MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_MESSAGE_TO_USER,
            MessageType::StoreAndForwardOverlayFlowLabel => MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_FLOW_LABEL,
            MessageType::StoreAndForwardOverlayFaultHandlerOverride => MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_FAULT_HANDLER_OVERRIDE,
            MessageType::StoreAndForwardOverlayFilestoreRequest => MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_FILESTORE_REQUEST,
            MessageType::StoreAndForwardOverlayReport => MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_REPORT,
            MessageType::StoreAndForwardOverlayFilestoreResponse => MESSAGE_TYPE_STORE_AND_FORWARD_OVERLAY_FILESTORE_RESPONSE,
        }
    }
}

/// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
pub enum MessageContent<'a> {
    ProxyPutRequest(ProxyPutRequest<'a>),
    ProxyMessageToUser(LengthValueObject<'a>),
    ProxyFilestoreRequest(LengthValueObject<'a>),
    ProxyFaultHandlerOverride(FaultHandlerOverride<'a>),
    ProxyTransmissionMode(ProxyTransmissionMode<'a>),
    ProxyFlowLabel(LengthValueObject<'a>),
    ProxySegmentationControl(ProxySegmentationControl<'a>),
    ProxyPutResponse(ProxyPutResponse<'a>),
    ProxyFilestoreResponse(LengthValueObject<'a>),
    ProxyPutCancel,
    OriginatingTransactionIdentifier(OriginatingTransactionIdentifier<'a>),
    ProxyClosureRequest(ProxyClosureRequest<'a>),
    DirectoryListingRequest(DirectoryListingRequest<'a>),
    DirectoryListingResponse(DirectoryListingResponse<'a>),
    RemoteStatusReportRequest(RemoteStatusReportRequest<'a>),
    RemoteStatusReportResponse(RemoteStatusReportResponse<'a>),
    RemoteSuspendRequest(RemoteSuspendRequest<'a>),
    RemoteSuspendResponse(RemoteSuspendResponse<'a>),
    RemoteResumeRequest(RemoteResumeRequest<'a>),
    RemoteResumeResponse(RemoteResumeResponse<'a>),
    StoreAndForwardOverlayRequest(StoreAndForwardOverlayRequest<'a>),
    StoreAndForwardOverlayMessageToUser(LengthValueObject<'a>),
    StoreAndForwardOverlayFlowLabel(LengthValueObject<'a>),
    StoreAndForwardOverlayFaultHandlerOverride(FaultHandlerOverride<'a>),
    StoreAndForwardOverlayFilestoreRequest(LengthValueObject<'a>),
    StoreAndForwardOverlayReport(StoreAndForwardOverlayReport<'a>),
    StoreAndForwardOverlayFilestoreResponse(LengthValueObject<'a>),
}

/// CCSDS 727.0-B-5 - 6.1.2 Reserved CFDP Message Format
pub enum MessageContentMut<'a> {
    ProxyPutRequest(ProxyPutRequestMut<'a>),
    ProxyMessageToUser(LengthValueObjectMut<'a>),
    ProxyFilestoreRequest(LengthValueObjectMut<'a>),
    ProxyFaultHandlerOverride(FaultHandlerOverrideMut<'a>),
    ProxyTransmissionMode(ProxyTransmissionModeMut<'a>),
    ProxyFlowLabel(LengthValueObjectMut<'a>),
    ProxySegmentationControl(ProxySegmentationControlMut<'a>),
    ProxyPutResponse(ProxyPutResponseMut<'a>),
    ProxyFilestoreResponse(LengthValueObjectMut<'a>),
    ProxyPutCancel,
    OriginatingTransactionIdentifier(OriginatingTransactionIdentifierMut<'a>),
    ProxyClosureRequest(ProxyClosureRequestMut<'a>),
    DirectoryListingRequest(DirectoryListingRequestMut<'a>),
    DirectoryListingResponse(DirectoryListingResponseMut<'a>),
    RemoteStatusReportRequest(RemoteStatusReportRequestMut<'a>),
    RemoteStatusReportResponse(RemoteStatusReportResponseMut<'a>),
    RemoteSuspendRequest(RemoteSuspendRequestMut<'a>),
    RemoteSuspendResponse(RemoteSuspendResponseMut<'a>),
    RemoteResumeRequest(RemoteResumeRequestMut<'a>),
    RemoteResumeResponse(RemoteResumeResponseMut<'a>),
    StoreAndForwardOverlayRequest(StoreAndForwardOverlayRequestMut<'a>),
    StoreAndForwardOverlayMessageToUser(LengthValueObjectMut<'a>),
    StoreAndForwardOverlayFlowLabel(LengthValueObjectMut<'a>),
    StoreAndForwardOverlayFaultHandlerOverride(FaultHandlerOverrideMut<'a>),
    StoreAndForwardOverlayFilestoreRequest(LengthValueObjectMut<'a>),
    StoreAndForwardOverlayReport(StoreAndForwardOverlayReportMut<'a>),
    StoreAndForwardOverlayFilestoreResponse(LengthValueObjectMut<'a>),
}
