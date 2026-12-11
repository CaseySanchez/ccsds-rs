use ccsds_cop1_rs::function::Timer;
use ccsds_cop1_rs::service::response::ResponseType;
use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::ApplySecurity;
use crate::function::ChannelCodingRequest;
use crate::function::FrameDataUnitRequest;
use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction;
use crate::function::multiplexer_access_point_generation_function::multiplexer_access_point_generation_function::MultiplexerAccessPointGenerationFunction;
use crate::function::multiplexer_access_point_multiplexing_function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunction;
use crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunction;
use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionInput;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionOutput;
use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
use crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
use crate::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunction;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::TcSpaceDataLinkProtocolParameters;
use crate::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;
use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

pub use crate::service::sending_end::SendingEndError;

type ProviderError<Security, ChannelCodingError, UserError> = SendingEndError<<Security as ApplySecurity>::Error, ChannelCodingError, UserError>;

/// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
pub struct SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
{
    pub multiplexer_access_point_packet_processing_functions: &'p [MultiplexerAccessPointPacketProcessingFunction<'c>],
    pub multiplexer_access_point_generation_functions: &'p [MultiplexerAccessPointGenerationFunction<'c>],
    pub multiplexer_access_point_multiplexing_functions: &'p [MultiplexerAccessPointMultiplexingFunction<'c>],
    pub virtual_channel_packet_processing_functions: &'p [VirtualChannelPacketProcessingFunction<'c>],
    pub virtual_channel_generation_functions: &'p mut [VirtualChannelGenerationFunction<'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>],
    pub virtual_channel_multiplexing_functions: &'p [VirtualChannelMultiplexingFunction<'c>],
    pub master_channel_multiplexing_function: Option<MasterChannelMultiplexingFunction<'c>>,
    pub all_frames_generation_function: AllFramesGenerationFunction<'c>,
    pub channel_coding: ChannelCoding,
    pub communications_operation_procedure_management_service_user: CommunicationsOperationProcedureManagementServiceUser,
    pub transfer_frame_buffer: &'p mut [u8],
}

impl<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser> SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
{
    /// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        multiplexer_access_point_packet_processing_functions: &'p [MultiplexerAccessPointPacketProcessingFunction<'c>],
        multiplexer_access_point_generation_functions: &'p [MultiplexerAccessPointGenerationFunction<'c>],
        multiplexer_access_point_multiplexing_functions: &'p [MultiplexerAccessPointMultiplexingFunction<'c>],
        virtual_channel_packet_processing_functions: &'p [VirtualChannelPacketProcessingFunction<'c>],
        virtual_channel_generation_functions: &'p mut [VirtualChannelGenerationFunction<'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>],
        virtual_channel_multiplexing_functions: &'p [VirtualChannelMultiplexingFunction<'c>],
        master_channel_multiplexing_function: Option<MasterChannelMultiplexingFunction<'c>>,
        all_frames_generation_function: AllFramesGenerationFunction<'c>,
        channel_coding: ChannelCoding,
        communications_operation_procedure_management_service_user: CommunicationsOperationProcedureManagementServiceUser,
        transfer_frame_buffer: &'p mut [u8],
    ) -> Self {
        Self {
            multiplexer_access_point_packet_processing_functions,
            multiplexer_access_point_generation_functions,
            multiplexer_access_point_multiplexing_functions,
            virtual_channel_packet_processing_functions,
            virtual_channel_generation_functions,
            virtual_channel_multiplexing_functions,
            master_channel_multiplexing_function,
            all_frames_generation_function,
            channel_coding,
            communications_operation_procedure_management_service_user,
            transfer_frame_buffer,
        }
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    fn virtual_channel_generation_function<ChannelCodingError, UserError>(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<usize, ProviderError<Security, ChannelCodingError, UserError>> {
        match self.virtual_channel_generation_functions.iter().position(|virtual_channel_generation_function| virtual_channel_generation_function.matches(global_virtual_channel_identifier)) {
            Some(index) => Ok(index),
            None => Err(SendingEndError::UnmanagedServiceAccessPoint),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.3 MAP Multiplexing Function
    fn multiplexer_access_point_multiplexing<'a, ChannelCodingError, UserError>(&self, frame_data_unit_request: FrameDataUnitRequest<'a, Parameters>) -> Result<FrameDataUnitRequest<'a, Parameters>, ProviderError<Security, ChannelCodingError, UserError>> {
        let multiplexer_access_point_multiplexing_function = match self.multiplexer_access_point_multiplexing_functions.iter().find(|multiplexer_access_point_multiplexing_function| multiplexer_access_point_multiplexing_function.matches(&frame_data_unit_request.global_virtual_channel_identifier)) {
            Some(multiplexer_access_point_multiplexing_function) => multiplexer_access_point_multiplexing_function,
            None => return Ok(frame_data_unit_request),
        };

        match multiplexer_access_point_multiplexing_function.multiplex(frame_data_unit_request) {
            Ok(frame_data_unit_request) => Ok(frame_data_unit_request),
            Err(multiplexer_access_point_multiplexing_function_error) => Err(SendingEndError::MultiplexerAccessPointMultiplexingFunctionError(multiplexer_access_point_multiplexing_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.6 Virtual Channel Multiplexing Function
    fn virtual_channel_multiplexing<'a, ChannelCodingError, UserError>(virtual_channel_multiplexing_functions: &[VirtualChannelMultiplexingFunction<'_>], master_channel_identifier: &MasterChannelIdentifier, transfer_frame: &'a mut [u8]) -> Result<&'a mut [u8], ProviderError<Security, ChannelCodingError, UserError>> {
        let virtual_channel_multiplexing_function = match virtual_channel_multiplexing_functions.iter().find(|virtual_channel_multiplexing_function| virtual_channel_multiplexing_function.matches(master_channel_identifier)) {
            Some(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
            None => return Ok(transfer_frame),
        };

        match virtual_channel_multiplexing_function.multiplex(transfer_frame) {
            Ok(transfer_frame) => Ok(transfer_frame),
            Err(virtual_channel_multiplexing_function_error) => Err(SendingEndError::VirtualChannelMultiplexingFunctionError(virtual_channel_multiplexing_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.7 Master Channel Multiplexing Function
    fn all_frames_generation<'a, ChannelCodingError, UserError>(master_channel_multiplexing_function: &Option<MasterChannelMultiplexingFunction<'_>>, all_frames_generation_function: &AllFramesGenerationFunction<'_>, transfer_frame: &'a mut [u8], repetitions: Option<u32>) -> Result<ChannelCodingRequest<'a>, ProviderError<Security, ChannelCodingError, UserError>> {
        let transfer_frame = match master_channel_multiplexing_function {
            Some(master_channel_multiplexing_function) => match master_channel_multiplexing_function.multiplex(transfer_frame) {
                Ok(transfer_frame) => transfer_frame,
                Err(master_channel_multiplexing_function_error) => return Err(SendingEndError::MasterChannelMultiplexingFunctionError(master_channel_multiplexing_function_error)),
            },
            None => transfer_frame,
        };

        match all_frames_generation_function.generate(transfer_frame, repetitions) {
            Ok(channel_coding_request) => Ok(channel_coding_request),
            Err(all_frames_generation_function_error) => Err(SendingEndError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.6 Virtual Channel Multiplexing Function
    fn transfer_frame<'a, ChannelCodingError, UserError>(transfer_frame_buffer: &'a mut [u8], transfer_frame: &[u8]) -> Result<&'a mut [u8], ProviderError<Security, ChannelCodingError, UserError>> {
        let transfer_frame_start = 0usize;
        let transfer_frame_end = transfer_frame.len();

        match transfer_frame_buffer.get_mut(transfer_frame_start..transfer_frame_end) {
            Some(transfer_frame_buffer) => {
                transfer_frame_buffer.copy_from_slice(transfer_frame);

                Ok(transfer_frame_buffer)
            },
            None => Err(SendingEndError::TransferFrameBufferTooSmall),
        }
    }

    /// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
    fn response_type(transfer_frame_type: TransferFrameType, accepted: bool) -> ResponseType {
        match (transfer_frame_type, accepted) {
            (TransferFrameType::TypeAD, true) => ResponseType::AdAccept,
            (TransferFrameType::TypeAD, false) => ResponseType::AdReject,
            (TransferFrameType::TypeBC, true) => ResponseType::BcAccept,
            (TransferFrameType::TypeBC, false) => ResponseType::BcReject,
            (TransferFrameType::TypeBD, true) => ResponseType::BdAccept,
            (TransferFrameType::TypeBD, false) => ResponseType::BdReject,
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
    fn generate_sync<ChannelCodingError, UserError>(&mut self, index: usize, virtual_channel_generation_function_input: &VirtualChannelGenerationFunctionInput<'_, Parameters>) -> Result<(), ProviderError<Security, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
        CommunicationsOperationProcedureManagementServiceUser: SyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
    {
        let virtual_channel_multiplexing_functions = self.virtual_channel_multiplexing_functions;

        let virtual_channel_generation_function = match self.virtual_channel_generation_functions.get_mut(index) {
            Some(virtual_channel_generation_function) => virtual_channel_generation_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let master_channel_identifier = virtual_channel_generation_function.global_virtual_channel_identifier().master_channel_identifier;

        let mut result = match virtual_channel_generation_function.generate(virtual_channel_generation_function_input) {
            Ok(()) => Ok(()),
            Err(virtual_channel_generation_function_error) => Err(SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
        };

        loop {
            let response_type = match virtual_channel_generation_function.output() {
                Ok(Some(VirtualChannelGenerationFunctionOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))) => {
                    if let Err(user_error) = SyncSender::send(&mut self.communications_operation_procedure_management_service_user, &communications_operation_procedure_notification) {
                        first_error(&mut result, SendingEndError::UserError(user_error));
                    }

                    continue;
                },
                Ok(Some(VirtualChannelGenerationFunctionOutput::TransferFrame { transfer_frame, transfer_frame_type, repetitions })) => {
                    let delivered = match Self::virtual_channel_multiplexing(virtual_channel_multiplexing_functions, &master_channel_identifier, transfer_frame) {
                        Ok(transfer_frame) => match Self::all_frames_generation(&self.master_channel_multiplexing_function, &self.all_frames_generation_function, transfer_frame, repetitions) {
                            Ok(channel_coding_request) => match SyncSender::send(&mut self.channel_coding, &channel_coding_request) {
                                Ok(()) => Ok(()),
                                Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
                            },
                            Err(sending_end_error) => Err(sending_end_error),
                        },
                        Err(sending_end_error) => Err(sending_end_error),
                    };

                    let response_type = Self::response_type(transfer_frame_type, delivered.is_ok());

                    if let Err(sending_end_error) = delivered {
                        first_error(&mut result, sending_end_error);
                    }

                    response_type
                },
                Ok(None) => break,
                Err(virtual_channel_generation_function_error) => {
                    first_error(&mut result, SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error));

                    break;
                },
            };

            if let Err(virtual_channel_generation_function_error) = virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::Response(response_type)) {
                first_error(&mut result, SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error));
            }
        }

        result
    }

    /// CCSDS 232.0-B-4 - 4.3.3 MAP Multiplexing Function
    fn frame_data_unit_sync<ChannelCodingError, UserError>(&mut self, frame_data_unit_request: FrameDataUnitRequest<'_, Parameters>) -> Result<(), ProviderError<Security, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
        CommunicationsOperationProcedureManagementServiceUser: SyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
    {
        let frame_data_unit_request = match self.multiplexer_access_point_multiplexing(frame_data_unit_request) {
            Ok(frame_data_unit_request) => frame_data_unit_request,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let index = match self.virtual_channel_generation_function(&frame_data_unit_request.global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        self.generate_sync(index, &VirtualChannelGenerationFunctionInput::FrameDataUnitRequest(frame_data_unit_request))
    }

    /// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
    pub fn communications_link_control_word_arrived_sync<ChannelCodingError, UserError>(&mut self, master_channel_identifier: MasterChannelIdentifier, communications_link_control_word: &[u8]) -> Result<(), ProviderError<Security, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
        CommunicationsOperationProcedureManagementServiceUser: SyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
    {
        let mut result = Ok(());

        for index in 0..self.virtual_channel_generation_functions.len() {
            if let Err(sending_end_error) = self.generate_sync(index, &VirtualChannelGenerationFunctionInput::CommunicationsLinkControlWord { master_channel_identifier, communications_link_control_word }) {
                first_error(&mut result, sending_end_error);
            }
        }

        result
    }

    /// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
    pub fn timer_expired_sync<ChannelCodingError, UserError>(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<(), ProviderError<Security, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
        CommunicationsOperationProcedureManagementServiceUser: SyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
    {
        let index = match self.virtual_channel_generation_function(global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        self.generate_sync(index, &VirtualChannelGenerationFunctionInput::TimerExpired)
    }

    /// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
    async fn generate_async<ChannelCodingError, UserError>(&mut self, index: usize, virtual_channel_generation_function_input: &VirtualChannelGenerationFunctionInput<'_, Parameters>) -> Result<(), ProviderError<Security, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
        CommunicationsOperationProcedureManagementServiceUser: AsyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
    {
        let virtual_channel_multiplexing_functions = self.virtual_channel_multiplexing_functions;

        let virtual_channel_generation_function = match self.virtual_channel_generation_functions.get_mut(index) {
            Some(virtual_channel_generation_function) => virtual_channel_generation_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let master_channel_identifier = virtual_channel_generation_function.global_virtual_channel_identifier().master_channel_identifier;

        let mut result = match virtual_channel_generation_function.generate(virtual_channel_generation_function_input) {
            Ok(()) => Ok(()),
            Err(virtual_channel_generation_function_error) => Err(SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
        };

        loop {
            let response_type = match virtual_channel_generation_function.output() {
                Ok(Some(VirtualChannelGenerationFunctionOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))) => {
                    if let Err(user_error) = AsyncSender::send(&mut self.communications_operation_procedure_management_service_user, &communications_operation_procedure_notification).await {
                        first_error(&mut result, SendingEndError::UserError(user_error));
                    }

                    continue;
                },
                Ok(Some(VirtualChannelGenerationFunctionOutput::TransferFrame { transfer_frame, transfer_frame_type, repetitions })) => {
                    let delivered = match Self::virtual_channel_multiplexing(virtual_channel_multiplexing_functions, &master_channel_identifier, transfer_frame) {
                        Ok(transfer_frame) => match Self::all_frames_generation(&self.master_channel_multiplexing_function, &self.all_frames_generation_function, transfer_frame, repetitions) {
                            Ok(channel_coding_request) => match AsyncSender::send(&mut self.channel_coding, &channel_coding_request).await {
                                Ok(()) => Ok(()),
                                Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
                            },
                            Err(sending_end_error) => Err(sending_end_error),
                        },
                        Err(sending_end_error) => Err(sending_end_error),
                    };

                    let response_type = Self::response_type(transfer_frame_type, delivered.is_ok());

                    if let Err(sending_end_error) = delivered {
                        first_error(&mut result, sending_end_error);
                    }

                    response_type
                },
                Ok(None) => break,
                Err(virtual_channel_generation_function_error) => {
                    first_error(&mut result, SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error));

                    break;
                },
            };

            if let Err(virtual_channel_generation_function_error) = virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::Response(response_type)) {
                first_error(&mut result, SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error));
            }
        }

        result
    }

    /// CCSDS 232.0-B-4 - 4.3.3 MAP Multiplexing Function
    async fn frame_data_unit_async<ChannelCodingError, UserError>(&mut self, frame_data_unit_request: FrameDataUnitRequest<'_, Parameters>) -> Result<(), ProviderError<Security, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
        CommunicationsOperationProcedureManagementServiceUser: AsyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
    {
        let frame_data_unit_request = match self.multiplexer_access_point_multiplexing(frame_data_unit_request) {
            Ok(frame_data_unit_request) => frame_data_unit_request,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let index = match self.virtual_channel_generation_function(&frame_data_unit_request.global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        self.generate_async(index, &VirtualChannelGenerationFunctionInput::FrameDataUnitRequest(frame_data_unit_request)).await
    }

    /// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
    pub async fn communications_link_control_word_arrived_async<ChannelCodingError, UserError>(&mut self, master_channel_identifier: MasterChannelIdentifier, communications_link_control_word: &[u8]) -> Result<(), ProviderError<Security, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
        CommunicationsOperationProcedureManagementServiceUser: AsyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
    {
        let mut result = Ok(());

        for index in 0..self.virtual_channel_generation_functions.len() {
            if let Err(sending_end_error) = self.generate_async(index, &VirtualChannelGenerationFunctionInput::CommunicationsLinkControlWord { master_channel_identifier, communications_link_control_word }).await {
                first_error(&mut result, sending_end_error);
            }
        }

        result
    }

    /// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
    pub async fn timer_expired_async<ChannelCodingError, UserError>(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<(), ProviderError<Security, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
        CommunicationsOperationProcedureManagementServiceUser: AsyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
    {
        let index = match self.virtual_channel_generation_function(global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        self.generate_async(index, &VirtualChannelGenerationFunctionInput::TimerExpired).await
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> SyncSender<MultiplexerAccessPointPacketRequest<'r, Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: SyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 232.0-B-4 - 3.3.3.2.4 Effect On Receipt
    fn send(&mut self, multiplexer_access_point_packet_request: &MultiplexerAccessPointPacketRequest<'r, Parameters>) -> Result<(), Self::Error> {
        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: multiplexer_access_point_packet_request.global_virtual_channel_identifier, multiplexer_access_point_identifier: multiplexer_access_point_packet_request.multiplexer_access_point_identifier };

        let multiplexer_access_point_packet_processing_function = match self.multiplexer_access_point_packet_processing_functions.iter().find(|multiplexer_access_point_packet_processing_function| multiplexer_access_point_packet_processing_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_packet_processing_function) => multiplexer_access_point_packet_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let frame_data_unit_requests = match multiplexer_access_point_packet_processing_function.process(multiplexer_access_point_packet_request) {
            Ok(frame_data_unit_requests) => frame_data_unit_requests,
            Err(multiplexer_access_point_packet_processing_function_error) => return Err(SendingEndError::MultiplexerAccessPointPacketProcessingFunctionError(multiplexer_access_point_packet_processing_function_error)),
        };

        for frame_data_unit_request in frame_data_unit_requests {
            if let Err(sending_end_error) = self.frame_data_unit_sync(frame_data_unit_request) {
                return Err(sending_end_error);
            }
        }

        Ok(())
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> AsyncSender<MultiplexerAccessPointPacketRequest<'r, Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: AsyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 232.0-B-4 - 3.3.3.2.4 Effect On Receipt
    async fn send(&mut self, multiplexer_access_point_packet_request: &MultiplexerAccessPointPacketRequest<'r, Parameters>) -> Result<(), Self::Error> {
        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: multiplexer_access_point_packet_request.global_virtual_channel_identifier, multiplexer_access_point_identifier: multiplexer_access_point_packet_request.multiplexer_access_point_identifier };

        let multiplexer_access_point_packet_processing_function = match self.multiplexer_access_point_packet_processing_functions.iter().find(|multiplexer_access_point_packet_processing_function| multiplexer_access_point_packet_processing_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_packet_processing_function) => multiplexer_access_point_packet_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let frame_data_unit_requests = match multiplexer_access_point_packet_processing_function.process(multiplexer_access_point_packet_request) {
            Ok(frame_data_unit_requests) => frame_data_unit_requests,
            Err(multiplexer_access_point_packet_processing_function_error) => return Err(SendingEndError::MultiplexerAccessPointPacketProcessingFunctionError(multiplexer_access_point_packet_processing_function_error)),
        };

        for frame_data_unit_request in frame_data_unit_requests {
            if let Err(sending_end_error) = self.frame_data_unit_async(frame_data_unit_request).await {
                return Err(sending_end_error);
            }
        }

        Ok(())
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> SyncSender<VirtualChannelPacketRequest<'r, Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: SyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 232.0-B-4 - 3.4.3.2.4 Effect On Receipt
    fn send(&mut self, virtual_channel_packet_request: &VirtualChannelPacketRequest<'r, Parameters>) -> Result<(), Self::Error> {
        let virtual_channel_packet_processing_function = match self.virtual_channel_packet_processing_functions.iter().find(|virtual_channel_packet_processing_function| virtual_channel_packet_processing_function.matches(&virtual_channel_packet_request.global_virtual_channel_identifier)) {
            Some(virtual_channel_packet_processing_function) => virtual_channel_packet_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let frame_data_unit_request = match virtual_channel_packet_processing_function.process(virtual_channel_packet_request) {
            Ok(frame_data_unit_request) => frame_data_unit_request,
            Err(virtual_channel_packet_processing_function_error) => return Err(SendingEndError::VirtualChannelPacketProcessingFunctionError(virtual_channel_packet_processing_function_error)),
        };

        let index = match self.virtual_channel_generation_function(&frame_data_unit_request.global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        self.generate_sync(index, &VirtualChannelGenerationFunctionInput::FrameDataUnitRequest(frame_data_unit_request))
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> AsyncSender<VirtualChannelPacketRequest<'r, Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: AsyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 232.0-B-4 - 3.4.3.2.4 Effect On Receipt
    async fn send(&mut self, virtual_channel_packet_request: &VirtualChannelPacketRequest<'r, Parameters>) -> Result<(), Self::Error> {
        let virtual_channel_packet_processing_function = match self.virtual_channel_packet_processing_functions.iter().find(|virtual_channel_packet_processing_function| virtual_channel_packet_processing_function.matches(&virtual_channel_packet_request.global_virtual_channel_identifier)) {
            Some(virtual_channel_packet_processing_function) => virtual_channel_packet_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let frame_data_unit_request = match virtual_channel_packet_processing_function.process(virtual_channel_packet_request) {
            Ok(frame_data_unit_request) => frame_data_unit_request,
            Err(virtual_channel_packet_processing_function_error) => return Err(SendingEndError::VirtualChannelPacketProcessingFunctionError(virtual_channel_packet_processing_function_error)),
        };

        let index = match self.virtual_channel_generation_function(&frame_data_unit_request.global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        self.generate_async(index, &VirtualChannelGenerationFunctionInput::FrameDataUnitRequest(frame_data_unit_request)).await
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> SyncSender<MultiplexerAccessPointAccessRequest<'r, Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: SyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 232.0-B-4 - 3.5.3.2.4 Effect On Receipt
    fn send(&mut self, multiplexer_access_point_access_request: &MultiplexerAccessPointAccessRequest<'r, Parameters>) -> Result<(), Self::Error> {
        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: multiplexer_access_point_access_request.global_virtual_channel_identifier, multiplexer_access_point_identifier: multiplexer_access_point_access_request.multiplexer_access_point_identifier };

        let multiplexer_access_point_generation_function = match self.multiplexer_access_point_generation_functions.iter().find(|multiplexer_access_point_generation_function| multiplexer_access_point_generation_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_generation_function) => multiplexer_access_point_generation_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let frame_data_unit_requests = match multiplexer_access_point_generation_function.generate(multiplexer_access_point_access_request) {
            Ok(frame_data_unit_requests) => frame_data_unit_requests,
            Err(multiplexer_access_point_generation_function_error) => return Err(SendingEndError::MultiplexerAccessPointGenerationFunctionError(multiplexer_access_point_generation_function_error)),
        };

        for frame_data_unit_request in frame_data_unit_requests {
            if let Err(sending_end_error) = self.frame_data_unit_sync(frame_data_unit_request) {
                return Err(sending_end_error);
            }
        }

        Ok(())
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> AsyncSender<MultiplexerAccessPointAccessRequest<'r, Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: AsyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 232.0-B-4 - 3.5.3.2.4 Effect On Receipt
    async fn send(&mut self, multiplexer_access_point_access_request: &MultiplexerAccessPointAccessRequest<'r, Parameters>) -> Result<(), Self::Error> {
        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: multiplexer_access_point_access_request.global_virtual_channel_identifier, multiplexer_access_point_identifier: multiplexer_access_point_access_request.multiplexer_access_point_identifier };

        let multiplexer_access_point_generation_function = match self.multiplexer_access_point_generation_functions.iter().find(|multiplexer_access_point_generation_function| multiplexer_access_point_generation_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_generation_function) => multiplexer_access_point_generation_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let frame_data_unit_requests = match multiplexer_access_point_generation_function.generate(multiplexer_access_point_access_request) {
            Ok(frame_data_unit_requests) => frame_data_unit_requests,
            Err(multiplexer_access_point_generation_function_error) => return Err(SendingEndError::MultiplexerAccessPointGenerationFunctionError(multiplexer_access_point_generation_function_error)),
        };

        for frame_data_unit_request in frame_data_unit_requests {
            if let Err(sending_end_error) = self.frame_data_unit_async(frame_data_unit_request).await {
                return Err(sending_end_error);
            }
        }

        Ok(())
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> SyncSender<VirtualChannelAccessRequest<'r, Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: SyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 232.0-B-4 - 3.6.3.2.4 Effect On Receipt
    fn send(&mut self, virtual_channel_access_request: &VirtualChannelAccessRequest<'r, Parameters>) -> Result<(), Self::Error> {
        let index = match self.virtual_channel_generation_function(&virtual_channel_access_request.global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        self.generate_sync(index, &VirtualChannelGenerationFunctionInput::VirtualChannelAccessRequest(virtual_channel_access_request))
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> AsyncSender<VirtualChannelAccessRequest<'r, Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: AsyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 232.0-B-4 - 3.6.3.2.4 Effect On Receipt
    async fn send(&mut self, virtual_channel_access_request: &VirtualChannelAccessRequest<'r, Parameters>) -> Result<(), Self::Error> {
        let index = match self.virtual_channel_generation_function(&virtual_channel_access_request.global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        self.generate_async(index, &VirtualChannelGenerationFunctionInput::VirtualChannelAccessRequest(virtual_channel_access_request)).await
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> SyncSender<VirtualChannelFrameRequest<'r>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: SyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 232.0-B-4 - 3.7.3.2.4 Effect On Receipt
    fn send(&mut self, virtual_channel_frame_request: &VirtualChannelFrameRequest<'r>) -> Result<(), Self::Error> {
        let transfer_frame = match Self::transfer_frame(&mut *self.transfer_frame_buffer, virtual_channel_frame_request.frame.buffer) {
            Ok(transfer_frame) => transfer_frame,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let transfer_frame = match Self::virtual_channel_multiplexing(self.virtual_channel_multiplexing_functions, &virtual_channel_frame_request.global_virtual_channel_identifier.master_channel_identifier, transfer_frame) {
            Ok(transfer_frame) => transfer_frame,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let channel_coding_request = match Self::all_frames_generation(&self.master_channel_multiplexing_function, &self.all_frames_generation_function, transfer_frame, None) {
            Ok(channel_coding_request) => channel_coding_request,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        match SyncSender::send(&mut self.channel_coding, &channel_coding_request) {
            Ok(()) => Ok(()),
            Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
        }
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> AsyncSender<VirtualChannelFrameRequest<'r>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: AsyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 232.0-B-4 - 3.7.3.2.4 Effect On Receipt
    async fn send(&mut self, virtual_channel_frame_request: &VirtualChannelFrameRequest<'r>) -> Result<(), Self::Error> {
        let transfer_frame = match Self::transfer_frame(&mut *self.transfer_frame_buffer, virtual_channel_frame_request.frame.buffer) {
            Ok(transfer_frame) => transfer_frame,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let transfer_frame = match Self::virtual_channel_multiplexing(self.virtual_channel_multiplexing_functions, &virtual_channel_frame_request.global_virtual_channel_identifier.master_channel_identifier, transfer_frame) {
            Ok(transfer_frame) => transfer_frame,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let channel_coding_request = match Self::all_frames_generation(&self.master_channel_multiplexing_function, &self.all_frames_generation_function, transfer_frame, None) {
            Ok(channel_coding_request) => channel_coding_request,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        match AsyncSender::send(&mut self.channel_coding, &channel_coding_request).await {
            Ok(()) => Ok(()),
            Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
        }
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> SyncSender<MasterChannelFrameRequest<'r>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: SyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 232.0-B-4 - 3.8.3.2.4 Effect On Receipt
    fn send(&mut self, master_channel_frame_request: &MasterChannelFrameRequest<'r>) -> Result<(), Self::Error> {
        let transfer_frame = match Self::transfer_frame(&mut *self.transfer_frame_buffer, master_channel_frame_request.frame.buffer) {
            Ok(transfer_frame) => transfer_frame,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let channel_coding_request = match Self::all_frames_generation(&self.master_channel_multiplexing_function, &self.all_frames_generation_function, transfer_frame, None) {
            Ok(channel_coding_request) => channel_coding_request,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        match SyncSender::send(&mut self.channel_coding, &channel_coding_request) {
            Ok(()) => Ok(()),
            Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
        }
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> AsyncSender<MasterChannelFrameRequest<'r>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: AsyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 232.0-B-4 - 3.8.3.2.4 Effect On Receipt
    async fn send(&mut self, master_channel_frame_request: &MasterChannelFrameRequest<'r>) -> Result<(), Self::Error> {
        let transfer_frame = match Self::transfer_frame(&mut *self.transfer_frame_buffer, master_channel_frame_request.frame.buffer) {
            Ok(transfer_frame) => transfer_frame,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let channel_coding_request = match Self::all_frames_generation(&self.master_channel_multiplexing_function, &self.all_frames_generation_function, transfer_frame, None) {
            Ok(channel_coding_request) => channel_coding_request,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        match AsyncSender::send(&mut self.channel_coding, &channel_coding_request).await {
            Ok(()) => Ok(()),
            Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
        }
    }
}

impl<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> SyncSender<DirectiveRequest<Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: SyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 232.0-B-4 - 3.9.3.2.4 Effect On Receipt
    fn send(&mut self, directive_request: &DirectiveRequest<Parameters>) -> Result<(), Self::Error> {
        let index = match self.virtual_channel_generation_function(&directive_request.global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let directive_request = DirectiveRequest { global_virtual_channel_identifier: directive_request.global_virtual_channel_identifier, directive_identifier: directive_request.directive_identifier, directive_type: directive_request.directive_type };

        self.generate_sync(index, &VirtualChannelGenerationFunctionInput::DirectiveRequest(directive_request))
    }
}

impl<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> AsyncSender<DirectiveRequest<Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: AsyncSender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 232.0-B-4 - 3.9.3.2.4 Effect On Receipt
    async fn send(&mut self, directive_request: &DirectiveRequest<Parameters>) -> Result<(), Self::Error> {
        let index = match self.virtual_channel_generation_function(&directive_request.global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let directive_request = DirectiveRequest { global_virtual_channel_identifier: directive_request.global_virtual_channel_identifier, directive_identifier: directive_request.directive_identifier, directive_type: directive_request.directive_type };

        self.generate_async(index, &VirtualChannelGenerationFunctionInput::DirectiveRequest(directive_request)).await
    }
}

/// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
fn first_error<Error>(result: &mut Result<(), Error>, error: Error) {
    if result.is_ok() {
        *result = Err(error);
    }
}

#[cfg(test)]
mod test {
    use ccsds_cop1_rs::service::asynchronous_notification::NotificationType as AsynchronousNotificationType;
    use ccsds_cop1_rs::service::asynchronous_notification::ReasonCode;
    use ccsds_cop1_rs::service::transfer_notification::NotificationType as TransferNotificationType;
    use ccsds_io_rs::async_sender::AsyncSender;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::test::block_on;
    use crate::function::test::transfer_frame;
    use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
    use crate::function::virtual_channel_generation_function::FrameDataUnitNotifyIndication;
    use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
    use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;
    use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH;
    use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1;
    use crate::protocol_data_unit::communications_link_control_word::communications_link_control_word_mut::CommunicationsLinkControlWordMut;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
    use crate::service::MasterChannelIdentifier;
    use crate::service::ServiceType;
    use crate::service::communications_operation_procedure_management_service::async_notify_indication::AsyncNotifyIndication;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
    use crate::service::sending_end::SendingEndError;
    use crate::service::test::SERVICE_DATA_UNIT_IDENTIFIER;
    use crate::service::test::TestParameters;
    use crate::service::test::expect;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::loopback_fixture;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
    use crate::service_data_unit::multiplexer_access_point_service_data_unit::multiplexer_access_point_service_data_unit::MultiplexerAccessPointServiceDataUnit;
    use crate::service_data_unit::packet::packet::Packet;
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

    fn virtual_channel_access_request(virtual_channel_identifier: u8, data: &[u8], service_type: ServiceType) -> VirtualChannelAccessRequest<'_, TestParameters> {
        VirtualChannelAccessRequest {
            virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(data),
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier),
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            service_type,
        }
    }

    fn communications_link_control_word(virtual_channel_identifier: u8, report_value: u8) -> [u8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH] {
        let mut buffer = [0u8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH];
        let mut communications_link_control_word = expect(CommunicationsLinkControlWordMut::new(&mut buffer));

        assert_eq!(communications_link_control_word.set_communications_operation_procedure_in_effect(COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1), Ok(()));
        assert_eq!(communications_link_control_word.set_virtual_channel_identification(virtual_channel_identifier), Ok(()));
        communications_link_control_word.set_report_value(report_value);
        buffer
    }

    fn master_channel_identifier(spacecraft_identifier: u16) -> MasterChannelIdentifier {
        global_virtual_channel_identifier(spacecraft_identifier, 0).master_channel_identifier
    }

    #[test]
    fn rejects_unmanaged_service_access_points() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        loopback_fixture!(sending_end, receiving_end, &master_channel_frame_service_access_points);

        let data = [1u8, 2];
        let packet = crate::function::test::space_packet::<8>(0x11);
        let virtual_channel_access_request = virtual_channel_access_request(5, &data, ServiceType::Expedited);
        let multiplexer_access_point_packet_request = MultiplexerAccessPointPacketRequest { packet: Packet::new(&packet), global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), multiplexer_access_point_identifier: 6, packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };
        let multiplexer_access_point_access_request = MultiplexerAccessPointAccessRequest { multiplexer_access_point_service_data_unit: MultiplexerAccessPointServiceDataUnit::new(&data), global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), multiplexer_access_point_identifier: 5, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };
        let virtual_channel_packet_request = VirtualChannelPacketRequest { packet: Packet::new(&packet), global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };

        assert_eq!(SyncSender::send(&mut sending_end, &virtual_channel_access_request), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(AsyncSender::send(&mut sending_end, &virtual_channel_access_request)), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(SyncSender::send(&mut sending_end, &multiplexer_access_point_packet_request), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(SyncSender::send(&mut sending_end, &multiplexer_access_point_access_request), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(SyncSender::send(&mut sending_end, &virtual_channel_packet_request), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.timer_expired_sync(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 5)), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(sending_end.timer_expired_async(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 5))), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.channel_coding.count, 0);
        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    #[test]
    fn rejects_unmanaged_transfer_frames() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        loopback_fixture!(sending_end, receiving_end, &master_channel_frame_service_access_points);

        let unmanaged_virtual_channel = transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 9, true);
        let unmanaged_spacecraft = transfer_frame::<12>(0x2B, 1, true);
        let virtual_channel_frame_request = VirtualChannelFrameRequest { frame: expect(TcTransferFrame::new(&unmanaged_virtual_channel, true)), global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 9) };
        let master_channel_frame_request = MasterChannelFrameRequest { frame: expect(TcTransferFrame::new(&unmanaged_spacecraft, true)), master_channel_identifier: master_channel_identifier(0x2B) };

        assert!(matches!(SyncSender::send(&mut sending_end, &virtual_channel_frame_request), Err(SendingEndError::VirtualChannelMultiplexingFunctionError(VirtualChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint))));
        assert!(matches!(block_on(AsyncSender::send(&mut sending_end, &master_channel_frame_request)), Err(SendingEndError::MasterChannelMultiplexingFunctionError(MasterChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint))));
        assert_eq!(sending_end.channel_coding.count, 0);
        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    #[test]
    fn rejects_frames_on_channel_coding_failure() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        loopback_fixture!(sending_end, receiving_end, &master_channel_frame_service_access_points);

        let data = [1u8, 2];
        let virtual_channel_access_request = virtual_channel_access_request(4, &data, ServiceType::SequenceControlled);

        sending_end.channel_coding.failing = true;

        assert_eq!(SyncSender::send(&mut sending_end, &virtual_channel_access_request), Err(SendingEndError::ChannelCodingError(())));
        assert!(sending_end.communications_operation_procedure_management_service_user.contains(&CommunicationsOperationProcedureNotification::AsyncNotifyIndication(AsyncNotifyIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4), notification_type: AsynchronousNotificationType::Alert(ReasonCode::LowerLayerInterface) })));
        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    fn assert_frame_operation_procedure_events(asynchronous: bool) {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        loopback_fixture!(sending_end, receiving_end, &master_channel_frame_service_access_points);

        let data = [1u8, 2];
        let virtual_channel_access_request = virtual_channel_access_request(4, &data, ServiceType::SequenceControlled);
        let global_virtual_channel_identifier = global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4);
        let communications_link_control_word = communications_link_control_word(4, 1);

        let results = if asynchronous {
            [
                block_on(AsyncSender::send(&mut sending_end, &virtual_channel_access_request)),
                block_on(sending_end.timer_expired_async(&global_virtual_channel_identifier)),
                block_on(sending_end.communications_link_control_word_arrived_async(global_virtual_channel_identifier.master_channel_identifier, &communications_link_control_word)),
            ]
        } else {
            [
                SyncSender::send(&mut sending_end, &virtual_channel_access_request),
                sending_end.timer_expired_sync(&global_virtual_channel_identifier),
                sending_end.communications_link_control_word_arrived_sync(global_virtual_channel_identifier.master_channel_identifier, &communications_link_control_word),
            ]
        };

        assert_eq!(results, [Ok(()), Ok(()), Ok(())]);
        assert_eq!(sending_end.channel_coding.count, 2);
        assert!(sending_end.communications_operation_procedure_management_service_user.contains(&CommunicationsOperationProcedureNotification::FrameDataUnitNotifyIndication(FrameDataUnitNotifyIndication { global_virtual_channel_identifier, multiplexer_access_point_identifier: None, service_data_unit_identifier: Some(SERVICE_DATA_UNIT_IDENTIFIER), service_type: ServiceType::SequenceControlled, notification_type: TransferNotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit })));
        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    #[test]
    fn handles_frame_operation_procedure_events_synchronously() {
        assert_frame_operation_procedure_events(false);
    }

    #[test]
    fn handles_frame_operation_procedure_events_asynchronously() {
        assert_frame_operation_procedure_events(true);
    }
}
