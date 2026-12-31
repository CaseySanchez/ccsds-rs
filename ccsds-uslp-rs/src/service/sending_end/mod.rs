pub mod sending_end;

#[cfg(feature = "async")]
pub mod async_sending_end;

use core::convert::Infallible;

#[cfg(feature = "async")]
use ccsds_io_rs::provider_error::UnhandledError;

use crate::function::ChannelCodingRequest;
use crate::function::TransferFrameDataFieldConstructionError;
use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;
use crate::function::master_channel_generation_function::MasterChannelGenerationFunctionError;
use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;
use crate::function::multiplexer_access_point_access_service_data_unit_generation_function::MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError;
use crate::function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunctionError;
use crate::function::multiplexer_access_point_octet_stream_processing_function::MultiplexerAccessPointOctetStreamProcessingFunctionError;
use crate::function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunctionError;
use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
use crate::function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunctionError;
#[cfg(feature = "async")]
use ccsds_cop1_rs::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;

use crate::service::UslpSpaceDataLinkProtocolParameters;
#[cfg(feature = "async")]
use crate::service::GlobalVirtualChannelIdentifier;
#[cfg(feature = "async")]
use crate::service::communications_operation_procedures_management_service::directive_request::DirectiveRequest;
#[cfg(feature = "async")]
use crate::service::insert_service::insert_request::InsertRequest;
#[cfg(feature = "async")]
use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
#[cfg(feature = "async")]
use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
#[cfg(feature = "async")]
use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
#[cfg(feature = "async")]
use crate::service::multiplexer_access_point_octet_stream_service::octet_stream_request::OctetStreamRequest;
#[cfg(feature = "async")]
use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
#[cfg(feature = "async")]
use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
#[cfg(feature = "async")]
use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
#[cfg(feature = "async")]
use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendingEndError<ApplySecurityError = Infallible> {
    UnmanagedServiceAccessPoint,
    ViolatedServiceRestriction,
    InvalidServiceDataUnitLength,
    MultiplexerAccessPointPacketProcessingFunctionError(MultiplexerAccessPointPacketProcessingFunctionError),
    MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError(MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError),
    MultiplexerAccessPointOctetStreamProcessingFunctionError(MultiplexerAccessPointOctetStreamProcessingFunctionError),
    MultiplexerAccessPointMultiplexingFunctionError(MultiplexerAccessPointMultiplexingFunctionError),
    VirtualChannelPacketProcessingFunctionError(VirtualChannelPacketProcessingFunctionError),
    TransferFrameDataFieldConstructionError(TransferFrameDataFieldConstructionError),
    VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError<ApplySecurityError>),
    VirtualChannelMultiplexingFunctionError(VirtualChannelMultiplexingFunctionError),
    MasterChannelGenerationFunctionError(MasterChannelGenerationFunctionError),
    MasterChannelMultiplexingFunctionError(MasterChannelMultiplexingFunctionError),
    AllFramesGenerationFunctionError(AllFramesGenerationFunctionError),
    OperationalControlFieldServiceDataUnitError(OperationalControlFieldServiceDataUnitError),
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

/// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
#[cfg(feature = "async")]
pub enum SendingEndInput<'a, Buffer, Parameters: UslpSpaceDataLinkProtocolParameters> {
    MultiplexerAccessPointPacketRequest(MultiplexerAccessPointPacketRequest<Buffer, Parameters>),
    VirtualChannelPacketRequest(VirtualChannelPacketRequest<Buffer, Parameters>),
    MultiplexerAccessPointAccessRequest(MultiplexerAccessPointAccessRequest<Buffer, Parameters>),
    VirtualChannelAccessRequest(VirtualChannelAccessRequest<Buffer, Parameters>),
    OctetStreamRequest(OctetStreamRequest<Buffer, Parameters>),
    MasterChannelOperationalControlFieldRequest(MasterChannelOperationalControlFieldRequest<Buffer>),
    VirtualChannelFrameRequest(VirtualChannelFrameRequest<Buffer>),
    MasterChannelFrameRequest(MasterChannelFrameRequest<Buffer>),
    InsertRequest(InsertRequest<'a, Buffer>),
    DirectiveRequest(DirectiveRequest<Parameters>),
    CommunicationsLinkControlWordReport { global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, communications_link_control_word_report: CommunicationsLinkControlWordReport },
    TimerExpired(GlobalVirtualChannelIdentifier),
    Release,
}

/// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
pub enum SendingEndOutput<'a, Parameters: UslpSpaceDataLinkProtocolParameters> {
    ChannelCodingRequest(ChannelCodingRequest<'a>),
    CommunicationsOperationProcedureNotification(CommunicationsOperationProcedureNotification<Parameters>),
}
