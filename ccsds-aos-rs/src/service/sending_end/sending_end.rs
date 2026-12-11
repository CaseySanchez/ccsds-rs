use ccsds_io_rs::sender::Sender;

use crate::function::ApplySecurity;
use crate::function::all_frames_generation_function::AllFramesGenerationFunctionInput;
use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use crate::function::bitstream_processing_function::bitstream_processing_function::BitstreamProcessingFunction;
use crate::function::managed_parameters::DataFieldContent;
use crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction;
use crate::function::packet_processing_function::packet_processing_function::PacketProcessingFunction;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionInput;
use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
use crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::bitstream_service::bitstream_request::BitstreamRequest;
use crate::service::insert_service::insert_request::InsertRequest;
use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_request::VirtualChannelOperationalControlFieldRequest;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
use crate::service_data_unit::bitstream_data::bitstream_data::BitstreamData;

pub use crate::service::sending_end::ChannelCodingRequest;
pub use crate::service::sending_end::SendingEndError;

type ProviderError<Security, ChannelCodingError> = SendingEndError<<Security as ApplySecurity>::Error, ChannelCodingError>;

/// CCSDS 732.0-B-5 - 4.2 Protocol Procedures at the Sending End
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TransferFrameEntry {
    VirtualChannelMultiplexing,
    MasterChannelMultiplexing,
}

/// CCSDS 732.0-B-5 - 4.2 Protocol Procedures at the Sending End
pub struct SendingEnd<'p, 'c, 'b, Security, ChannelCoding> {
    pub packet_processing_functions: &'p mut [PacketProcessingFunction<'c, 'b>],
    pub bitstream_processing_functions: &'p mut [BitstreamProcessingFunction<'c, 'b>],
    pub virtual_channel_generation_functions: &'p mut [VirtualChannelGenerationFunction<'c, 'b, Security>],
    pub virtual_channel_multiplexing_functions: &'p mut [VirtualChannelMultiplexingFunction<'c, 'b>],
    pub master_channel_multiplexing_function: Option<MasterChannelMultiplexingFunction<'c, 'b>>,
    pub all_frames_generation_function: AllFramesGenerationFunction<'c, 'b>,
    pub virtual_channel_frame_services: &'c [GlobalVirtualChannelIdentifier],
    pub master_channel_frame_services: &'c [MasterChannelIdentifier],
    pub channel_coding: ChannelCoding,
}

/// CCSDS 732.0-B-5 - 4.2 Protocol Procedures at the Sending End
struct FramePipeline<'x, 'c, 'b, Security> {
    virtual_channel_generation_functions: &'x mut [VirtualChannelGenerationFunction<'c, 'b, Security>],
    virtual_channel_multiplexing_functions: &'x mut [VirtualChannelMultiplexingFunction<'c, 'b>],
    master_channel_multiplexing_function: &'x mut Option<MasterChannelMultiplexingFunction<'c, 'b>>,
    all_frames_generation_function: &'x mut AllFramesGenerationFunction<'c, 'b>,
}

impl<'c, 'b, Security: ApplySecurity> FramePipeline<'_, 'c, 'b, Security> {
    /// CCSDS 732.0-B-5 - 4.2.4 Virtual Channel Generation Function
    fn generate<ChannelCodingError>(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, virtual_channel_generation_function_input: VirtualChannelGenerationFunctionInput<'_>) -> Result<Option<&[u8]>, ProviderError<Security, ChannelCodingError>> {
        let virtual_channel_generation_function = match self.virtual_channel_generation_functions.iter_mut().find(|virtual_channel_generation_function| virtual_channel_generation_function.matches(global_virtual_channel_identifier)) {
            Some(virtual_channel_generation_function) => virtual_channel_generation_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let transfer_frame = match virtual_channel_generation_function.generate(virtual_channel_generation_function_input) {
            Ok(Some(transfer_frame)) => transfer_frame,
            Ok(None) => return Ok(None),
            Err(virtual_channel_generation_function_error) => return Err(SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
        };

        Self::transfer_frame(self.virtual_channel_multiplexing_functions, self.master_channel_multiplexing_function, self.all_frames_generation_function, TransferFrameEntry::VirtualChannelMultiplexing, transfer_frame, false)
    }

    /// CCSDS 732.0-B-5 - 4.2.5.4 Virtual Channel Multiplexing Function
    fn only_idle_data<ChannelCodingError>(&mut self) -> Result<Option<&[u8]>, ProviderError<Security, ChannelCodingError>> {
        let transfer_frame = match self.master_channel_multiplexing_function {
            Some(master_channel_multiplexing_function) => match master_channel_multiplexing_function.multiplex(None) {
                Ok(transfer_frame) => transfer_frame,
                Err(master_channel_multiplexing_function_error) => return Err(SendingEndError::MasterChannelMultiplexingFunctionError(master_channel_multiplexing_function_error)),
            },
            None => match self.virtual_channel_multiplexing_functions.first_mut() {
                Some(virtual_channel_multiplexing_function) => match virtual_channel_multiplexing_function.multiplex(None) {
                    Ok(Some(transfer_frame)) => transfer_frame,
                    Ok(None) => return Ok(None),
                    Err(virtual_channel_multiplexing_function_error) => return Err(SendingEndError::VirtualChannelMultiplexingFunctionError(virtual_channel_multiplexing_function_error)),
                },
                None => return Ok(None),
            },
        };

        match self.all_frames_generation_function.generate(AllFramesGenerationFunctionInput::TransferFrame(transfer_frame)) {
            Ok(transfer_frame) => Ok(transfer_frame),
            Err(all_frames_generation_function_error) => Err(SendingEndError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 4.2.7.5 All Frames Generation Function
    fn transfer<'a, ChannelCodingError>(&'a mut self, transfer_frame_entry: TransferFrameEntry, transfer_frame: &'a [u8]) -> Result<Option<&'a [u8]>, ProviderError<Security, ChannelCodingError>> {
        Self::transfer_frame(self.virtual_channel_multiplexing_functions, self.master_channel_multiplexing_function, self.all_frames_generation_function, transfer_frame_entry, transfer_frame, true)
    }

    /// CCSDS 732.0-B-5 - 4.2 Protocol Procedures at the Sending End
    fn transfer_frame<'a, ChannelCodingError>(
        virtual_channel_multiplexing_functions: &mut [VirtualChannelMultiplexingFunction<'c, 'b>],
        master_channel_multiplexing_function: &mut Option<MasterChannelMultiplexingFunction<'c, 'b>>,
        all_frames_generation_function: &'a mut AllFramesGenerationFunction<'c, 'b>,
        transfer_frame_entry: TransferFrameEntry,
        transfer_frame: &'a [u8],
        externally_generated: bool,
    ) -> Result<Option<&'a [u8]>, ProviderError<Security, ChannelCodingError>> {
        if transfer_frame_entry == TransferFrameEntry::VirtualChannelMultiplexing {
            let master_channel_identifier = match Self::master_channel_identifier(transfer_frame) {
                Ok(master_channel_identifier) => master_channel_identifier,
                Err(sending_end_error) => return Err(sending_end_error),
            };

            if let Some(virtual_channel_multiplexing_function) = virtual_channel_multiplexing_functions.iter_mut().find(|virtual_channel_multiplexing_function| virtual_channel_multiplexing_function.matches(&master_channel_identifier))
                && let Err(virtual_channel_multiplexing_function_error) = virtual_channel_multiplexing_function.multiplex(Some(transfer_frame))
            {
                return Err(SendingEndError::VirtualChannelMultiplexingFunctionError(virtual_channel_multiplexing_function_error));
            }
        }

        if let Some(master_channel_multiplexing_function) = master_channel_multiplexing_function
            && let Err(master_channel_multiplexing_function_error) = master_channel_multiplexing_function.multiplex(Some(transfer_frame))
        {
            return Err(SendingEndError::MasterChannelMultiplexingFunctionError(master_channel_multiplexing_function_error));
        }

        let all_frames_generation_function_input = if externally_generated { AllFramesGenerationFunctionInput::ExternallyGeneratedTransferFrame(transfer_frame) } else { AllFramesGenerationFunctionInput::TransferFrame(transfer_frame) };

        match all_frames_generation_function.generate(all_frames_generation_function_input) {
            Ok(transfer_frame) => Ok(transfer_frame),
            Err(all_frames_generation_function_error) => Err(SendingEndError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    fn master_channel_identifier<ChannelCodingError>(transfer_frame: &[u8]) -> Result<MasterChannelIdentifier, ProviderError<Security, ChannelCodingError>> {
        match Self::transfer_frame_primary_header(transfer_frame) {
            Ok(transfer_frame_primary_header) => Ok(MasterChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header)),
            Err(sending_end_error) => Err(sending_end_error),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.2 Transfer Frame Primary Header
    fn transfer_frame_primary_header<ChannelCodingError>(transfer_frame: &[u8]) -> Result<TransferFramePrimaryHeader<'_>, ProviderError<Security, ChannelCodingError>> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        match transfer_frame.get(transfer_frame_primary_header_start..transfer_frame_primary_header_end) {
            Some(transfer_frame_primary_header) => match TransferFramePrimaryHeader::new(transfer_frame_primary_header) {
                Ok(transfer_frame_primary_header) => Ok(transfer_frame_primary_header),
                Err(transfer_frame_primary_header_error) => Err(SendingEndError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
            },
            None => Err(SendingEndError::InvalidTransferFrameLength),
        }
    }
}

impl<'p, 'c, 'b, Security: ApplySecurity, ChannelCoding> SendingEnd<'p, 'c, 'b, Security, ChannelCoding> {
    /// CCSDS 732.0-B-5 - 2.2.4 Restrictions on Services
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        packet_processing_functions: &'p mut [PacketProcessingFunction<'c, 'b>],
        bitstream_processing_functions: &'p mut [BitstreamProcessingFunction<'c, 'b>],
        virtual_channel_generation_functions: &'p mut [VirtualChannelGenerationFunction<'c, 'b, Security>],
        virtual_channel_multiplexing_functions: &'p mut [VirtualChannelMultiplexingFunction<'c, 'b>],
        master_channel_multiplexing_function: Option<MasterChannelMultiplexingFunction<'c, 'b>>,
        all_frames_generation_function: AllFramesGenerationFunction<'c, 'b>,
        virtual_channel_frame_services: &'c [GlobalVirtualChannelIdentifier],
        master_channel_frame_services: &'c [MasterChannelIdentifier],
        channel_coding: ChannelCoding,
    ) -> Result<Self, SendingEndError> {
        if all_frames_generation_function.physical_channel().presence_of_insert_zone && (!virtual_channel_frame_services.is_empty() || !master_channel_frame_services.is_empty()) {
            return Err(SendingEndError::ViolatedServiceRestriction);
        }

        for global_virtual_channel_identifier in virtual_channel_frame_services.iter() {
            if virtual_channel_generation_functions.iter().any(|virtual_channel_generation_function| virtual_channel_generation_function.matches(global_virtual_channel_identifier)) {
                return Err(SendingEndError::ViolatedServiceRestriction);
            }
        }

        for master_channel_identifier in master_channel_frame_services.iter() {
            let virtual_channel_generation = virtual_channel_generation_functions.iter().any(|virtual_channel_generation_function| virtual_channel_generation_function.global_virtual_channel_identifier().master_channel_identifier == *master_channel_identifier);
            let virtual_channel_frame_service = virtual_channel_frame_services.iter().any(|global_virtual_channel_identifier| global_virtual_channel_identifier.master_channel_identifier == *master_channel_identifier);

            if virtual_channel_generation || virtual_channel_frame_service {
                return Err(SendingEndError::ViolatedServiceRestriction);
            }
        }

        for packet_processing_function in packet_processing_functions.iter() {
            let global_virtual_channel_identifier = packet_processing_function.global_virtual_channel_identifier();

            if !virtual_channel_generation_functions.iter().any(|virtual_channel_generation_function| virtual_channel_generation_function.matches(&global_virtual_channel_identifier) && matches!(virtual_channel_generation_function.data_field_content(), DataFieldContent::MultiplexingProtocolDataUnit { .. })) {
                return Err(SendingEndError::ViolatedServiceRestriction);
            }
        }

        for bitstream_processing_function in bitstream_processing_functions.iter() {
            let global_virtual_channel_identifier = bitstream_processing_function.global_virtual_channel_identifier();

            if !virtual_channel_generation_functions.iter().any(|virtual_channel_generation_function| virtual_channel_generation_function.matches(&global_virtual_channel_identifier) && matches!(virtual_channel_generation_function.data_field_content(), DataFieldContent::BitstreamProtocolDataUnit { .. })) {
                return Err(SendingEndError::ViolatedServiceRestriction);
            }
        }

        Ok(Self { packet_processing_functions, bitstream_processing_functions, virtual_channel_generation_functions, virtual_channel_multiplexing_functions, master_channel_multiplexing_function, all_frames_generation_function, virtual_channel_frame_services, master_channel_frame_services, channel_coding })
    }

    /// CCSDS 732.0-B-5 - 4.2 Protocol Procedures at the Sending End
    #[allow(clippy::type_complexity)]
    fn split(&mut self) -> (&mut [PacketProcessingFunction<'c, 'b>], &mut [BitstreamProcessingFunction<'c, 'b>], FramePipeline<'_, 'c, 'b, Security>, &mut ChannelCoding) {
        (
            self.packet_processing_functions,
            self.bitstream_processing_functions,
            FramePipeline {
                virtual_channel_generation_functions: self.virtual_channel_generation_functions,
                virtual_channel_multiplexing_functions: self.virtual_channel_multiplexing_functions,
                master_channel_multiplexing_function: &mut self.master_channel_multiplexing_function,
                all_frames_generation_function: &mut self.all_frames_generation_function,
            },
            &mut self.channel_coding,
        )
    }

    /// CCSDS 732.0-B-5 - 4.2.2.5 Packet Processing Function
    pub async fn release<ChannelCodingError>(&mut self) -> Result<(), ProviderError<Security, ChannelCodingError>>
    where
        ChannelCoding: for<'x> Sender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    {
        let (packet_processing_functions, bitstream_processing_functions, mut frame_pipeline, channel_coding) = self.split();
        let mut released = false;

        for packet_processing_function in packet_processing_functions.iter_mut() {
            if packet_processing_function.is_empty() {
                continue;
            }

            let global_virtual_channel_identifier = packet_processing_function.global_virtual_channel_identifier();

            let multiplexing_protocol_data_unit = match packet_processing_function.release() {
                Ok(multiplexing_protocol_data_unit) => multiplexing_protocol_data_unit,
                Err(packet_processing_function_error) => return Err(SendingEndError::PacketProcessingFunctionError(packet_processing_function_error)),
            };

            let transfer_frame = match frame_pipeline.generate(&global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(multiplexing_protocol_data_unit)) {
                Ok(Some(transfer_frame)) => transfer_frame,
                Ok(None) => continue,
                Err(sending_end_error) => return Err(sending_end_error),
            };

            if let Err(channel_coding_error) = channel_coding.send(&ChannelCodingRequest { transfer_frame }).await {
                return Err(SendingEndError::ChannelCodingError(channel_coding_error));
            }

            released = true;
        }

        for bitstream_processing_function in bitstream_processing_functions.iter_mut() {
            if bitstream_processing_function.is_empty() {
                continue;
            }

            let global_virtual_channel_identifier = bitstream_processing_function.global_virtual_channel_identifier();
            let bitstream_protocol_data_unit = bitstream_processing_function.release();

            let transfer_frame = match frame_pipeline.generate(&global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::BitstreamProtocolDataUnit(bitstream_protocol_data_unit)) {
                Ok(Some(transfer_frame)) => transfer_frame,
                Ok(None) => continue,
                Err(sending_end_error) => return Err(sending_end_error),
            };

            if let Err(channel_coding_error) = channel_coding.send(&ChannelCodingRequest { transfer_frame }).await {
                return Err(SendingEndError::ChannelCodingError(channel_coding_error));
            }

            released = true;
        }

        if released {
            return Ok(());
        }

        let transfer_frame = match frame_pipeline.only_idle_data() {
            Ok(Some(transfer_frame)) => transfer_frame,
            Ok(None) => return Ok(()),
            Err(sending_end_error) => return Err(sending_end_error),
        };

        match channel_coding.send(&ChannelCodingRequest { transfer_frame }).await {
            Ok(()) => Ok(()),
            Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.4 B_PDU Bitstream Data Zone
    pub async fn release_virtual_channel<ChannelCodingError>(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<(), ProviderError<Security, ChannelCodingError>>
    where
        ChannelCoding: for<'x> Sender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    {
        let (packet_processing_functions, bitstream_processing_functions, mut frame_pipeline, channel_coding) = self.split();

        let generated = if let Some(packet_processing_function) = packet_processing_functions.iter_mut().find(|packet_processing_function| packet_processing_function.matches(global_virtual_channel_identifier)) {
            match packet_processing_function.release() {
                Ok(multiplexing_protocol_data_unit) => frame_pipeline.generate(global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(multiplexing_protocol_data_unit)),
                Err(packet_processing_function_error) => return Err(SendingEndError::PacketProcessingFunctionError(packet_processing_function_error)),
            }
        } else if let Some(bitstream_processing_function) = bitstream_processing_functions.iter_mut().find(|bitstream_processing_function| bitstream_processing_function.matches(global_virtual_channel_identifier)) {
            frame_pipeline.generate(global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::BitstreamProtocolDataUnit(bitstream_processing_function.release()))
        } else {
            frame_pipeline.generate(global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::IdleData)
        };

        let transfer_frame = match generated {
            Ok(Some(transfer_frame)) => transfer_frame,
            Ok(None) => return Ok(()),
            Err(sending_end_error) => return Err(sending_end_error),
        };

        match channel_coding.send(&ChannelCodingRequest { transfer_frame }).await {
            Ok(()) => Ok(()),
            Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 4.2.4 Virtual Channel Generation Function
    async fn generate<ChannelCodingError>(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, virtual_channel_generation_function_input: VirtualChannelGenerationFunctionInput<'_>) -> Result<(), ProviderError<Security, ChannelCodingError>>
    where
        ChannelCoding: for<'x> Sender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    {
        let (_, _, mut frame_pipeline, channel_coding) = self.split();

        let transfer_frame = match frame_pipeline.generate(global_virtual_channel_identifier, virtual_channel_generation_function_input) {
            Ok(Some(transfer_frame)) => transfer_frame,
            Ok(None) => return Ok(()),
            Err(sending_end_error) => return Err(sending_end_error),
        };

        match channel_coding.send(&ChannelCodingRequest { transfer_frame }).await {
            Ok(()) => Ok(()),
            Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 4.2.7.5 All Frames Generation Function
    async fn transfer<ChannelCodingError>(&mut self, transfer_frame_entry: TransferFrameEntry, transfer_frame: &[u8]) -> Result<(), ProviderError<Security, ChannelCodingError>>
    where
        ChannelCoding: for<'x> Sender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    {
        let (_, _, mut frame_pipeline, channel_coding) = self.split();

        let transfer_frame = match frame_pipeline.transfer(transfer_frame_entry, transfer_frame) {
            Ok(Some(transfer_frame)) => transfer_frame,
            Ok(None) => return Ok(()),
            Err(sending_end_error) => return Err(sending_end_error),
        };

        match channel_coding.send(&ChannelCodingRequest { transfer_frame }).await {
            Ok(()) => Ok(()),
            Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
        }
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> Sender<VirtualChannelPacketRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> Sender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 732.0-B-5 - 3.3.3.2.4 Effect On Receipt
    async fn send(&mut self, virtual_channel_packet_request: &VirtualChannelPacketRequest<'r>) -> Result<(), Self::Error> {
        let (packet_processing_functions, _, mut frame_pipeline, channel_coding) = self.split();
        let global_virtual_channel_identifier = virtual_channel_packet_request.global_virtual_channel_identifier;

        let packet_processing_function = match packet_processing_functions.iter_mut().find(|packet_processing_function| packet_processing_function.matches(&global_virtual_channel_identifier)) {
            Some(packet_processing_function) => packet_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let mut packet_processing = match packet_processing_function.process(virtual_channel_packet_request.packet_version_number, virtual_channel_packet_request.packet.buffer) {
            Ok(packet_processing) => packet_processing,
            Err(packet_processing_function_error) => return Err(SendingEndError::PacketProcessingFunctionError(packet_processing_function_error)),
        };

        while let Some(multiplexing_protocol_data_unit) = packet_processing.next_multiplexing_protocol_data_unit() {
            let transfer_frame = match frame_pipeline.generate(&global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::MultiplexingProtocolDataUnit(multiplexing_protocol_data_unit)) {
                Ok(Some(transfer_frame)) => transfer_frame,
                Ok(None) => continue,
                Err(sending_end_error) => return Err(sending_end_error),
            };

            if let Err(channel_coding_error) = channel_coding.send(&ChannelCodingRequest { transfer_frame }).await {
                return Err(SendingEndError::ChannelCodingError(channel_coding_error));
            }
        }

        Ok(())
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> Sender<BitstreamRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> Sender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 732.0-B-5 - 3.4.3.2.4 Effect On Receipt
    async fn send(&mut self, bitstream_request: &BitstreamRequest<'r>) -> Result<(), Self::Error> {
        let (_, bitstream_processing_functions, mut frame_pipeline, channel_coding) = self.split();
        let global_virtual_channel_identifier = bitstream_request.global_virtual_channel_identifier;

        let bitstream_processing_function = match bitstream_processing_functions.iter_mut().find(|bitstream_processing_function| bitstream_processing_function.matches(&global_virtual_channel_identifier)) {
            Some(bitstream_processing_function) => bitstream_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let mut bitstream_processing = match bitstream_processing_function.process(BitstreamData { buffer: bitstream_request.bitstream_data.buffer, number_of_bits: bitstream_request.bitstream_data.number_of_bits }) {
            Ok(bitstream_processing) => bitstream_processing,
            Err(bitstream_processing_function_error) => return Err(SendingEndError::BitstreamProcessingFunctionError(bitstream_processing_function_error)),
        };

        while let Some(bitstream_protocol_data_unit) = bitstream_processing.next_bitstream_protocol_data_unit() {
            let transfer_frame = match frame_pipeline.generate(&global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::BitstreamProtocolDataUnit(bitstream_protocol_data_unit)) {
                Ok(Some(transfer_frame)) => transfer_frame,
                Ok(None) => continue,
                Err(sending_end_error) => return Err(sending_end_error),
            };

            if let Err(channel_coding_error) = channel_coding.send(&ChannelCodingRequest { transfer_frame }).await {
                return Err(SendingEndError::ChannelCodingError(channel_coding_error));
            }
        }

        Ok(())
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> Sender<VirtualChannelAccessRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> Sender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 732.0-B-5 - 3.5.3.2.4 Effect On Receipt
    async fn send(&mut self, virtual_channel_access_request: &VirtualChannelAccessRequest<'r>) -> Result<(), Self::Error> {
        self.generate(&virtual_channel_access_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::VirtualChannelAccessServiceDataUnit(virtual_channel_access_request.virtual_channel_access_service_data_unit.buffer)).await
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> Sender<VirtualChannelOperationalControlFieldRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> Sender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 732.0-B-5 - 3.6.3.2.4 Effect On Receipt
    async fn send(&mut self, virtual_channel_operational_control_field_request: &VirtualChannelOperationalControlFieldRequest<'r>) -> Result<(), Self::Error> {
        self.generate(&virtual_channel_operational_control_field_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(virtual_channel_operational_control_field_request.operational_control_field_service_data_unit.buffer)).await
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> Sender<VirtualChannelFrameRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> Sender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 732.0-B-5 - 3.7.3.2.4 Effect On Receipt
    async fn send(&mut self, virtual_channel_frame_request: &VirtualChannelFrameRequest<'r>) -> Result<(), Self::Error> {
        if !self.virtual_channel_frame_services.contains(&virtual_channel_frame_request.global_virtual_channel_identifier) {
            return Err(SendingEndError::UnmanagedServiceAccessPoint);
        }

        let transfer_frame = virtual_channel_frame_request.frame.buffer;

        let global_virtual_channel_identifier = match FramePipeline::<Security>::transfer_frame_primary_header::<ChannelCodingError>(transfer_frame) {
            Ok(transfer_frame_primary_header) => GlobalVirtualChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header),
            Err(sending_end_error) => return Err(sending_end_error),
        };

        if global_virtual_channel_identifier != virtual_channel_frame_request.global_virtual_channel_identifier {
            return Err(SendingEndError::InvalidGlobalVirtualChannelIdentifier);
        }

        self.transfer(TransferFrameEntry::VirtualChannelMultiplexing, transfer_frame).await
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> Sender<MasterChannelFrameRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> Sender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 732.0-B-5 - 3.8.3.2.4 Effect On Receipt
    async fn send(&mut self, master_channel_frame_request: &MasterChannelFrameRequest<'r>) -> Result<(), Self::Error> {
        if !self.master_channel_frame_services.contains(&master_channel_frame_request.master_channel_identifier) {
            return Err(SendingEndError::UnmanagedServiceAccessPoint);
        }

        let transfer_frame = master_channel_frame_request.frame.buffer;

        let master_channel_identifier = match FramePipeline::<Security>::master_channel_identifier::<ChannelCodingError>(transfer_frame) {
            Ok(master_channel_identifier) => master_channel_identifier,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        if master_channel_identifier != master_channel_frame_request.master_channel_identifier {
            return Err(SendingEndError::InvalidMasterChannelIdentifier);
        }

        self.transfer(TransferFrameEntry::MasterChannelMultiplexing, transfer_frame).await
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> Sender<InsertRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> Sender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 732.0-B-5 - 3.9.3.2.4 Effect On Receipt
    async fn send(&mut self, insert_request: &InsertRequest<'r>) -> Result<(), Self::Error> {
        if insert_request.physical_channel_name != self.all_frames_generation_function.physical_channel().physical_channel_name {
            return Err(SendingEndError::UnmanagedServiceAccessPoint);
        }

        if let Err(all_frames_generation_function_error) = self.all_frames_generation_function.generate(AllFramesGenerationFunctionInput::InsertServiceDataUnit(insert_request.insert_service_data_unit.buffer)) {
            return Err(SendingEndError::AllFramesGenerationFunctionError(all_frames_generation_function_error));
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::sender::Sender;

    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
    use crate::function::bitstream_processing_function::bitstream_processing_function::BitstreamProcessingFunction;
    use crate::function::managed_parameters::DataFieldContent;
    use crate::function::managed_parameters::PhysicalChannelManagedParameters;
    use crate::function::managed_parameters::test::IDLE_PATTERN;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::multiplexing_protocol_data_unit;
    use crate::function::managed_parameters::test::packet_transfer;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::packet_processing_function::packet_processing_function::PacketProcessingFunction;
    use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
    use crate::protocol_data_unit::aos_transfer_frame::aos_transfer_frame::AosTransferFrame;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::ReplayFlag;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VirtualChannelFrameCountCycleUseFlag;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::MasterChannelIdentifier;
    use crate::service::bitstream_service::bitstream_request::BitstreamRequest;
    use crate::service::insert_service::insert_request::InsertRequest;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
    use crate::service::sending_end::SendingEndError;
    use crate::service::sending_end::sending_end::SendingEnd;
    use crate::service::test::Loopback;
    use crate::service::test::RecordingUser;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::block_on;
    use crate::service::test::expect;
    use crate::service::test::frame_service_fixture;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::insert_fixture;
    use crate::service::test::master_channel_identifier;
    use crate::service::test::transfer_frame;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
    use crate::service_data_unit::bitstream_data::bitstream_data::BitstreamData;
    use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;
    use crate::service_data_unit::packet::packet::Packet;

    #[allow(clippy::too_many_arguments)]
    fn sending_end<'c, 'b>(
        physical_channel: PhysicalChannelManagedParameters<'c>,
        packet_processing_functions: &mut [PacketProcessingFunction<'c, 'b>],
        bitstream_processing_functions: &mut [BitstreamProcessingFunction<'c, 'b>],
        virtual_channel_generation_functions: &mut [VirtualChannelGenerationFunction<'c, 'b, NoSpaceDataLinkSecurity>],
        virtual_channel_frame_services: &'c [GlobalVirtualChannelIdentifier],
        master_channel_frame_services: &'c [MasterChannelIdentifier],
        all_frames_generation_buffer: &'b mut [u8],
    ) -> Result<(), SendingEndError> {
        let all_frames_generation_function = expect(AllFramesGenerationFunction::new(physical_channel, all_frames_generation_buffer));

        match SendingEnd::new(packet_processing_functions, bitstream_processing_functions, virtual_channel_generation_functions, &mut [], None, all_frames_generation_function, virtual_channel_frame_services, master_channel_frame_services, Loopback::new()) {
            Ok(_) => Ok(()),
            Err(sending_end_error) => Err(sending_end_error),
        }
    }

    #[test]
    fn rejects_violated_service_restrictions() {
        let physical_channel = physical_channel(TRANSFER_FRAME_LENGTH);
        let insert_physical_channel = PhysicalChannelManagedParameters { presence_of_insert_zone: true, insert_zone_length: 2, ..physical_channel };
        let virtual_channel_0 = virtual_channel(0, multiplexing_protocol_data_unit(), false, None);
        let virtual_channel_1 = virtual_channel(1, DataFieldContent::VirtualChannelAccessServiceDataUnit, false, None);
        let mut buffers = [[0u8; TRANSFER_FRAME_LENGTH]; 9];
        let [generation_buffer_0, generation_buffer_1, all_frames_generation_buffer_1, all_frames_generation_buffer_2, all_frames_generation_buffer_3, all_frames_generation_buffer_4, all_frames_generation_buffer_5, all_frames_generation_buffer_6, all_frames_generation_buffer_7] = buffers.each_mut();
        let mut packet_processing_buffer = [0u8; 24];
        let mut bitstream_processing_buffer = [0u8; 24];
        let mut packet_processing_functions = [expect(PacketProcessingFunction::new(global_virtual_channel_identifier(1, 1), packet_transfer(), &IDLE_PATTERN, &mut packet_processing_buffer))];
        let mut bitstream_processing_functions = [expect(BitstreamProcessingFunction::new(global_virtual_channel_identifier(1, 0), &IDLE_PATTERN, &mut bitstream_processing_buffer))];
        let mut virtual_channel_generation_functions = [
            expect(VirtualChannelGenerationFunction::new(physical_channel, master_channel(1), virtual_channel_0, ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, generation_buffer_0)),
            expect(VirtualChannelGenerationFunction::new(physical_channel, master_channel(1), virtual_channel_1, ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, generation_buffer_1)),
        ];
        let virtual_channel_frame_services_1 = [global_virtual_channel_identifier(1, 2)];
        let virtual_channel_frame_services_2 = [global_virtual_channel_identifier(1, 0)];
        let master_channel_frame_services_1 = [master_channel_identifier(1)];
        let master_channel_frame_services_2 = [master_channel_identifier(2)];
        let virtual_channel_frame_services_3 = [global_virtual_channel_identifier(2, 0)];

        assert_eq!(sending_end(insert_physical_channel, &mut [], &mut [], &mut [], &virtual_channel_frame_services_1, &[], all_frames_generation_buffer_1), Err(SendingEndError::ViolatedServiceRestriction));
        assert_eq!(sending_end(physical_channel, &mut [], &mut [], &mut virtual_channel_generation_functions, &virtual_channel_frame_services_2, &[], all_frames_generation_buffer_2), Err(SendingEndError::ViolatedServiceRestriction));
        assert_eq!(sending_end(physical_channel, &mut [], &mut [], &mut virtual_channel_generation_functions, &[], &master_channel_frame_services_1, all_frames_generation_buffer_3), Err(SendingEndError::ViolatedServiceRestriction));
        assert_eq!(sending_end(physical_channel, &mut [], &mut [], &mut [], &virtual_channel_frame_services_3, &master_channel_frame_services_2, all_frames_generation_buffer_4), Err(SendingEndError::ViolatedServiceRestriction));
        assert_eq!(sending_end(physical_channel, &mut packet_processing_functions, &mut [], &mut virtual_channel_generation_functions, &[], &[], all_frames_generation_buffer_5), Err(SendingEndError::ViolatedServiceRestriction));
        assert_eq!(sending_end(physical_channel, &mut [], &mut bitstream_processing_functions, &mut virtual_channel_generation_functions, &[], &[], all_frames_generation_buffer_6), Err(SendingEndError::ViolatedServiceRestriction));
        assert_eq!(sending_end(physical_channel, &mut [], &mut [], &mut virtual_channel_generation_functions, &virtual_channel_frame_services_1, &master_channel_frame_services_2, all_frames_generation_buffer_7), Ok(()));
    }

    #[test]
    fn rejects_unmanaged_service_access_points() {
        insert_fixture!(sending_end, receiving_end);

        let virtual_channel_frame = transfer_frame(1, 1, 0);

        assert!(matches!(block_on(sending_end.send(&VirtualChannelPacketRequest { packet: Packet::new(&crate::service::test::LONG_SPACE_PACKET), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), packet_version_number: 0 })), Err(SendingEndError::UnmanagedServiceAccessPoint)));
        assert!(matches!(block_on(sending_end.send(&BitstreamRequest { bitstream_data: expect(BitstreamData::new(&[0xAB], 8)), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0) })), Err(SendingEndError::UnmanagedServiceAccessPoint)));
        assert!(matches!(block_on(sending_end.send(&InsertRequest { insert_service_data_unit: expect(InsertServiceDataUnit::new(&[0x11, 0x22])), physical_channel_name: "other" })), Err(SendingEndError::UnmanagedServiceAccessPoint)));
        assert!(matches!(block_on(sending_end.send(&VirtualChannelFrameRequest { frame: expect(AosTransferFrame::new(&virtual_channel_frame, false, None, false, true)), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })), Err(SendingEndError::UnmanagedServiceAccessPoint)));
        assert!(matches!(block_on(sending_end.send(&MasterChannelFrameRequest { frame: expect(AosTransferFrame::new(&virtual_channel_frame, false, None, false, true)), master_channel_identifier: master_channel_identifier(1) })), Err(SendingEndError::UnmanagedServiceAccessPoint)));
        assert_eq!(sending_end.channel_coding.length, 0);

        expect(block_on(sending_end.send(&InsertRequest { insert_service_data_unit: expect(InsertServiceDataUnit::new(&[0x11, 0x22])), physical_channel_name: "test" })));
        expect(block_on(sending_end.release()));

        let mut user = RecordingUser::default();
        let length = sending_end.channel_coding.length;

        expect(block_on(receiving_end.receive(&mut sending_end.channel_coding.buffer[..length], &mut user)));

        assert_eq!(length, TRANSFER_FRAME_LENGTH);
        assert_eq!(user.insert_count, 1);
        assert_eq!(user.packet_count, 0);
        assert_eq!(user.bitstream_count, 0);
    }

    #[test]
    fn rejects_mismatched_transfer_frames() {
        frame_service_fixture!(sending_end, receiving_end);

        let virtual_channel_frame = transfer_frame(1, 2, 0);
        let master_channel_frame = transfer_frame(1, 0, 0);

        assert!(matches!(block_on(sending_end.send(&VirtualChannelFrameRequest { frame: expect(AosTransferFrame::new(&virtual_channel_frame, false, None, false, true)), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })), Err(SendingEndError::InvalidGlobalVirtualChannelIdentifier)));
        assert!(matches!(block_on(sending_end.send(&MasterChannelFrameRequest { frame: expect(AosTransferFrame::new(&master_channel_frame, false, None, false, true)), master_channel_identifier: master_channel_identifier(2) })), Err(SendingEndError::InvalidMasterChannelIdentifier)));
        assert_eq!(sending_end.channel_coding.length, 0);

        expect(block_on(sending_end.release()));

        let mut user = RecordingUser::default();
        let length = sending_end.channel_coding.length;

        expect(block_on(receiving_end.receive(&mut sending_end.channel_coding.buffer[..length], &mut user)));

        assert_eq!(length, TRANSFER_FRAME_LENGTH);
        assert_eq!(user.virtual_channel_frame_count, 0);
        assert_eq!(user.master_channel_frame_count, 0);
    }

    #[test]
    fn generates_only_idle_data_transfer_frames() {
        frame_service_fixture!(sending_end, receiving_end);

        expect(block_on(sending_end.release()));

        assert_eq!(sending_end.channel_coding.length, TRANSFER_FRAME_LENGTH);

        let transfer_frame_primary_header = expect(TransferFramePrimaryHeader::new(&sending_end.channel_coding.buffer[..TRANSFER_FRAME_PRIMARY_HEADER_LENGTH]));

        assert_eq!(transfer_frame_primary_header.spacecraft_identifier(), 1);
        assert_eq!(transfer_frame_primary_header.virtual_channel_identifier(), 63);

        let mut user = RecordingUser::default();

        expect(block_on(receiving_end.receive(&mut sending_end.channel_coding.buffer[..TRANSFER_FRAME_LENGTH], &mut user)));

        assert_eq!(user.packet_count, 0);
        assert_eq!(user.frame_loss_flag_count, 0);
    }
}
