use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::ApplySecurity;
use crate::function::MultiplexingFunctionOutput;
use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use crate::function::master_channel_generation_function::MasterChannelGenerationFunctionInput;
use crate::function::master_channel_generation_function::master_channel_generation_function::MasterChannelGenerationFunction;
use crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction;
use crate::function::packet_processing_function::packet_processing_function::PacketProcessingFunction;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionInput;
use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
use crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::master_channel_frame_secondary_header_service::master_channel_frame_secondary_header_request::MasterChannelFrameSecondaryHeaderRequest;
use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
use crate::service::virtual_channel_frame_secondary_header_service::virtual_channel_frame_secondary_header_request::VirtualChannelFrameSecondaryHeaderRequest;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_request::VirtualChannelOperationalControlFieldRequest;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

pub use crate::service::sending_end::ChannelCodingRequest;
pub use crate::service::sending_end::SendingEndError;

type ProviderError<Security, ChannelCodingError> = SendingEndError<<Security as ApplySecurity>::Error, ChannelCodingError>;

/// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TransferFrameEntry {
    VirtualChannelMultiplexing,
    MasterChannelMultiplexing,
}

/// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
pub struct SendingEnd<'p, 'c, 'b, Security, ChannelCoding> {
    pub packet_processing_functions: &'p mut [PacketProcessingFunction<'c, 'b>],
    pub virtual_channel_generation_functions: &'p mut [VirtualChannelGenerationFunction<'c, 'b, Security>],
    pub virtual_channel_multiplexing_functions: &'p mut [VirtualChannelMultiplexingFunction<'c, 'b>],
    pub master_channel_generation_functions: &'p mut [MasterChannelGenerationFunction<'c, 'b>],
    pub master_channel_multiplexing_function: Option<MasterChannelMultiplexingFunction<'c, 'b>>,
    pub all_frames_generation_function: AllFramesGenerationFunction<'c, 'b>,
    pub channel_coding: ChannelCoding,
}

/// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
struct FramePipeline<'x, 'c, 'b, Security> {
    virtual_channel_generation_functions: &'x mut [VirtualChannelGenerationFunction<'c, 'b, Security>],
    virtual_channel_multiplexing_functions: &'x mut [VirtualChannelMultiplexingFunction<'c, 'b>],
    master_channel_generation_functions: &'x mut [MasterChannelGenerationFunction<'c, 'b>],
    master_channel_multiplexing_function: &'x mut Option<MasterChannelMultiplexingFunction<'c, 'b>>,
    all_frames_generation_function: &'x mut AllFramesGenerationFunction<'c, 'b>,
}

impl<'c, 'b, Security: ApplySecurity> FramePipeline<'_, 'c, 'b, Security> {
    /// CCSDS 132.0-B-3 - 4.2.3 Virtual Channel Generation Function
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

        match Self::transfer_frame(self.virtual_channel_multiplexing_functions, self.master_channel_generation_functions, self.master_channel_multiplexing_function, self.all_frames_generation_function, TransferFrameEntry::VirtualChannelMultiplexing, transfer_frame) {
            Ok(transfer_frame) => Ok(Some(transfer_frame)),
            Err(sending_end_error) => Err(sending_end_error),
        }
    }

    /// CCSDS 132.0-B-3 - 4.2.4.4 Virtual Channel Multiplexing Function
    fn only_idle_data<ChannelCodingError>(&mut self) -> Result<Option<&[u8]>, ProviderError<Security, ChannelCodingError>> {
        let multiplexing_function_output = match self.master_channel_multiplexing_function {
            Some(master_channel_multiplexing_function) => match master_channel_multiplexing_function.multiplex(None) {
                Ok(multiplexing_function_output) => multiplexing_function_output,
                Err(master_channel_multiplexing_function_error) => return Err(SendingEndError::MasterChannelMultiplexingFunctionError(master_channel_multiplexing_function_error)),
            },
            None => match self.virtual_channel_multiplexing_functions.first_mut() {
                Some(virtual_channel_multiplexing_function) => match virtual_channel_multiplexing_function.multiplex(None) {
                    Ok(multiplexing_function_output) => multiplexing_function_output,
                    Err(virtual_channel_multiplexing_function_error) => return Err(SendingEndError::VirtualChannelMultiplexingFunctionError(virtual_channel_multiplexing_function_error)),
                },
                None => None,
            },
        };

        let transfer_frame_data_field_request = match multiplexing_function_output {
            Some(MultiplexingFunctionOutput::OnlyIdleDataTransferFrameDataField(transfer_frame_data_field_request)) => transfer_frame_data_field_request,
            _ => return Ok(None),
        };

        let virtual_channel_generation_function = match self.virtual_channel_generation_functions.iter_mut().find(|virtual_channel_generation_function| virtual_channel_generation_function.matches(&transfer_frame_data_field_request.global_virtual_channel_identifier)) {
            Some(virtual_channel_generation_function) => virtual_channel_generation_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let transfer_frame = match virtual_channel_generation_function.generate(VirtualChannelGenerationFunctionInput::TransferFrameDataField { transfer_frame_data_field: transfer_frame_data_field_request.transfer_frame_data_field, first_header_pointer: transfer_frame_data_field_request.first_header_pointer }) {
            Ok(Some(transfer_frame)) => transfer_frame,
            Ok(None) => return Ok(None),
            Err(virtual_channel_generation_function_error) => return Err(SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
        };

        match Self::transfer_frame(self.virtual_channel_multiplexing_functions, self.master_channel_generation_functions, self.master_channel_multiplexing_function, self.all_frames_generation_function, TransferFrameEntry::VirtualChannelMultiplexing, transfer_frame) {
            Ok(transfer_frame) => Ok(Some(transfer_frame)),
            Err(sending_end_error) => Err(sending_end_error),
        }
    }

    /// CCSDS 132.0-B-3 - 4.2.5 Master Channel Generation Function
    fn master_channel_generation<ChannelCodingError>(&mut self, master_channel_identifier: &MasterChannelIdentifier, master_channel_generation_function_input: MasterChannelGenerationFunctionInput<'_>) -> Result<(), ProviderError<Security, ChannelCodingError>> {
        let master_channel_generation_function = match self.master_channel_generation_functions.iter_mut().find(|master_channel_generation_function| master_channel_generation_function.matches(master_channel_identifier)) {
            Some(master_channel_generation_function) => master_channel_generation_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        match master_channel_generation_function.generate(master_channel_generation_function_input) {
            Ok(_) => Ok(()),
            Err(master_channel_generation_function_error) => Err(SendingEndError::MasterChannelGenerationFunctionError(master_channel_generation_function_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
    fn transfer<'a, ChannelCodingError>(&'a mut self, transfer_frame_entry: TransferFrameEntry, transfer_frame: &'a [u8]) -> Result<&'a [u8], ProviderError<Security, ChannelCodingError>> {
        Self::transfer_frame(self.virtual_channel_multiplexing_functions, self.master_channel_generation_functions, self.master_channel_multiplexing_function, self.all_frames_generation_function, transfer_frame_entry, transfer_frame)
    }

    /// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
    fn transfer_frame<'a, ChannelCodingError>(
        virtual_channel_multiplexing_functions: &mut [VirtualChannelMultiplexingFunction<'c, 'b>],
        master_channel_generation_functions: &'a mut [MasterChannelGenerationFunction<'c, 'b>],
        master_channel_multiplexing_function: &mut Option<MasterChannelMultiplexingFunction<'c, 'b>>,
        all_frames_generation_function: &'a mut AllFramesGenerationFunction<'c, 'b>,
        transfer_frame_entry: TransferFrameEntry,
        transfer_frame: &'a [u8],
    ) -> Result<&'a [u8], ProviderError<Security, ChannelCodingError>> {
        let transfer_frame = match transfer_frame_entry {
            TransferFrameEntry::VirtualChannelMultiplexing => {
                let transfer_frame_primary_header_start = 0usize;
                let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

                let transfer_frame_primary_header = match transfer_frame.get(transfer_frame_primary_header_start..transfer_frame_primary_header_end) {
                    Some(transfer_frame_primary_header) => match TransferFramePrimaryHeader::new(transfer_frame_primary_header) {
                        Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
                        Err(transfer_frame_primary_header_error) => return Err(SendingEndError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
                    },
                    None => return Err(SendingEndError::InvalidTransferFrameLength),
                };

                let master_channel_identifier = MasterChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header);

                if let Some(virtual_channel_multiplexing_function) = virtual_channel_multiplexing_functions.iter_mut().find(|virtual_channel_multiplexing_function| virtual_channel_multiplexing_function.matches(&master_channel_identifier))
                    && let Err(virtual_channel_multiplexing_function_error) = virtual_channel_multiplexing_function.multiplex(Some(transfer_frame))
                {
                    return Err(SendingEndError::VirtualChannelMultiplexingFunctionError(virtual_channel_multiplexing_function_error));
                }

                let master_channel_generation_function = match master_channel_generation_functions.iter_mut().find(|master_channel_generation_function| master_channel_generation_function.matches(&master_channel_identifier)) {
                    Some(master_channel_generation_function) => master_channel_generation_function,
                    None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
                };

                match master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(transfer_frame)) {
                    Ok(Some(transfer_frame)) => transfer_frame,
                    Ok(None) => return Err(SendingEndError::UnmanagedServiceAccessPoint),
                    Err(master_channel_generation_function_error) => return Err(SendingEndError::MasterChannelGenerationFunctionError(master_channel_generation_function_error)),
                }
            },
            TransferFrameEntry::MasterChannelMultiplexing => transfer_frame,
        };

        if let Some(master_channel_multiplexing_function) = master_channel_multiplexing_function
            && let Err(master_channel_multiplexing_function_error) = master_channel_multiplexing_function.multiplex(Some(transfer_frame))
        {
            return Err(SendingEndError::MasterChannelMultiplexingFunctionError(master_channel_multiplexing_function_error));
        }

        match all_frames_generation_function.generate(transfer_frame) {
            Ok(transfer_frame) => Ok(transfer_frame),
            Err(all_frames_generation_function_error) => Err(SendingEndError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
        }
    }
}

impl<'p, 'c, 'b, Security: ApplySecurity, ChannelCoding> SendingEnd<'p, 'c, 'b, Security, ChannelCoding> {
    /// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
    pub fn new(
        packet_processing_functions: &'p mut [PacketProcessingFunction<'c, 'b>],
        virtual_channel_generation_functions: &'p mut [VirtualChannelGenerationFunction<'c, 'b, Security>],
        virtual_channel_multiplexing_functions: &'p mut [VirtualChannelMultiplexingFunction<'c, 'b>],
        master_channel_generation_functions: &'p mut [MasterChannelGenerationFunction<'c, 'b>],
        master_channel_multiplexing_function: Option<MasterChannelMultiplexingFunction<'c, 'b>>,
        all_frames_generation_function: AllFramesGenerationFunction<'c, 'b>,
        channel_coding: ChannelCoding,
    ) -> Self {
        Self { packet_processing_functions, virtual_channel_generation_functions, virtual_channel_multiplexing_functions, master_channel_generation_functions, master_channel_multiplexing_function, all_frames_generation_function, channel_coding }
    }

    /// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
    #[allow(clippy::type_complexity)]
    fn split(&mut self) -> (&mut [PacketProcessingFunction<'c, 'b>], FramePipeline<'_, 'c, 'b, Security>, &mut ChannelCoding) {
        (
            self.packet_processing_functions,
            FramePipeline {
                virtual_channel_generation_functions: self.virtual_channel_generation_functions,
                virtual_channel_multiplexing_functions: self.virtual_channel_multiplexing_functions,
                master_channel_generation_functions: self.master_channel_generation_functions,
                master_channel_multiplexing_function: &mut self.master_channel_multiplexing_function,
                all_frames_generation_function: &mut self.all_frames_generation_function,
            },
            &mut self.channel_coding,
        )
    }

    /// CCSDS 132.0-B-3 - 4.2.2.5 Packet Processing Function
    pub fn release_sync<ChannelCodingError>(&mut self) -> Result<(), ProviderError<Security, ChannelCodingError>>
    where
        ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    {
        let (packet_processing_functions, mut frame_pipeline, channel_coding) = self.split();
        let mut released = false;

        for packet_processing_function in packet_processing_functions.iter_mut() {
            let transfer_frame_data_field_request = match packet_processing_function.release() {
                Ok(Some(transfer_frame_data_field_request)) => transfer_frame_data_field_request,
                Ok(None) => continue,
                Err(packet_processing_function_error) => return Err(SendingEndError::PacketProcessingFunctionError(packet_processing_function_error)),
            };

            let transfer_frame = match frame_pipeline.generate(&transfer_frame_data_field_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::TransferFrameDataField { transfer_frame_data_field: transfer_frame_data_field_request.transfer_frame_data_field, first_header_pointer: transfer_frame_data_field_request.first_header_pointer }) {
                Ok(Some(transfer_frame)) => transfer_frame,
                Ok(None) => continue,
                Err(sending_end_error) => return Err(sending_end_error),
            };

            if let Err(channel_coding_error) = channel_coding.send(&ChannelCodingRequest { transfer_frame }) {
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

        match channel_coding.send(&ChannelCodingRequest { transfer_frame }) {
            Ok(()) => Ok(()),
            Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 4.2.3 Virtual Channel Generation Function
    fn generate_sync<ChannelCodingError>(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, virtual_channel_generation_function_input: VirtualChannelGenerationFunctionInput<'_>) -> Result<(), ProviderError<Security, ChannelCodingError>>
    where
        ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    {
        let (_, mut frame_pipeline, channel_coding) = self.split();

        let transfer_frame = match frame_pipeline.generate(global_virtual_channel_identifier, virtual_channel_generation_function_input) {
            Ok(Some(transfer_frame)) => transfer_frame,
            Ok(None) => return Ok(()),
            Err(sending_end_error) => return Err(sending_end_error),
        };

        match channel_coding.send(&ChannelCodingRequest { transfer_frame }) {
            Ok(()) => Ok(()),
            Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
    fn transfer_sync<ChannelCodingError>(&mut self, transfer_frame_entry: TransferFrameEntry, transfer_frame: &[u8]) -> Result<(), ProviderError<Security, ChannelCodingError>>
    where
        ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    {
        let (_, mut frame_pipeline, channel_coding) = self.split();

        let transfer_frame = match frame_pipeline.transfer(transfer_frame_entry, transfer_frame) {
            Ok(transfer_frame) => transfer_frame,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        match channel_coding.send(&ChannelCodingRequest { transfer_frame }) {
            Ok(()) => Ok(()),
            Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 4.2.2.5 Packet Processing Function
    pub async fn release_async<ChannelCodingError>(&mut self) -> Result<(), ProviderError<Security, ChannelCodingError>>
    where
        ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    {
        let (packet_processing_functions, mut frame_pipeline, channel_coding) = self.split();
        let mut released = false;

        for packet_processing_function in packet_processing_functions.iter_mut() {
            let transfer_frame_data_field_request = match packet_processing_function.release() {
                Ok(Some(transfer_frame_data_field_request)) => transfer_frame_data_field_request,
                Ok(None) => continue,
                Err(packet_processing_function_error) => return Err(SendingEndError::PacketProcessingFunctionError(packet_processing_function_error)),
            };

            let transfer_frame = match frame_pipeline.generate(&transfer_frame_data_field_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::TransferFrameDataField { transfer_frame_data_field: transfer_frame_data_field_request.transfer_frame_data_field, first_header_pointer: transfer_frame_data_field_request.first_header_pointer }) {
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

    /// CCSDS 132.0-B-3 - 4.2.3 Virtual Channel Generation Function
    async fn generate_async<ChannelCodingError>(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, virtual_channel_generation_function_input: VirtualChannelGenerationFunctionInput<'_>) -> Result<(), ProviderError<Security, ChannelCodingError>>
    where
        ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    {
        let (_, mut frame_pipeline, channel_coding) = self.split();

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

    /// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
    async fn transfer_async<ChannelCodingError>(&mut self, transfer_frame_entry: TransferFrameEntry, transfer_frame: &[u8]) -> Result<(), ProviderError<Security, ChannelCodingError>>
    where
        ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
    {
        let (_, mut frame_pipeline, channel_coding) = self.split();

        let transfer_frame = match frame_pipeline.transfer(transfer_frame_entry, transfer_frame) {
            Ok(transfer_frame) => transfer_frame,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        match channel_coding.send(&ChannelCodingRequest { transfer_frame }).await {
            Ok(()) => Ok(()),
            Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
        }
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> SyncSender<VirtualChannelPacketRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.3.3.2.4 Effect On Receipt
    fn send(&mut self, virtual_channel_packet_request: &VirtualChannelPacketRequest<'r>) -> Result<(), Self::Error> {
        let (packet_processing_functions, mut frame_pipeline, channel_coding) = self.split();

        let packet_processing_function = match packet_processing_functions.iter_mut().find(|packet_processing_function| packet_processing_function.matches(&virtual_channel_packet_request.global_virtual_channel_identifier)) {
            Some(packet_processing_function) => packet_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let mut packet_processing = match packet_processing_function.process(virtual_channel_packet_request.packet_version_number, virtual_channel_packet_request.packet.buffer) {
            Ok(packet_processing) => packet_processing,
            Err(packet_processing_function_error) => return Err(SendingEndError::PacketProcessingFunctionError(packet_processing_function_error)),
        };

        while let Some(transfer_frame_data_field_request) = packet_processing.next_transfer_frame_data_field() {
            let transfer_frame = match frame_pipeline.generate(&transfer_frame_data_field_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::TransferFrameDataField { transfer_frame_data_field: transfer_frame_data_field_request.transfer_frame_data_field, first_header_pointer: transfer_frame_data_field_request.first_header_pointer }) {
                Ok(Some(transfer_frame)) => transfer_frame,
                Ok(None) => continue,
                Err(sending_end_error) => return Err(sending_end_error),
            };

            if let Err(channel_coding_error) = channel_coding.send(&ChannelCodingRequest { transfer_frame }) {
                return Err(SendingEndError::ChannelCodingError(channel_coding_error));
            }
        }

        Ok(())
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> AsyncSender<VirtualChannelPacketRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.3.3.2.4 Effect On Receipt
    async fn send(&mut self, virtual_channel_packet_request: &VirtualChannelPacketRequest<'r>) -> Result<(), Self::Error> {
        let (packet_processing_functions, mut frame_pipeline, channel_coding) = self.split();

        let packet_processing_function = match packet_processing_functions.iter_mut().find(|packet_processing_function| packet_processing_function.matches(&virtual_channel_packet_request.global_virtual_channel_identifier)) {
            Some(packet_processing_function) => packet_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let mut packet_processing = match packet_processing_function.process(virtual_channel_packet_request.packet_version_number, virtual_channel_packet_request.packet.buffer) {
            Ok(packet_processing) => packet_processing,
            Err(packet_processing_function_error) => return Err(SendingEndError::PacketProcessingFunctionError(packet_processing_function_error)),
        };

        while let Some(transfer_frame_data_field_request) = packet_processing.next_transfer_frame_data_field() {
            let transfer_frame = match frame_pipeline.generate(&transfer_frame_data_field_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::TransferFrameDataField { transfer_frame_data_field: transfer_frame_data_field_request.transfer_frame_data_field, first_header_pointer: transfer_frame_data_field_request.first_header_pointer }) {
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

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> SyncSender<VirtualChannelAccessRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.4.3.2.4 Effect On Receipt
    fn send(&mut self, virtual_channel_access_request: &VirtualChannelAccessRequest<'r>) -> Result<(), Self::Error> {
        self.generate_sync(&virtual_channel_access_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::VirtualChannelAccessServiceDataUnit { virtual_channel_access_service_data_unit: virtual_channel_access_request.virtual_channel_access_service_data_unit.buffer, virtual_channel_access_status_fields: virtual_channel_access_request.virtual_channel_access_status_fields })
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> AsyncSender<VirtualChannelAccessRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.4.3.2.4 Effect On Receipt
    async fn send(&mut self, virtual_channel_access_request: &VirtualChannelAccessRequest<'r>) -> Result<(), Self::Error> {
        self.generate_async(&virtual_channel_access_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::VirtualChannelAccessServiceDataUnit { virtual_channel_access_service_data_unit: virtual_channel_access_request.virtual_channel_access_service_data_unit.buffer, virtual_channel_access_status_fields: virtual_channel_access_request.virtual_channel_access_status_fields }).await
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> SyncSender<VirtualChannelFrameSecondaryHeaderRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.5.3.2.4 Effect On Receipt
    fn send(&mut self, virtual_channel_frame_secondary_header_request: &VirtualChannelFrameSecondaryHeaderRequest<'r>) -> Result<(), Self::Error> {
        self.generate_sync(&virtual_channel_frame_secondary_header_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(virtual_channel_frame_secondary_header_request.frame_secondary_header_service_data_unit.buffer))
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> AsyncSender<VirtualChannelFrameSecondaryHeaderRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.5.3.2.4 Effect On Receipt
    async fn send(&mut self, virtual_channel_frame_secondary_header_request: &VirtualChannelFrameSecondaryHeaderRequest<'r>) -> Result<(), Self::Error> {
        self.generate_async(&virtual_channel_frame_secondary_header_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(virtual_channel_frame_secondary_header_request.frame_secondary_header_service_data_unit.buffer)).await
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> SyncSender<VirtualChannelOperationalControlFieldRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.6.3.2.4 Effect On Receipt
    fn send(&mut self, virtual_channel_operational_control_field_request: &VirtualChannelOperationalControlFieldRequest<'r>) -> Result<(), Self::Error> {
        self.generate_sync(&virtual_channel_operational_control_field_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(virtual_channel_operational_control_field_request.operational_control_field_service_data_unit.buffer))
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> AsyncSender<VirtualChannelOperationalControlFieldRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.6.3.2.4 Effect On Receipt
    async fn send(&mut self, virtual_channel_operational_control_field_request: &VirtualChannelOperationalControlFieldRequest<'r>) -> Result<(), Self::Error> {
        self.generate_async(&virtual_channel_operational_control_field_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(virtual_channel_operational_control_field_request.operational_control_field_service_data_unit.buffer)).await
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> SyncSender<VirtualChannelFrameRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.7.3.2.4 Effect On Receipt
    fn send(&mut self, virtual_channel_frame_request: &VirtualChannelFrameRequest<'r>) -> Result<(), Self::Error> {
        self.transfer_sync(TransferFrameEntry::VirtualChannelMultiplexing, virtual_channel_frame_request.frame.buffer)
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> AsyncSender<VirtualChannelFrameRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.7.3.2.4 Effect On Receipt
    async fn send(&mut self, virtual_channel_frame_request: &VirtualChannelFrameRequest<'r>) -> Result<(), Self::Error> {
        self.transfer_async(TransferFrameEntry::VirtualChannelMultiplexing, virtual_channel_frame_request.frame.buffer).await
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> SyncSender<MasterChannelFrameSecondaryHeaderRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.8.3.2.4 Effect On Receipt
    fn send(&mut self, master_channel_frame_secondary_header_request: &MasterChannelFrameSecondaryHeaderRequest<'r>) -> Result<(), Self::Error> {
        let (_, mut frame_pipeline, _) = self.split();

        frame_pipeline.master_channel_generation(&master_channel_frame_secondary_header_request.master_channel_identifier, MasterChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(master_channel_frame_secondary_header_request.frame_secondary_header_service_data_unit.buffer))
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> AsyncSender<MasterChannelFrameSecondaryHeaderRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.8.3.2.4 Effect On Receipt
    async fn send(&mut self, master_channel_frame_secondary_header_request: &MasterChannelFrameSecondaryHeaderRequest<'r>) -> Result<(), Self::Error> {
        let (_, mut frame_pipeline, _) = self.split();

        frame_pipeline.master_channel_generation(&master_channel_frame_secondary_header_request.master_channel_identifier, MasterChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(master_channel_frame_secondary_header_request.frame_secondary_header_service_data_unit.buffer))
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> SyncSender<MasterChannelOperationalControlFieldRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.9.3.2.4 Effect On Receipt
    fn send(&mut self, master_channel_operational_control_field_request: &MasterChannelOperationalControlFieldRequest<'r>) -> Result<(), Self::Error> {
        let (_, mut frame_pipeline, _) = self.split();

        frame_pipeline.master_channel_generation(&master_channel_operational_control_field_request.master_channel_identifier, MasterChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(master_channel_operational_control_field_request.operational_control_field_service_data_unit.buffer))
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> AsyncSender<MasterChannelOperationalControlFieldRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.9.3.2.4 Effect On Receipt
    async fn send(&mut self, master_channel_operational_control_field_request: &MasterChannelOperationalControlFieldRequest<'r>) -> Result<(), Self::Error> {
        let (_, mut frame_pipeline, _) = self.split();

        frame_pipeline.master_channel_generation(&master_channel_operational_control_field_request.master_channel_identifier, MasterChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(master_channel_operational_control_field_request.operational_control_field_service_data_unit.buffer))
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> SyncSender<MasterChannelFrameRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> SyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.10.3.2.4 Effect On Receipt
    fn send(&mut self, master_channel_frame_request: &MasterChannelFrameRequest<'r>) -> Result<(), Self::Error> {
        self.transfer_sync(TransferFrameEntry::MasterChannelMultiplexing, master_channel_frame_request.frame.buffer)
    }
}

impl<'p, 'c, 'b, 'r, Security, ChannelCoding, ChannelCodingError> AsyncSender<MasterChannelFrameRequest<'r>> for SendingEnd<'p, 'c, 'b, Security, ChannelCoding>
where
    Security: ApplySecurity,
    ChannelCoding: for<'x> AsyncSender<ChannelCodingRequest<'x>, Error = ChannelCodingError>,
{
    type Error = ProviderError<Security, ChannelCodingError>;

    /// CCSDS 132.0-B-3 - 3.10.3.2.4 Effect On Receipt
    async fn send(&mut self, master_channel_frame_request: &MasterChannelFrameRequest<'r>) -> Result<(), Self::Error> {
        self.transfer_async(TransferFrameEntry::MasterChannelMultiplexing, master_channel_frame_request.frame.buffer).await
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::async_sender::AsyncSender;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
    use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;
    use crate::service::VirtualChannelAccessStatusFields;
    use crate::service::master_channel_frame_secondary_header_service::master_channel_frame_secondary_header_request::MasterChannelFrameSecondaryHeaderRequest;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
    use crate::service::sending_end::SendingEndError;
    use crate::service::test::LONG_SPACE_PACKET;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::block_on;
    use crate::service::test::expect;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::loopback_fixture;
    use crate::service::test::master_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_frame_secondary_header_service::virtual_channel_frame_secondary_header_request::VirtualChannelFrameSecondaryHeaderRequest;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_request::VirtualChannelOperationalControlFieldRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
    use crate::service_data_unit::frame_secondary_header_service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnit;
    use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;
    use crate::service_data_unit::packet::packet::Packet;
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

    fn transfer_frame(virtual_channel_identifier: u8) -> [u8; TRANSFER_FRAME_LENGTH] {
        let mut transfer_frame = [0xA5u8; TRANSFER_FRAME_LENGTH];

        transfer_frame[0..6].copy_from_slice(&[0x00, 0x11 | (virtual_channel_identifier << 1), 0x00, 0x00, 0x18, 0x00]);

        transfer_frame
    }

    #[test]
    fn creates_only_idle_data_transfer_frames() {
        loopback_fixture!(sending_end, _receiving_end);

        expect(SyncSender::send(&mut sending_end, &MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), master_channel_identifier: master_channel_identifier(1) }));
        expect(sending_end.release_sync());
        expect(block_on(sending_end.release_async()));

        let first = &sending_end.channel_coding.buffer[0..TRANSFER_FRAME_LENGTH];
        let second = &sending_end.channel_coding.buffer[TRANSFER_FRAME_LENGTH..2 * TRANSFER_FRAME_LENGTH];

        assert_eq!(sending_end.channel_coding.length, 2 * TRANSFER_FRAME_LENGTH);
        assert_eq!(&first[0..6], &[0x00, 0x11, 0x00, 0x00, 0x1F, 0xFE]);
        assert_eq!(&first[6..10], &[0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(&second[0..6], &[0x00, 0x11, 0x01, 0x01, 0x1F, 0xFE]);
    }

    #[test]
    fn transfers_virtual_channel_packet_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        expect(SyncSender::send(&mut sending_end, &MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), master_channel_identifier: master_channel_identifier(1) }));
        expect(SyncSender::send(&mut sending_end, &VirtualChannelPacketRequest { packet: Packet::new(&LONG_SPACE_PACKET), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 }));
        expect(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelPacketRequest { packet: Packet::new(&LONG_SPACE_PACKET), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));

        let first = &sending_end.channel_coding.buffer[0..TRANSFER_FRAME_LENGTH];

        assert_eq!(sending_end.channel_coding.length, TRANSFER_FRAME_LENGTH);
        assert_eq!(&first[6..18], &LONG_SPACE_PACKET);
    }

    #[test]
    fn rejects_unmanaged_virtual_channel_packet_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        assert_eq!(SyncSender::send(&mut sending_end, &VirtualChannelPacketRequest { packet: Packet::new(&LONG_SPACE_PACKET), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), packet_version_number: 0 }), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelPacketRequest { packet: Packet::new(&LONG_SPACE_PACKET), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), packet_version_number: 0 })), Err(SendingEndError::UnmanagedServiceAccessPoint));
    }

    #[test]
    fn transfers_virtual_channel_access_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        expect(SyncSender::send(&mut sending_end, &MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), master_channel_identifier: master_channel_identifier(1) }));
        expect(SyncSender::send(&mut sending_end, &VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&[0xC0; 20]), virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) }));
        expect(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&[0xC0; 20]), virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })));

        let first = &sending_end.channel_coding.buffer[0..TRANSFER_FRAME_LENGTH];

        assert_eq!(sending_end.channel_coding.length, 2 * TRANSFER_FRAME_LENGTH);
        assert_eq!(&first[6..26], &[0xC0; 20]);
    }

    #[test]
    fn rejects_unmanaged_virtual_channel_access_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        assert_eq!(SyncSender::send(&mut sending_end, &VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&[0xC0; 20]), virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 3) }), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&[0xC0; 20]), virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 3) })), Err(SendingEndError::UnmanagedServiceAccessPoint));
    }

    #[test]
    fn propagates_master_channel_generation_function_errors() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(SyncSender::send(&mut sending_end, &VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&[0xC0; 20]), virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) }), Err(SendingEndError::MasterChannelGenerationFunctionError(_))));
        assert!(matches!(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&[0xC0; 20]), virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })), Err(SendingEndError::MasterChannelGenerationFunctionError(_))));
    }

    #[test]
    fn rejects_invalid_virtual_channel_access_service_data_units() {
        loopback_fixture!(sending_end, _receiving_end);

        assert_eq!(SyncSender::send(&mut sending_end, &VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&[0xC0; 19]), virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) }), Err(SendingEndError::VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError::InvalidVirtualChannelAccessServiceDataUnitLength)));
        assert_eq!(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&[0xC0; 19]), virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })), Err(SendingEndError::VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError::InvalidVirtualChannelAccessServiceDataUnitLength)));
    }

    #[test]
    fn accepts_virtual_channel_frame_secondary_header_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        expect(SyncSender::send(&mut sending_end, &VirtualChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: expect(FrameSecondaryHeaderServiceDataUnit::new(&[0x01, 0xAB])), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) }));
        expect(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: expect(FrameSecondaryHeaderServiceDataUnit::new(&[0x01, 0xAB])), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) })));

        assert_eq!(sending_end.channel_coding.length, 0);
    }

    #[test]
    fn rejects_unmanaged_virtual_channel_frame_secondary_header_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        assert_eq!(SyncSender::send(&mut sending_end, &VirtualChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: expect(FrameSecondaryHeaderServiceDataUnit::new(&[0x01, 0xAB])), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 3) }), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: expect(FrameSecondaryHeaderServiceDataUnit::new(&[0x01, 0xAB])), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 3) })), Err(SendingEndError::UnmanagedServiceAccessPoint));
    }

    #[test]
    fn rejects_unconfigured_virtual_channel_frame_secondary_headers() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(SyncSender::send(&mut sending_end, &VirtualChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: expect(FrameSecondaryHeaderServiceDataUnit::new(&[0x01, 0xAB])), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0) }), Err(SendingEndError::VirtualChannelGenerationFunctionError(_))));
        assert!(matches!(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: expect(FrameSecondaryHeaderServiceDataUnit::new(&[0x01, 0xAB])), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0) })), Err(SendingEndError::VirtualChannelGenerationFunctionError(_))));
    }

    #[test]
    fn rejects_unmanaged_virtual_channel_operational_control_field_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        assert_eq!(SyncSender::send(&mut sending_end, &VirtualChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 3) }), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 3) })), Err(SendingEndError::UnmanagedServiceAccessPoint));
    }

    #[test]
    fn rejects_unconfigured_virtual_channel_operational_control_fields() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(SyncSender::send(&mut sending_end, &VirtualChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0) }), Err(SendingEndError::VirtualChannelGenerationFunctionError(_))));
        assert!(matches!(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0) })), Err(SendingEndError::VirtualChannelGenerationFunctionError(_))));
    }

    #[test]
    fn transfers_virtual_channel_frame_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        let virtual_channel_frame = transfer_frame(1);

        expect(SyncSender::send(&mut sending_end, &MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), master_channel_identifier: master_channel_identifier(1) }));
        expect(SyncSender::send(&mut sending_end, &VirtualChannelFrameRequest { frame: expect(TmTransferFrame::new(&virtual_channel_frame, true)), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) }));
        expect(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelFrameRequest { frame: expect(TmTransferFrame::new(&virtual_channel_frame, true)), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })));

        assert_eq!(sending_end.channel_coding.length, 2 * TRANSFER_FRAME_LENGTH);

        let first = &sending_end.channel_coding.buffer[0..TRANSFER_FRAME_LENGTH];
        let second = &sending_end.channel_coding.buffer[TRANSFER_FRAME_LENGTH..2 * TRANSFER_FRAME_LENGTH];

        assert_eq!(first[2], 0x00);
        assert_eq!(second[2], 0x01);
        assert_eq!(&first[26..30], &[0x01, 0x02, 0x03, 0x04]);
        assert_eq!(&first[6..26], &virtual_channel_frame[6..26]);
        assert_eq!(expect(TmTransferFrame::new(first, true)).frame_error_control_field_decoding_procedure(), 0);
    }

    #[test]
    fn rejects_unmanaged_virtual_channel_frame_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut invalid_virtual_channel_frame = transfer_frame(3);

        invalid_virtual_channel_frame[1] = 0x17;

        assert!(matches!(SyncSender::send(&mut sending_end, &VirtualChannelFrameRequest { frame: expect(TmTransferFrame::new(&invalid_virtual_channel_frame, true)), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 3) }), Err(SendingEndError::VirtualChannelMultiplexingFunctionError(_))));
        assert!(matches!(block_on(AsyncSender::send(&mut sending_end, &VirtualChannelFrameRequest { frame: expect(TmTransferFrame::new(&invalid_virtual_channel_frame, true)), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 3) })), Err(SendingEndError::VirtualChannelMultiplexingFunctionError(_))));
    }

    #[test]
    fn rejects_unmanaged_master_channel_frame_secondary_header_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        assert_eq!(SyncSender::send(&mut sending_end, &MasterChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: expect(FrameSecondaryHeaderServiceDataUnit::new(&[0x01, 0xAB])), master_channel_identifier: master_channel_identifier(2) }), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(AsyncSender::send(&mut sending_end, &MasterChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: expect(FrameSecondaryHeaderServiceDataUnit::new(&[0x01, 0xAB])), master_channel_identifier: master_channel_identifier(2) })), Err(SendingEndError::UnmanagedServiceAccessPoint));
    }

    #[test]
    fn rejects_unconfigured_master_channel_frame_secondary_headers() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(SyncSender::send(&mut sending_end, &MasterChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: expect(FrameSecondaryHeaderServiceDataUnit::new(&[0x01, 0xAB])), master_channel_identifier: master_channel_identifier(1) }), Err(SendingEndError::MasterChannelGenerationFunctionError(_))));
        assert!(matches!(block_on(AsyncSender::send(&mut sending_end, &MasterChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: expect(FrameSecondaryHeaderServiceDataUnit::new(&[0x01, 0xAB])), master_channel_identifier: master_channel_identifier(1) })), Err(SendingEndError::MasterChannelGenerationFunctionError(_))));
    }

    #[test]
    fn accepts_master_channel_operational_control_field_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        expect(SyncSender::send(&mut sending_end, &MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), master_channel_identifier: master_channel_identifier(1) }));
        expect(block_on(AsyncSender::send(&mut sending_end, &MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), master_channel_identifier: master_channel_identifier(1) })));

        expect(sending_end.release_sync());

        let first = &sending_end.channel_coding.buffer[0..TRANSFER_FRAME_LENGTH];

        assert_eq!(sending_end.channel_coding.length, TRANSFER_FRAME_LENGTH);
        assert_eq!(&first[26..30], &[0x01, 0x02, 0x03, 0x04]);
    }

    #[test]
    fn rejects_unmanaged_master_channel_operational_control_field_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        assert_eq!(SyncSender::send(&mut sending_end, &MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), master_channel_identifier: master_channel_identifier(2) }), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(AsyncSender::send(&mut sending_end, &MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&[0x01, 0x02, 0x03, 0x04])), master_channel_identifier: master_channel_identifier(2) })), Err(SendingEndError::UnmanagedServiceAccessPoint));
    }

    #[test]
    fn transfers_master_channel_frame_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        let master_channel_frame = transfer_frame(1);

        expect(SyncSender::send(&mut sending_end, &MasterChannelFrameRequest { frame: expect(TmTransferFrame::new(&master_channel_frame, true)), master_channel_identifier: master_channel_identifier(1) }));
        expect(block_on(AsyncSender::send(&mut sending_end, &MasterChannelFrameRequest { frame: expect(TmTransferFrame::new(&master_channel_frame, true)), master_channel_identifier: master_channel_identifier(1) })));

        let first = &sending_end.channel_coding.buffer[0..TRANSFER_FRAME_LENGTH];

        assert_eq!(sending_end.channel_coding.length, 2 * TRANSFER_FRAME_LENGTH);
        assert_eq!(&first[0..30], &master_channel_frame[0..30]);
        assert_eq!(expect(TmTransferFrame::new(first, true)).frame_error_control_field_decoding_procedure(), 0);
    }
}
