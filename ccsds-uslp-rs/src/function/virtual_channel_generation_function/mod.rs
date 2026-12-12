pub mod virtual_channel_generation_function;

use core::convert::Infallible;

use ccsds_cop1_rs::function::frame_operation_procedure::FrameOperationProcedureError;
use ccsds_cop1_rs::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
use ccsds_cop1_rs::service::response::ResponseType;

use crate::function::TransferFrameDataFieldRequest;
use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeaderError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::ServiceType;
use crate::service::UslpSpaceDataLinkProtocolParameters;
use crate::service::communications_operation_procedures_management_service::async_notify_indication::AsyncNotifyIndication;
use crate::service::communications_operation_procedures_management_service::directive_notify_indication::DirectiveNotifyIndication;
use crate::service::communications_operation_procedures_management_service::directive_request::DirectiveRequest;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelGenerationFunctionError<ApplySecurityError = Infallible> {
    ManagedParametersError(ManagedParametersError),
    InvalidFrameOperationProcedure,
    TransferFrameBufferTooSmall,
    UnmanagedServiceAccessPoint,
    InvalidTransferFrameDataFieldLength,
    InvalidTransferFrameDataZoneConstructionRules,
    InvalidControlCommand,
    CommunicationsOperationProcedureNotInEffect,
    SpaceDataLinkSecurityLengthMismatch,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    TruncatedTransferFramePrimaryHeaderError(TruncatedTransferFramePrimaryHeaderError),
    FrameOperationProcedureError(FrameOperationProcedureError),
    ApplySecurityError(ApplySecurityError),
}

/// CCSDS 232.1-B-2 - 3.3.2 Transfer Notifications
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferFrameDataFieldNotifyIndication<Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub service_data_unit_identifier: Option<Parameters::ServiceDataUnitIdentifier>,
    pub service_type: ServiceType,
    pub notification_type: ccsds_cop1_rs::service::transfer_notification::NotificationType,
}

/// CCSDS 732.1-B-3 - 3.12 COPs Management Service
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommunicationsOperationProcedureNotification<Parameters: UslpSpaceDataLinkProtocolParameters> {
    DirectiveNotifyIndication(DirectiveNotifyIndication<Parameters>),
    AsyncNotifyIndication(AsyncNotifyIndication),
    TransferFrameDataFieldNotifyIndication(TransferFrameDataFieldNotifyIndication<Parameters>),
}

/// CCSDS 732.1-B-3 - 4.2.7 Virtual Channel Generation Function
pub enum VirtualChannelGenerationFunctionInput<'a, Parameters: UslpSpaceDataLinkProtocolParameters> {
    TransferFrameDataFieldRequest(TransferFrameDataFieldRequest<'a, Parameters>),
    DirectiveRequest(DirectiveRequest<Parameters>),
    CommunicationsLinkControlWordReport(CommunicationsLinkControlWordReport),
    TimerExpired,
    Response(ResponseType),
}

/// CCSDS 732.1-B-3 - 4.2.7 Virtual Channel Generation Function
pub enum VirtualChannelGenerationFunctionOutput<'a, Parameters: UslpSpaceDataLinkProtocolParameters> {
    CommunicationsOperationProcedureNotification(CommunicationsOperationProcedureNotification<Parameters>),
    TransferFrame { transfer_frame: &'a mut [u8], service_type: ServiceType, repetitions: Option<u32> },
}
