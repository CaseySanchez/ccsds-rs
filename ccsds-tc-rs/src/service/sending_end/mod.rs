pub mod sending_end;

#[cfg(feature = "async")]
pub mod async_sending_end;

use core::convert::Infallible;

#[cfg(feature = "async")]
use ccsds_io_rs::provider_error::UnhandledError;

use crate::function::ChannelCodingRequest;
use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;
use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;
use crate::function::multiplexer_access_point_generation_function::MultiplexerAccessPointGenerationFunctionError;
use crate::function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunctionError;
use crate::function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunctionError;
use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
use crate::function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunctionError;
use crate::service::TcSpaceDataLinkProtocolParameters;
#[cfg(feature = "async")]
use crate::service::GlobalVirtualChannelIdentifier;
#[cfg(feature = "async")]
use crate::service::MasterChannelIdentifier;
#[cfg(feature = "async")]
use crate::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;
#[cfg(feature = "async")]
use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
#[cfg(feature = "async")]
use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
#[cfg(feature = "async")]
use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
#[cfg(feature = "async")]
use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
#[cfg(feature = "async")]
use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
#[cfg(feature = "async")]
use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendingEndError<ApplySecurityError = Infallible> {
    UnmanagedServiceAccessPoint,
    TransferFrameBufferTooSmall,
    MultiplexerAccessPointPacketProcessingFunctionError(MultiplexerAccessPointPacketProcessingFunctionError),
    MultiplexerAccessPointGenerationFunctionError(MultiplexerAccessPointGenerationFunctionError),
    MultiplexerAccessPointMultiplexingFunctionError(MultiplexerAccessPointMultiplexingFunctionError),
    VirtualChannelPacketProcessingFunctionError(VirtualChannelPacketProcessingFunctionError),
    VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError<ApplySecurityError>),
    VirtualChannelMultiplexingFunctionError(VirtualChannelMultiplexingFunctionError),
    MasterChannelMultiplexingFunctionError(MasterChannelMultiplexingFunctionError),
    AllFramesGenerationFunctionError(AllFramesGenerationFunctionError),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncSendingEndError<ApplySecurityError = Infallible, LowerError = Infallible, UserError = Infallible, InputError = Infallible> {
    SendingEndError(SendingEndError<ApplySecurityError>),
    LowerError(LowerError),
    UserError(UserError),
    InputError(InputError),
}

#[cfg(feature = "async")]
impl<ApplySecurityError, LowerError, UserError, InputError> From<UnhandledError<SendingEndError<ApplySecurityError>, UserError>> for AsyncSendingEndError<ApplySecurityError, LowerError, UserError, InputError> {
    fn from(unhandled_error: UnhandledError<SendingEndError<ApplySecurityError>, UserError>) -> Self {
        match unhandled_error {
            UnhandledError::ProviderError(sending_end_error) => AsyncSendingEndError::SendingEndError(sending_end_error),
            UnhandledError::UserError(user_error) => AsyncSendingEndError::UserError(user_error),
        }
    }
}

/// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
#[cfg(feature = "async")]
pub enum SendingEndInput<'a, Buffer, Parameters: TcSpaceDataLinkProtocolParameters> {
    MultiplexerAccessPointPacketRequest(MultiplexerAccessPointPacketRequest<Buffer, Parameters>),
    VirtualChannelPacketRequest(VirtualChannelPacketRequest<Buffer, Parameters>),
    MultiplexerAccessPointAccessRequest(MultiplexerAccessPointAccessRequest<Buffer, Parameters>),
    VirtualChannelAccessRequest(VirtualChannelAccessRequest<Buffer, Parameters>),
    VirtualChannelFrameRequest(VirtualChannelFrameRequest<Buffer>),
    MasterChannelFrameRequest(MasterChannelFrameRequest<Buffer>),
    DirectiveRequest(DirectiveRequest<Parameters>),
    CommunicationsLinkControlWordArrived { master_channel_identifier: MasterChannelIdentifier, communications_link_control_word: &'a [u8] },
    TimerExpired(GlobalVirtualChannelIdentifier),
}

/// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
pub enum SendingEndOutput<'a, Parameters: TcSpaceDataLinkProtocolParameters> {
    ChannelCodingRequest(ChannelCodingRequest<'a>),
    CommunicationsOperationProcedureNotification(CommunicationsOperationProcedureNotification<Parameters>),
}
