pub mod virtual_channel_generation_function;

use core::convert::Infallible;

use ccsds_cop1_rs::function::frame_operation_procedure::FrameOperationProcedureError;
use ccsds_cop1_rs::service::response::ResponseType;

use crate::function::FrameDataUnitRequest;
use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::communications_link_control_word::CommunicationsLinkControlWordError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommandError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SegmentHeaderError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::ServiceType;
use crate::service::TcSpaceDataLinkProtocolParameters;
use crate::service::communications_operation_procedure_management_service::async_notify_indication::AsyncNotifyIndication;
use crate::service::communications_operation_procedure_management_service::directive_notify_indication::DirectiveNotifyIndication;
use crate::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;
use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelGenerationFunctionError<ApplySecurityError = Infallible> {
    ManagedParametersError(ManagedParametersError),
    UnmanagedVirtualChannel,
    UnmanagedMultiplexerAccessPointChannel,
    InvalidFrameOperationProcedure,
    TransferFrameBufferTooSmall,
    UnmanagedServiceAccessPoint,
    InvalidFrameDataUnit,
    FrameDataUnitTooLong,
    SpaceDataLinkSecurityLengthMismatch,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    SegmentHeaderError(SegmentHeaderError),
    ControlCommandError(ControlCommandError),
    CommunicationsLinkControlWordError(CommunicationsLinkControlWordError),
    FrameOperationProcedureError(FrameOperationProcedureError),
    ApplySecurityError(ApplySecurityError),
}

/// CCSDS 232.1-B-2 - 3.3.2 Transfer Notifications
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameDataUnitNotifyIndication<Parameters: TcSpaceDataLinkProtocolParameters> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub multiplexer_access_point_identifier: Option<u8>,
    pub service_data_unit_identifier: Option<Parameters::ServiceDataUnitIdentifier>,
    pub service_type: ServiceType,
    pub notification_type: ccsds_cop1_rs::service::transfer_notification::NotificationType,
}

/// CCSDS 232.0-B-4 - 3.9 COP Management Service
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommunicationsOperationProcedureNotification<Parameters: TcSpaceDataLinkProtocolParameters> {
    DirectiveNotifyIndication(DirectiveNotifyIndication<Parameters>),
    AsyncNotifyIndication(AsyncNotifyIndication),
    FrameDataUnitNotifyIndication(FrameDataUnitNotifyIndication<Parameters>),
}

/// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
pub enum VirtualChannelGenerationFunctionInput<'a, Parameters: TcSpaceDataLinkProtocolParameters> {
    FrameDataUnitRequest(FrameDataUnitRequest<'a, Parameters>),
    VirtualChannelAccessRequest(VirtualChannelAccessRequest<&'a [u8], Parameters>),
    DirectiveRequest(DirectiveRequest<Parameters>),
    CommunicationsLinkControlWord { master_channel_identifier: MasterChannelIdentifier, communications_link_control_word: &'a [u8] },
    TimerExpired,
    Response(ResponseType),
}

/// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
pub enum VirtualChannelGenerationFunctionOutput<'a, Parameters: TcSpaceDataLinkProtocolParameters> {
    CommunicationsOperationProcedureNotification(CommunicationsOperationProcedureNotification<Parameters>),
    TransferFrame { transfer_frame: &'a mut [u8], transfer_frame_type: TransferFrameType, repetitions: Option<u32> },
}
