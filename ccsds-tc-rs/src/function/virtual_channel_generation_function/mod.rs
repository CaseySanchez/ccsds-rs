pub mod virtual_channel_generation_function;

use core::convert::Infallible;

use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;
use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommandError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SegmentHeaderError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::TcSpaceDataLinkProtocolParameters;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelGenerationFunctionError<FrameOperationProcedureError = Infallible, ApplySecurityError = Infallible, SenderError = Infallible> {
    ManagedParametersError(ManagedParametersError),
    UnmanagedVirtualChannel,
    UnmanagedMultiplexerAccessPointChannel,
    TransferFrameBufferTooSmall,
    UnmanagedServiceAccessPoint,
    InvalidFrameDataUnit,
    FrameDataUnitTooLong,
    SpaceDataLinkSecurityLengthMismatch,
    TcTransferFrameError(TcTransferFrameError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    SegmentHeaderError(SegmentHeaderError),
    ControlCommandError(ControlCommandError),
    ApplySecurityError(ApplySecurityError),
    FrameOperationProcedureError(FrameOperationProcedureError),
    AllFramesGenerationFunctionError(AllFramesGenerationFunctionError<SenderError>),
}

/// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentHeaderParameters {
    pub sequence_flags: SequenceFlags,
    pub multiplexer_access_point_identifier: u8,
}

/// CCSDS 232.0-B-4 - 4.3.5.2 Frame Initialization Procedure
pub struct FrameDataUnitRequest<'a, Parameters: TcSpaceDataLinkProtocolParameters> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub segment_header: Option<SegmentHeaderParameters>,
    pub user_data: &'a [u8],
    pub service_type: ServiceType,
    pub service_data_unit_identifier: Option<&'a Parameters::ServiceDataUnitIdentifier>,
}
