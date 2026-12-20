use ccsds_cop1_rs::function::Timer;
use ccsds_cop1_rs::service::response::ResponseType;

use crate::function::ApplySecurity;
use crate::function::ChannelCodingRequest;
use crate::function::FrameDataUnitRequest;
use crate::function::FrameDataUnitRequests;
use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction;
use crate::function::multiplexer_access_point_generation_function::multiplexer_access_point_generation_function::MultiplexerAccessPointGenerationFunction;
use crate::function::multiplexer_access_point_multiplexing_function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunction;
use crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunction;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionInput;
use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::GeneratedOutput;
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
pub use crate::service::sending_end::SendingEndOutput;

type ProviderError<Security> = SendingEndError<<Security as ApplySecurity>::Error>;

/// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
pub struct SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>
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
}

impl<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security> SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>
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
        }
    }

    /// CCSDS 232.0-B-4 - 3.3.3.2.4 Effect On Receipt
    pub fn multiplexer_access_point_packet_request<'e, 'r, PacketBuffer: AsRef<[u8]>>(&'e mut self, multiplexer_access_point_packet_request: &'r MultiplexerAccessPointPacketRequest<PacketBuffer, Parameters>) -> Result<SendingEndOutputs<'e, 'r, 'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: multiplexer_access_point_packet_request.global_virtual_channel_identifier, multiplexer_access_point_identifier: multiplexer_access_point_packet_request.multiplexer_access_point_identifier };

        let multiplexer_access_point_packet_processing_function = match self.multiplexer_access_point_packet_processing_functions.iter().find(|multiplexer_access_point_packet_processing_function| multiplexer_access_point_packet_processing_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_packet_processing_function) => multiplexer_access_point_packet_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        match multiplexer_access_point_packet_processing_function.process(multiplexer_access_point_packet_request) {
            Ok(frame_data_unit_requests) => Ok(SendingEndOutputs::new(self, Some(PendingInput::FrameDataUnitRequests(frame_data_unit_requests)), None)),
            Err(multiplexer_access_point_packet_processing_function_error) => Err(SendingEndError::MultiplexerAccessPointPacketProcessingFunctionError(multiplexer_access_point_packet_processing_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 3.4.3.2.4 Effect On Receipt
    pub fn virtual_channel_packet_request<'e, 'r, PacketBuffer: AsRef<[u8]>>(&'e mut self, virtual_channel_packet_request: &'r VirtualChannelPacketRequest<PacketBuffer, Parameters>) -> Result<SendingEndOutputs<'e, 'r, 'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        let virtual_channel_packet_processing_function = match self.virtual_channel_packet_processing_functions.iter().find(|virtual_channel_packet_processing_function| virtual_channel_packet_processing_function.matches(&virtual_channel_packet_request.global_virtual_channel_identifier)) {
            Some(virtual_channel_packet_processing_function) => virtual_channel_packet_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let frame_data_unit_request = match virtual_channel_packet_processing_function.process(virtual_channel_packet_request) {
            Ok(frame_data_unit_request) => frame_data_unit_request,
            Err(virtual_channel_packet_processing_function_error) => return Err(SendingEndError::VirtualChannelPacketProcessingFunctionError(virtual_channel_packet_processing_function_error)),
        };

        let global_virtual_channel_identifier = frame_data_unit_request.global_virtual_channel_identifier;

        self.virtual_channel_generation(&global_virtual_channel_identifier, &VirtualChannelGenerationFunctionInput::FrameDataUnitRequest(frame_data_unit_request))
    }

    /// CCSDS 232.0-B-4 - 3.5.3.2.4 Effect On Receipt
    pub fn multiplexer_access_point_access_request<'e, 'r, MultiplexerAccessPointServiceDataUnitBuffer: AsRef<[u8]>>(&'e mut self, multiplexer_access_point_access_request: &'r MultiplexerAccessPointAccessRequest<MultiplexerAccessPointServiceDataUnitBuffer, Parameters>) -> Result<SendingEndOutputs<'e, 'r, 'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: multiplexer_access_point_access_request.global_virtual_channel_identifier, multiplexer_access_point_identifier: multiplexer_access_point_access_request.multiplexer_access_point_identifier };

        let multiplexer_access_point_generation_function = match self.multiplexer_access_point_generation_functions.iter().find(|multiplexer_access_point_generation_function| multiplexer_access_point_generation_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_generation_function) => multiplexer_access_point_generation_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        match multiplexer_access_point_generation_function.generate(multiplexer_access_point_access_request) {
            Ok(frame_data_unit_requests) => Ok(SendingEndOutputs::new(self, Some(PendingInput::FrameDataUnitRequests(frame_data_unit_requests)), None)),
            Err(multiplexer_access_point_generation_function_error) => Err(SendingEndError::MultiplexerAccessPointGenerationFunctionError(multiplexer_access_point_generation_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 3.6.3.2.4 Effect On Receipt
    pub fn virtual_channel_access_request<'e, 'r, VirtualChannelAccessServiceDataUnitBuffer: AsRef<[u8]>>(&'e mut self, virtual_channel_access_request: &'r VirtualChannelAccessRequest<VirtualChannelAccessServiceDataUnitBuffer, Parameters>) -> Result<SendingEndOutputs<'e, 'r, 'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        let virtual_channel_access_request = VirtualChannelAccessRequest {
            virtual_channel_access_service_data_unit: virtual_channel_access_request.virtual_channel_access_service_data_unit.as_ref(),
            global_virtual_channel_identifier: virtual_channel_access_request.global_virtual_channel_identifier,
            service_data_unit_identifier: virtual_channel_access_request.service_data_unit_identifier,
            service_type: virtual_channel_access_request.service_type,
        };

        let global_virtual_channel_identifier = virtual_channel_access_request.global_virtual_channel_identifier;

        self.virtual_channel_generation(&global_virtual_channel_identifier, &VirtualChannelGenerationFunctionInput::VirtualChannelAccessRequest(virtual_channel_access_request))
    }

    /// CCSDS 232.0-B-4 - 3.7.3.2.4 Effect On Receipt
    pub fn virtual_channel_frame_request<'a, TcTransferFrameBuffer: AsRef<[u8]>>(&self, virtual_channel_frame_request: &VirtualChannelFrameRequest<TcTransferFrameBuffer>, transfer_frame_buffer: &'a mut [u8]) -> Result<ChannelCodingRequest<'a>, ProviderError<Security>> {
        let transfer_frame = match Self::transfer_frame(transfer_frame_buffer, virtual_channel_frame_request.frame.as_ref()) {
            Ok(transfer_frame) => transfer_frame,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let transfer_frame = match Self::virtual_channel_multiplexing(self.virtual_channel_multiplexing_functions, &virtual_channel_frame_request.global_virtual_channel_identifier.master_channel_identifier, transfer_frame) {
            Ok(transfer_frame) => transfer_frame,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        Self::all_frames_generation(&self.master_channel_multiplexing_function, &self.all_frames_generation_function, transfer_frame, None)
    }

    /// CCSDS 232.0-B-4 - 3.8.3.2.4 Effect On Receipt
    pub fn master_channel_frame_request<'a, TcTransferFrameBuffer: AsRef<[u8]>>(&self, master_channel_frame_request: &MasterChannelFrameRequest<TcTransferFrameBuffer>, transfer_frame_buffer: &'a mut [u8]) -> Result<ChannelCodingRequest<'a>, ProviderError<Security>> {
        let transfer_frame = match Self::transfer_frame(transfer_frame_buffer, master_channel_frame_request.frame.as_ref()) {
            Ok(transfer_frame) => transfer_frame,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        Self::all_frames_generation(&self.master_channel_multiplexing_function, &self.all_frames_generation_function, transfer_frame, None)
    }

    /// CCSDS 232.0-B-4 - 3.9.3.2.4 Effect On Receipt
    pub fn directive_request<'e, 'r>(&'e mut self, directive_request: DirectiveRequest<Parameters>) -> Result<SendingEndOutputs<'e, 'r, 'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        let global_virtual_channel_identifier = directive_request.global_virtual_channel_identifier;

        self.virtual_channel_generation(&global_virtual_channel_identifier, &VirtualChannelGenerationFunctionInput::DirectiveRequest(directive_request))
    }

    /// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
    pub fn communications_link_control_word_arrived<'e, 'r>(&'e mut self, master_channel_identifier: MasterChannelIdentifier, communications_link_control_word: &'r [u8]) -> SendingEndOutputs<'e, 'r, 'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security> {
        SendingEndOutputs::new(self, Some(PendingInput::CommunicationsLinkControlWord { master_channel_identifier, communications_link_control_word, index: 0 }), None)
    }

    /// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
    pub fn timer_expired<'e, 'r>(&'e mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<SendingEndOutputs<'e, 'r, 'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        self.virtual_channel_generation(global_virtual_channel_identifier, &VirtualChannelGenerationFunctionInput::TimerExpired)
    }

    /// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
    fn virtual_channel_generation<'e, 'r>(&'e mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, virtual_channel_generation_function_input: &VirtualChannelGenerationFunctionInput<'_, Parameters>) -> Result<SendingEndOutputs<'e, 'r, 'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        let index = match self.virtual_channel_generation_function(global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        match self.virtual_channel_generation_functions[index].generate(virtual_channel_generation_function_input) {
            Ok(()) => Ok(SendingEndOutputs::new(self, None, Some(index))),
            Err(virtual_channel_generation_function_error) => Err(SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    fn virtual_channel_generation_function(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<usize, ProviderError<Security>> {
        match self.virtual_channel_generation_functions.iter().position(|virtual_channel_generation_function| virtual_channel_generation_function.matches(global_virtual_channel_identifier)) {
            Some(index) => Ok(index),
            None => Err(SendingEndError::UnmanagedServiceAccessPoint),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.3 MAP Multiplexing Function
    fn multiplexer_access_point_multiplexing<'a>(&self, frame_data_unit_request: FrameDataUnitRequest<'a, Parameters>) -> Result<FrameDataUnitRequest<'a, Parameters>, ProviderError<Security>> {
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
    fn virtual_channel_multiplexing<'a>(virtual_channel_multiplexing_functions: &[VirtualChannelMultiplexingFunction<'_>], master_channel_identifier: &MasterChannelIdentifier, transfer_frame: &'a mut [u8]) -> Result<&'a mut [u8], ProviderError<Security>> {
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
    fn all_frames_generation<'a>(master_channel_multiplexing_function: &Option<MasterChannelMultiplexingFunction<'_>>, all_frames_generation_function: &AllFramesGenerationFunction<'_>, transfer_frame: &'a mut [u8], repetitions: Option<u32>) -> Result<ChannelCodingRequest<'a>, ProviderError<Security>> {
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
    fn transfer_frame<'a>(transfer_frame_buffer: &'a mut [u8], transfer_frame: &[u8]) -> Result<&'a mut [u8], ProviderError<Security>> {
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
}

/// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
enum PendingInput<'r, Parameters: TcSpaceDataLinkProtocolParameters> {
    FrameDataUnitRequests(FrameDataUnitRequests<'r, Parameters>),
    CommunicationsLinkControlWord { master_channel_identifier: MasterChannelIdentifier, communications_link_control_word: &'r [u8], index: usize },
}

/// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
pub struct SendingEndOutputs<'e, 'r, 'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
{
    sending_end: &'e mut SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>,
    pending_input: Option<PendingInput<'r, Parameters>>,
    virtual_channel_generation_function: Option<usize>,
    transfer_frame: Option<(usize, TransferFrameType)>,
    rejected: bool,
}

impl<'e, 'r, 'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security> SendingEndOutputs<'e, 'r, 'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
{
    /// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
    fn new(sending_end: &'e mut SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, pending_input: Option<PendingInput<'r, Parameters>>, virtual_channel_generation_function: Option<usize>) -> Self {
        Self { sending_end, pending_input, virtual_channel_generation_function, transfer_frame: None, rejected: false }
    }

    /// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
    pub fn poll(&mut self) -> Result<Option<SendingEndOutput<'_, Parameters>>, ProviderError<Security>> {
        if self.rejected {
            self.rejected = false;

            if let Err(sending_end_error) = self.response(false) {
                return Err(sending_end_error);
            }
        }

        let (index, generated_transfer_frame) = loop {
            let index = match self.virtual_channel_generation_function {
                Some(index) => index,
                None => match self.next_input() {
                    Ok(true) => continue,
                    Ok(false) => return Ok(None),
                    Err(sending_end_error) => return Err(sending_end_error),
                },
            };

            match self.sending_end.virtual_channel_generation_functions[index].next_output() {
                Ok(Some(GeneratedOutput::TransferFrame(generated_transfer_frame))) => break (index, generated_transfer_frame),
                Ok(Some(GeneratedOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))) => return Ok(Some(SendingEndOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))),
                Ok(None) => self.virtual_channel_generation_function = None,
                Err(virtual_channel_generation_function_error) => {
                    self.virtual_channel_generation_function = None;

                    return Err(SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error));
                },
            }
        };

        let virtual_channel_generation_function = &mut self.sending_end.virtual_channel_generation_functions[index];
        let master_channel_identifier = virtual_channel_generation_function.global_virtual_channel_identifier().master_channel_identifier;
        let transfer_frame = virtual_channel_generation_function.transfer_frame(&generated_transfer_frame);

        self.transfer_frame = Some((index, generated_transfer_frame.transfer_frame_type));

        let transfer_frame = match SendingEnd::<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>::virtual_channel_multiplexing(self.sending_end.virtual_channel_multiplexing_functions, &master_channel_identifier, transfer_frame) {
            Ok(transfer_frame) => transfer_frame,
            Err(sending_end_error) => {
                self.rejected = true;

                return Err(sending_end_error);
            },
        };

        match SendingEnd::<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>::all_frames_generation(&self.sending_end.master_channel_multiplexing_function, &self.sending_end.all_frames_generation_function, transfer_frame, generated_transfer_frame.repetitions) {
            Ok(channel_coding_request) => Ok(Some(SendingEndOutput::ChannelCodingRequest(channel_coding_request))),
            Err(sending_end_error) => {
                self.rejected = true;

                Err(sending_end_error)
            },
        }
    }

    /// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
    pub fn response(&mut self, accepted: bool) -> Result<(), ProviderError<Security>> {
        let (index, transfer_frame_type) = match self.transfer_frame.take() {
            Some(transfer_frame) => transfer_frame,
            None => return Ok(()),
        };

        let response_type = match (transfer_frame_type, accepted) {
            (TransferFrameType::TypeAD, true) => ResponseType::AdAccept,
            (TransferFrameType::TypeAD, false) => ResponseType::AdReject,
            (TransferFrameType::TypeBC, true) => ResponseType::BcAccept,
            (TransferFrameType::TypeBC, false) => ResponseType::BcReject,
            (TransferFrameType::TypeBD, true) => ResponseType::BdAccept,
            (TransferFrameType::TypeBD, false) => ResponseType::BdReject,
        };

        if !accepted && matches!(self.pending_input, Some(PendingInput::FrameDataUnitRequests(_))) {
            self.pending_input = None;
        }

        match self.sending_end.virtual_channel_generation_functions[index].generate(&VirtualChannelGenerationFunctionInput::Response(response_type)) {
            Ok(()) => Ok(()),
            Err(virtual_channel_generation_function_error) => Err(SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
    fn next_input(&mut self) -> Result<bool, ProviderError<Security>> {
        match &mut self.pending_input {
            Some(PendingInput::FrameDataUnitRequests(frame_data_unit_requests)) => {
                let frame_data_unit_request = match frame_data_unit_requests.next() {
                    Some(frame_data_unit_request) => frame_data_unit_request,
                    None => return Ok(false),
                };

                match self.frame_data_unit(frame_data_unit_request) {
                    Ok(()) => Ok(true),
                    Err(sending_end_error) => {
                        self.pending_input = None;

                        Err(sending_end_error)
                    },
                }
            },
            Some(PendingInput::CommunicationsLinkControlWord { master_channel_identifier, communications_link_control_word, index }) => {
                let virtual_channel_generation_function_index = *index;

                let virtual_channel_generation_function = match self.sending_end.virtual_channel_generation_functions.get_mut(virtual_channel_generation_function_index) {
                    Some(virtual_channel_generation_function) => virtual_channel_generation_function,
                    None => return Ok(false),
                };

                *index += 1;
                self.virtual_channel_generation_function = Some(virtual_channel_generation_function_index);

                match virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::CommunicationsLinkControlWord { master_channel_identifier: *master_channel_identifier, communications_link_control_word }) {
                    Ok(()) => Ok(true),
                    Err(virtual_channel_generation_function_error) => Err(SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
                }
            },
            None => Ok(false),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.3 MAP Multiplexing Function
    fn frame_data_unit(&mut self, frame_data_unit_request: FrameDataUnitRequest<'_, Parameters>) -> Result<(), ProviderError<Security>> {
        let frame_data_unit_request = match self.sending_end.multiplexer_access_point_multiplexing(frame_data_unit_request) {
            Ok(frame_data_unit_request) => frame_data_unit_request,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let index = match self.sending_end.virtual_channel_generation_function(&frame_data_unit_request.global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        self.virtual_channel_generation_function = Some(index);

        match self.sending_end.virtual_channel_generation_functions[index].generate(&VirtualChannelGenerationFunctionInput::FrameDataUnitRequest(frame_data_unit_request)) {
            Ok(()) => Ok(()),
            Err(virtual_channel_generation_function_error) => Err(SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
        }
    }
}

#[cfg(test)]
pub(crate) mod test {
    use ccsds_cop1_rs::service::asynchronous_notification::NotificationType as AsynchronousNotificationType;
    use ccsds_cop1_rs::service::asynchronous_notification::ReasonCode;
    use ccsds_cop1_rs::service::transfer_notification::NotificationType as TransferNotificationType;

    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;
    use crate::function::test::transfer_frame;
    use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
    use crate::function::virtual_channel_generation_function::FrameDataUnitNotifyIndication;
    use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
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
    use crate::service::sending_end::SendingEndOutput;
    use crate::service::test::Loopback;
    use crate::service::test::NotificationRecorder;
    use crate::service::test::SERVICE_DATA_UNIT_IDENTIFIER;
    use crate::service::test::TestParameters;
    use crate::service::test::expect;
    use crate::service::test::fixture;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::transfer;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    fn virtual_channel_access_request(virtual_channel_identifier: u8, data: &[u8], service_type: ServiceType) -> VirtualChannelAccessRequest<&[u8], TestParameters> {
        VirtualChannelAccessRequest {
            virtual_channel_access_service_data_unit: data,
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier),
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            service_type,
        }
    }

    pub(crate) fn communications_link_control_word(virtual_channel_identifier: u8, report_value: u8) -> [u8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH] {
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

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let data = [1u8, 2];
        let packet = crate::function::test::space_packet::<8>(0x11);
        let virtual_channel_access_request = virtual_channel_access_request(5, &data, ServiceType::Expedited);
        let multiplexer_access_point_packet_request = MultiplexerAccessPointPacketRequest { packet: &packet, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), multiplexer_access_point_identifier: 6, packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };
        let multiplexer_access_point_access_request = MultiplexerAccessPointAccessRequest { multiplexer_access_point_service_data_unit: &data, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), multiplexer_access_point_identifier: 5, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };
        let virtual_channel_packet_request = VirtualChannelPacketRequest { packet: &packet, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };

        assert_eq!(sending_end.virtual_channel_access_request(&virtual_channel_access_request).map(|_| ()), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.multiplexer_access_point_packet_request(&multiplexer_access_point_packet_request).map(|_| ()), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.multiplexer_access_point_access_request(&multiplexer_access_point_access_request).map(|_| ()), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.virtual_channel_packet_request(&virtual_channel_packet_request).map(|_| ()), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.timer_expired(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 5)).map(|_| ()), Err(SendingEndError::UnmanagedServiceAccessPoint));
    }

    #[test]
    fn rejects_unmanaged_transfer_frames() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let unmanaged_virtual_channel = transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 9, true);
        let unmanaged_spacecraft = transfer_frame::<12>(0x2B, 1, true);
        let mut transfer_frame_buffer = [0u8; 1024];
        let virtual_channel_frame_request = VirtualChannelFrameRequest { frame: &unmanaged_virtual_channel, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 9) };
        let master_channel_frame_request = MasterChannelFrameRequest { frame: &unmanaged_spacecraft, master_channel_identifier: master_channel_identifier(0x2B) };

        assert!(matches!(sending_end.virtual_channel_frame_request(&virtual_channel_frame_request, &mut transfer_frame_buffer).map(|_| ()), Err(SendingEndError::VirtualChannelMultiplexingFunctionError(VirtualChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint))));
        assert_eq!(sending_end.virtual_channel_frame_request(&virtual_channel_frame_request, &mut []).map(|_| ()), Err(SendingEndError::TransferFrameBufferTooSmall));
        assert!(matches!(sending_end.master_channel_frame_request(&master_channel_frame_request, &mut transfer_frame_buffer).map(|_| ()), Err(SendingEndError::MasterChannelMultiplexingFunctionError(MasterChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint))));
    }

    #[test]
    fn returns_transfer_frames_before_accepting_responses() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let service_data_unit = [1u8; 20];
        let multiplexer_access_point_access_request = MultiplexerAccessPointAccessRequest { multiplexer_access_point_service_data_unit: &service_data_unit, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), multiplexer_access_point_identifier: 6, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };
        let mut sending_end_outputs = expect(sending_end.multiplexer_access_point_access_request(&multiplexer_access_point_access_request).map_err(|_| ()));
        let mut transfer_frame_count = 0usize;

        while let Some(sending_end_output) = expect(sending_end_outputs.poll()) {
            if let SendingEndOutput::ChannelCodingRequest(channel_coding_request) = sending_end_output {
                assert!(TcTransferFrame::new(channel_coding_request.data_unit, true).is_ok_and(|tc_transfer_frame| tc_transfer_frame.validate().is_ok()));

                transfer_frame_count += 1;

                assert_eq!(sending_end_outputs.response(true), Ok(()));
                assert_eq!(sending_end_outputs.response(true), Ok(()));
            }
        }

        assert_eq!(transfer_frame_count, 2);
    }

    #[test]
    fn stops_segmentation_on_reject_response() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let service_data_unit = [1u8; 20];
        let multiplexer_access_point_access_request = MultiplexerAccessPointAccessRequest { multiplexer_access_point_service_data_unit: &service_data_unit, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), multiplexer_access_point_identifier: 6, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };
        let mut sending_end_outputs = expect(sending_end.multiplexer_access_point_access_request(&multiplexer_access_point_access_request).map_err(|_| ()));
        let mut transfer_frame_count = 0usize;

        while let Some(sending_end_output) = expect(sending_end_outputs.poll()) {
            if let SendingEndOutput::ChannelCodingRequest(_) = sending_end_output {
                transfer_frame_count += 1;

                assert_eq!(sending_end_outputs.response(false), Ok(()));
            }
        }

        assert_eq!(transfer_frame_count, 1);
    }

    #[test]
    fn notifies_of_reject_response() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let data = [1u8, 2];
        let virtual_channel_access_request = virtual_channel_access_request(4, &data, ServiceType::SequenceControlled);
        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        channel_coding.failing = true;

        assert_eq!(transfer(&mut expect(sending_end.virtual_channel_access_request(&virtual_channel_access_request).map_err(|_| ())), &mut channel_coding, &mut notification_recorder), Ok(()));
        assert!(notification_recorder.contains(&CommunicationsOperationProcedureNotification::AsyncNotifyIndication(AsyncNotifyIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4), notification_type: AsynchronousNotificationType::Alert(ReasonCode::LowerLayerInterface) })));
    }

    #[test]
    fn handles_frame_operation_procedure_events() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let data = [1u8, 2];
        let virtual_channel_access_request = virtual_channel_access_request(4, &data, ServiceType::SequenceControlled);
        let global_virtual_channel_identifier = global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4);
        let communications_link_control_word = communications_link_control_word(4, 1);
        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        let results = [
            transfer(&mut expect(sending_end.virtual_channel_access_request(&virtual_channel_access_request).map_err(|_| ())), &mut channel_coding, &mut notification_recorder),
            transfer(&mut expect(sending_end.timer_expired(&global_virtual_channel_identifier).map_err(|_| ())), &mut channel_coding, &mut notification_recorder),
            transfer(&mut sending_end.communications_link_control_word_arrived(global_virtual_channel_identifier.master_channel_identifier, &communications_link_control_word), &mut channel_coding, &mut notification_recorder),
        ];

        assert_eq!(results, [Ok(()), Ok(()), Ok(())]);
        assert_eq!(channel_coding.count, 2);
        assert!(notification_recorder.contains(&CommunicationsOperationProcedureNotification::FrameDataUnitNotifyIndication(FrameDataUnitNotifyIndication { global_virtual_channel_identifier, multiplexer_access_point_identifier: None, service_data_unit_identifier: Some(SERVICE_DATA_UNIT_IDENTIFIER), service_type: ServiceType::SequenceControlled, notification_type: TransferNotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit })));
    }
}
