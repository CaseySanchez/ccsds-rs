use crate::function::ApplySecurity;
use crate::function::MultiplexingFunctionOutput;
use crate::function::TransferFrameDataFieldRequest;
use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use crate::function::master_channel_generation_function::MasterChannelGenerationFunctionInput;
use crate::function::master_channel_generation_function::master_channel_generation_function::MasterChannelGenerationFunction;
use crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction;
use crate::function::packet_processing_function::packet_processing_function::PacketProcessing;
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

type ProviderError<Security> = SendingEndError<<Security as ApplySecurity>::Error>;

/// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TransferFrameEntry {
    VirtualChannelMultiplexing,
    MasterChannelMultiplexing,
}

/// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
pub struct SendingEnd<'p, 'c, 'b, Security> {
    pub packet_processing_functions: &'p mut [PacketProcessingFunction<'c, 'b>],
    pub virtual_channel_generation_functions: &'p mut [VirtualChannelGenerationFunction<'c, 'b, Security>],
    pub virtual_channel_multiplexing_functions: &'p mut [VirtualChannelMultiplexingFunction<'c, 'b>],
    pub master_channel_generation_functions: &'p mut [MasterChannelGenerationFunction<'c, 'b>],
    pub master_channel_multiplexing_function: Option<MasterChannelMultiplexingFunction<'c, 'b>>,
    pub all_frames_generation_function: AllFramesGenerationFunction<'c, 'b>,
}

/// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
struct FramePipeline<'x, 'c, 'b, Security> {
    virtual_channel_generation_functions: &'x mut [VirtualChannelGenerationFunction<'c, 'b, Security>],
    virtual_channel_multiplexing_functions: &'x mut [VirtualChannelMultiplexingFunction<'c, 'b>],
    master_channel_generation_functions: &'x mut [MasterChannelGenerationFunction<'c, 'b>],
    master_channel_multiplexing_function: &'x mut Option<MasterChannelMultiplexingFunction<'c, 'b>>,
    all_frames_generation_function: &'x mut AllFramesGenerationFunction<'c, 'b>,
}

impl<'x, 'c, 'b, Security: ApplySecurity> FramePipeline<'x, 'c, 'b, Security> {
    /// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
    fn reborrow(&mut self) -> FramePipeline<'_, 'c, 'b, Security> {
        FramePipeline {
            virtual_channel_generation_functions: self.virtual_channel_generation_functions,
            virtual_channel_multiplexing_functions: self.virtual_channel_multiplexing_functions,
            master_channel_generation_functions: self.master_channel_generation_functions,
            master_channel_multiplexing_function: self.master_channel_multiplexing_function,
            all_frames_generation_function: self.all_frames_generation_function,
        }
    }

    /// CCSDS 132.0-B-3 - 4.2.3 Virtual Channel Generation Function
    fn generate(self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, virtual_channel_generation_function_input: VirtualChannelGenerationFunctionInput<'_>) -> Result<Option<ChannelCodingRequest<'x>>, ProviderError<Security>> {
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
            Ok(transfer_frame) => Ok(Some(ChannelCodingRequest { transfer_frame })),
            Err(sending_end_error) => Err(sending_end_error),
        }
    }

    /// CCSDS 132.0-B-3 - 4.2.3 Virtual Channel Generation Function
    fn transfer_frame_data_field_request(self, transfer_frame_data_field_request: TransferFrameDataFieldRequest<'_>) -> Result<Option<ChannelCodingRequest<'x>>, ProviderError<Security>> {
        self.generate(&transfer_frame_data_field_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::TransferFrameDataField { transfer_frame_data_field: transfer_frame_data_field_request.transfer_frame_data_field, first_header_pointer: transfer_frame_data_field_request.first_header_pointer })
    }

    /// CCSDS 132.0-B-3 - 4.2.4.4 Virtual Channel Multiplexing Function
    fn only_idle_data(self) -> Result<Option<ChannelCodingRequest<'x>>, ProviderError<Security>> {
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
            Ok(transfer_frame) => Ok(Some(ChannelCodingRequest { transfer_frame })),
            Err(sending_end_error) => Err(sending_end_error),
        }
    }

    /// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
    fn transfer_frame<'a>(
        virtual_channel_multiplexing_functions: &mut [VirtualChannelMultiplexingFunction<'c, 'b>],
        master_channel_generation_functions: &'a mut [MasterChannelGenerationFunction<'c, 'b>],
        master_channel_multiplexing_function: &mut Option<MasterChannelMultiplexingFunction<'c, 'b>>,
        all_frames_generation_function: &'a mut AllFramesGenerationFunction<'c, 'b>,
        transfer_frame_entry: TransferFrameEntry,
        transfer_frame: &'a [u8],
    ) -> Result<&'a [u8], ProviderError<Security>> {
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

impl<'p, 'c, 'b, Security: ApplySecurity> SendingEnd<'p, 'c, 'b, Security> {
    /// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
    pub fn new(
        packet_processing_functions: &'p mut [PacketProcessingFunction<'c, 'b>],
        virtual_channel_generation_functions: &'p mut [VirtualChannelGenerationFunction<'c, 'b, Security>],
        virtual_channel_multiplexing_functions: &'p mut [VirtualChannelMultiplexingFunction<'c, 'b>],
        master_channel_generation_functions: &'p mut [MasterChannelGenerationFunction<'c, 'b>],
        master_channel_multiplexing_function: Option<MasterChannelMultiplexingFunction<'c, 'b>>,
        all_frames_generation_function: AllFramesGenerationFunction<'c, 'b>,
    ) -> Self {
        Self { packet_processing_functions, virtual_channel_generation_functions, virtual_channel_multiplexing_functions, master_channel_generation_functions, master_channel_multiplexing_function, all_frames_generation_function }
    }

    /// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
    fn split(&mut self) -> (&mut [PacketProcessingFunction<'c, 'b>], FramePipeline<'_, 'c, 'b, Security>) {
        (
            self.packet_processing_functions,
            FramePipeline {
                virtual_channel_generation_functions: self.virtual_channel_generation_functions,
                virtual_channel_multiplexing_functions: self.virtual_channel_multiplexing_functions,
                master_channel_generation_functions: self.master_channel_generation_functions,
                master_channel_multiplexing_function: &mut self.master_channel_multiplexing_function,
                all_frames_generation_function: &mut self.all_frames_generation_function,
            },
        )
    }

    /// CCSDS 132.0-B-3 - 4.2.2.5 Packet Processing Function
    pub fn release(&mut self) -> ChannelCodingRequests<'_, 'c, 'b, Security> {
        let (packet_processing_functions, frame_pipeline) = self.split();

        ChannelCodingRequests { frame_pipeline, procedure: PendingProcedure::Release { packet_processing_functions, index: 0, released: false } }
    }

    /// CCSDS 132.0-B-3 - 3.3.3.2.4 Effect On Receipt
    pub fn virtual_channel_packet_request<'e, PacketBuffer: AsRef<[u8]>>(&'e mut self, virtual_channel_packet_request: &'e VirtualChannelPacketRequest<PacketBuffer>) -> Result<ChannelCodingRequests<'e, 'c, 'b, Security>, ProviderError<Security>> {
        let (packet_processing_functions, frame_pipeline) = self.split();

        let packet_processing_function = match packet_processing_functions.iter_mut().find(|packet_processing_function| packet_processing_function.matches(&virtual_channel_packet_request.global_virtual_channel_identifier)) {
            Some(packet_processing_function) => packet_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        match packet_processing_function.process(virtual_channel_packet_request.packet_version_number, virtual_channel_packet_request.packet.as_ref()) {
            Ok(packet_processing) => Ok(ChannelCodingRequests { frame_pipeline, procedure: PendingProcedure::PacketProcessing(packet_processing) }),
            Err(packet_processing_function_error) => Err(SendingEndError::PacketProcessingFunctionError(packet_processing_function_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.4.3.2.4 Effect On Receipt
    pub fn virtual_channel_access_request<VirtualChannelAccessServiceDataUnitBuffer: AsRef<[u8]>>(&mut self, virtual_channel_access_request: &VirtualChannelAccessRequest<VirtualChannelAccessServiceDataUnitBuffer>) -> Result<Option<ChannelCodingRequest<'_>>, ProviderError<Security>> {
        let (_, frame_pipeline) = self.split();

        frame_pipeline.generate(&virtual_channel_access_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::VirtualChannelAccessServiceDataUnit { virtual_channel_access_service_data_unit: virtual_channel_access_request.virtual_channel_access_service_data_unit.as_ref(), virtual_channel_access_status_fields: virtual_channel_access_request.virtual_channel_access_status_fields })
    }

    /// CCSDS 132.0-B-3 - 3.5.3.2.4 Effect On Receipt
    pub fn virtual_channel_frame_secondary_header_request<FrameSecondaryHeaderServiceDataUnitBuffer: AsRef<[u8]>>(&mut self, virtual_channel_frame_secondary_header_request: &VirtualChannelFrameSecondaryHeaderRequest<FrameSecondaryHeaderServiceDataUnitBuffer>) -> Result<(), ProviderError<Security>> {
        self.virtual_channel_generation(&virtual_channel_frame_secondary_header_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(virtual_channel_frame_secondary_header_request.frame_secondary_header_service_data_unit.as_ref()))
    }

    /// CCSDS 132.0-B-3 - 3.6.3.2.4 Effect On Receipt
    pub fn virtual_channel_operational_control_field_request<OperationalControlFieldServiceDataUnitBuffer: AsRef<[u8]>>(&mut self, virtual_channel_operational_control_field_request: &VirtualChannelOperationalControlFieldRequest<OperationalControlFieldServiceDataUnitBuffer>) -> Result<(), ProviderError<Security>> {
        self.virtual_channel_generation(&virtual_channel_operational_control_field_request.global_virtual_channel_identifier, VirtualChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(virtual_channel_operational_control_field_request.operational_control_field_service_data_unit.as_ref()))
    }

    /// CCSDS 132.0-B-3 - 3.7.3.2.4 Effect On Receipt
    pub fn virtual_channel_frame_request<'e, TmTransferFrameBuffer: AsRef<[u8]>>(&'e mut self, virtual_channel_frame_request: &'e VirtualChannelFrameRequest<TmTransferFrameBuffer>) -> Result<ChannelCodingRequest<'e>, ProviderError<Security>> {
        self.transfer(TransferFrameEntry::VirtualChannelMultiplexing, virtual_channel_frame_request.frame.as_ref())
    }

    /// CCSDS 132.0-B-3 - 3.8.3.2.4 Effect On Receipt
    pub fn master_channel_frame_secondary_header_request<FrameSecondaryHeaderServiceDataUnitBuffer: AsRef<[u8]>>(&mut self, master_channel_frame_secondary_header_request: &MasterChannelFrameSecondaryHeaderRequest<FrameSecondaryHeaderServiceDataUnitBuffer>) -> Result<(), ProviderError<Security>> {
        self.master_channel_generation(&master_channel_frame_secondary_header_request.master_channel_identifier, MasterChannelGenerationFunctionInput::FrameSecondaryHeaderServiceDataUnit(master_channel_frame_secondary_header_request.frame_secondary_header_service_data_unit.as_ref()))
    }

    /// CCSDS 132.0-B-3 - 3.9.3.2.4 Effect On Receipt
    pub fn master_channel_operational_control_field_request<OperationalControlFieldServiceDataUnitBuffer: AsRef<[u8]>>(&mut self, master_channel_operational_control_field_request: &MasterChannelOperationalControlFieldRequest<OperationalControlFieldServiceDataUnitBuffer>) -> Result<(), ProviderError<Security>> {
        self.master_channel_generation(&master_channel_operational_control_field_request.master_channel_identifier, MasterChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit(master_channel_operational_control_field_request.operational_control_field_service_data_unit.as_ref()))
    }

    /// CCSDS 132.0-B-3 - 3.10.3.2.4 Effect On Receipt
    pub fn master_channel_frame_request<'e, TmTransferFrameBuffer: AsRef<[u8]>>(&'e mut self, master_channel_frame_request: &'e MasterChannelFrameRequest<TmTransferFrameBuffer>) -> Result<ChannelCodingRequest<'e>, ProviderError<Security>> {
        self.transfer(TransferFrameEntry::MasterChannelMultiplexing, master_channel_frame_request.frame.as_ref())
    }

    /// CCSDS 132.0-B-3 - 4.2.3 Virtual Channel Generation Function
    fn virtual_channel_generation(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, virtual_channel_generation_function_input: VirtualChannelGenerationFunctionInput<'_>) -> Result<(), ProviderError<Security>> {
        let virtual_channel_generation_function = match self.virtual_channel_generation_functions.iter_mut().find(|virtual_channel_generation_function| virtual_channel_generation_function.matches(global_virtual_channel_identifier)) {
            Some(virtual_channel_generation_function) => virtual_channel_generation_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        match virtual_channel_generation_function.generate(virtual_channel_generation_function_input) {
            Ok(_) => Ok(()),
            Err(virtual_channel_generation_function_error) => Err(SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 4.2.5 Master Channel Generation Function
    fn master_channel_generation(&mut self, master_channel_identifier: &MasterChannelIdentifier, master_channel_generation_function_input: MasterChannelGenerationFunctionInput<'_>) -> Result<(), ProviderError<Security>> {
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
    fn transfer<'e>(&'e mut self, transfer_frame_entry: TransferFrameEntry, transfer_frame: &'e [u8]) -> Result<ChannelCodingRequest<'e>, ProviderError<Security>> {
        match FramePipeline::<'e, 'c, 'b, Security>::transfer_frame(self.virtual_channel_multiplexing_functions, self.master_channel_generation_functions, &mut self.master_channel_multiplexing_function, &mut self.all_frames_generation_function, transfer_frame_entry, transfer_frame) {
            Ok(transfer_frame) => Ok(ChannelCodingRequest { transfer_frame }),
            Err(sending_end_error) => Err(sending_end_error),
        }
    }
}

/// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
enum PendingProcedure<'e, 'c, 'b> {
    PacketProcessing(PacketProcessing<'e, 'c, 'b, 'e>),
    Release { packet_processing_functions: &'e mut [PacketProcessingFunction<'c, 'b>], index: usize, released: bool },
}

/// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
pub struct ChannelCodingRequests<'e, 'c, 'b, Security> {
    frame_pipeline: FramePipeline<'e, 'c, 'b, Security>,
    procedure: PendingProcedure<'e, 'c, 'b>,
}

impl<'c, 'b, Security: ApplySecurity> ChannelCodingRequests<'_, 'c, 'b, Security> {
    /// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
    pub fn poll(&mut self) -> Result<Option<ChannelCodingRequest<'_>>, ProviderError<Security>> {
        match &mut self.procedure {
            PendingProcedure::PacketProcessing(packet_processing) => match packet_processing.next_transfer_frame_data_field() {
                Some(transfer_frame_data_field_request) => self.frame_pipeline.reborrow().transfer_frame_data_field_request(transfer_frame_data_field_request),
                None => Ok(None),
            },
            PendingProcedure::Release { packet_processing_functions, index, released } => {
                while let Some(packet_processing_function) = packet_processing_functions.get_mut(*index) {
                    *index += 1;

                    match packet_processing_function.release() {
                        Ok(Some(transfer_frame_data_field_request)) => {
                            *released = true;

                            return self.frame_pipeline.reborrow().transfer_frame_data_field_request(transfer_frame_data_field_request);
                        },
                        Ok(None) => {},
                        Err(packet_processing_function_error) => {
                            *released = true;

                            return Err(SendingEndError::PacketProcessingFunctionError(packet_processing_function_error));
                        },
                    }
                }

                if *released {
                    return Ok(None);
                }

                *released = true;

                self.frame_pipeline.reborrow().only_idle_data()
            },
        }
    }
}

#[cfg(test)]
pub(crate) mod test {
    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
    use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;
    use crate::service::VirtualChannelAccessStatusFields;
    use crate::service::master_channel_frame_secondary_header_service::master_channel_frame_secondary_header_request::MasterChannelFrameSecondaryHeaderRequest;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
    use crate::service::sending_end::SendingEndError;
    use crate::service::test::LONG_SPACE_PACKET;
    use crate::service::test::Loopback;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::expect;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::loopback_fixture;
    use crate::service::test::master_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_frame_secondary_header_service::virtual_channel_frame_secondary_header_request::VirtualChannelFrameSecondaryHeaderRequest;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_request::VirtualChannelOperationalControlFieldRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    pub(crate) fn transfer_frame(virtual_channel_identifier: u8) -> [u8; TRANSFER_FRAME_LENGTH] {
        let mut transfer_frame = [0xA5u8; TRANSFER_FRAME_LENGTH];

        transfer_frame[0..6].copy_from_slice(&[0x00, 0x11 | (virtual_channel_identifier << 1), 0x00, 0x00, 0x18, 0x00]);

        transfer_frame
    }

    #[test]
    fn creates_only_idle_data_transfer_frames() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut channel_coding = Loopback::new();

        expect(sending_end.master_channel_operational_control_field_request(&MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], master_channel_identifier: master_channel_identifier(1) }));
        channel_coding.store_all(sending_end.release());
        channel_coding.store_all(sending_end.release());

        let first = &channel_coding.buffer[0..TRANSFER_FRAME_LENGTH];
        let second = &channel_coding.buffer[TRANSFER_FRAME_LENGTH..2 * TRANSFER_FRAME_LENGTH];

        assert_eq!(channel_coding.length, 2 * TRANSFER_FRAME_LENGTH);
        assert_eq!(&first[0..6], &[0x00, 0x11, 0x00, 0x00, 0x1F, 0xFE]);
        assert_eq!(&first[6..10], &[0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(&second[0..6], &[0x00, 0x11, 0x01, 0x01, 0x1F, 0xFE]);
    }

    #[test]
    fn transfers_virtual_channel_packet_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut channel_coding = Loopback::new();

        expect(sending_end.master_channel_operational_control_field_request(&MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], master_channel_identifier: master_channel_identifier(1) }));
        channel_coding.store_all(expect(sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        channel_coding.store_all(expect(sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));

        let first = &channel_coding.buffer[0..TRANSFER_FRAME_LENGTH];

        assert_eq!(channel_coding.length, TRANSFER_FRAME_LENGTH);
        assert_eq!(&first[6..18], &LONG_SPACE_PACKET);
    }

    #[test]
    fn rejects_unmanaged_virtual_channel_packet_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), packet_version_number: 0 }), Err(SendingEndError::UnmanagedServiceAccessPoint)));
    }

    #[test]
    fn transfers_virtual_channel_access_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut channel_coding = Loopback::new();

        expect(sending_end.master_channel_operational_control_field_request(&MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], master_channel_identifier: master_channel_identifier(1) }));
        channel_coding.store(expect(sending_end.virtual_channel_access_request(&VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: &[0xC0; 20], virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })));
        channel_coding.store(expect(sending_end.virtual_channel_access_request(&VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: &[0xC0; 20], virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })));

        let first = &channel_coding.buffer[0..TRANSFER_FRAME_LENGTH];

        assert_eq!(channel_coding.length, 2 * TRANSFER_FRAME_LENGTH);
        assert_eq!(&first[6..26], &[0xC0; 20]);
    }

    #[test]
    fn rejects_unmanaged_virtual_channel_access_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(sending_end.virtual_channel_access_request(&VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: &[0xC0; 20], virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 3) }), Err(SendingEndError::UnmanagedServiceAccessPoint)));
    }

    #[test]
    fn propagates_master_channel_generation_function_errors() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(sending_end.virtual_channel_access_request(&VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: &[0xC0; 20], virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) }), Err(SendingEndError::MasterChannelGenerationFunctionError(_))));
    }

    #[test]
    fn rejects_invalid_virtual_channel_access_service_data_units() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(sending_end.virtual_channel_access_request(&VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: &[0xC0; 19], virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) }), Err(SendingEndError::VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError::InvalidVirtualChannelAccessServiceDataUnitLength))));
    }

    #[test]
    fn accepts_virtual_channel_frame_secondary_header_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        let channel_coding = Loopback::new();

        expect(sending_end.virtual_channel_frame_secondary_header_request(&VirtualChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: &[0x01, 0xAB], global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) }));

        assert_eq!(channel_coding.length, 0);
    }

    #[test]
    fn rejects_unmanaged_virtual_channel_frame_secondary_header_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(sending_end.virtual_channel_frame_secondary_header_request(&VirtualChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: &[0x01, 0xAB], global_virtual_channel_identifier: global_virtual_channel_identifier(1, 3) }), Err(SendingEndError::UnmanagedServiceAccessPoint)));
    }

    #[test]
    fn rejects_unconfigured_virtual_channel_frame_secondary_headers() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(sending_end.virtual_channel_frame_secondary_header_request(&VirtualChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: &[0x01, 0xAB], global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0) }), Err(SendingEndError::VirtualChannelGenerationFunctionError(_))));
    }

    #[test]
    fn rejects_unmanaged_virtual_channel_operational_control_field_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(sending_end.virtual_channel_operational_control_field_request(&VirtualChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], global_virtual_channel_identifier: global_virtual_channel_identifier(1, 3) }), Err(SendingEndError::UnmanagedServiceAccessPoint)));
    }

    #[test]
    fn rejects_unconfigured_virtual_channel_operational_control_fields() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(sending_end.virtual_channel_operational_control_field_request(&VirtualChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0) }), Err(SendingEndError::VirtualChannelGenerationFunctionError(_))));
    }

    #[test]
    fn transfers_virtual_channel_frame_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut channel_coding = Loopback::new();
        let virtual_channel_frame = transfer_frame(1);

        expect(sending_end.master_channel_operational_control_field_request(&MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], master_channel_identifier: master_channel_identifier(1) }));
        channel_coding.store(expect(sending_end.virtual_channel_frame_request(&VirtualChannelFrameRequest { frame: &virtual_channel_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })));
        channel_coding.store(expect(sending_end.virtual_channel_frame_request(&VirtualChannelFrameRequest { frame: &virtual_channel_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })));

        assert_eq!(channel_coding.length, 2 * TRANSFER_FRAME_LENGTH);

        let first = &channel_coding.buffer[0..TRANSFER_FRAME_LENGTH];
        let second = &channel_coding.buffer[TRANSFER_FRAME_LENGTH..2 * TRANSFER_FRAME_LENGTH];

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

        assert!(matches!(sending_end.virtual_channel_frame_request(&VirtualChannelFrameRequest { frame: &invalid_virtual_channel_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 3) }), Err(SendingEndError::VirtualChannelMultiplexingFunctionError(_))));
    }

    #[test]
    fn rejects_unmanaged_master_channel_frame_secondary_header_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(sending_end.master_channel_frame_secondary_header_request(&MasterChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: &[0x01, 0xAB], master_channel_identifier: master_channel_identifier(2) }), Err(SendingEndError::UnmanagedServiceAccessPoint)));
    }

    #[test]
    fn rejects_unconfigured_master_channel_frame_secondary_headers() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(sending_end.master_channel_frame_secondary_header_request(&MasterChannelFrameSecondaryHeaderRequest { frame_secondary_header_service_data_unit: &[0x01, 0xAB], master_channel_identifier: master_channel_identifier(1) }), Err(SendingEndError::MasterChannelGenerationFunctionError(_))));
    }

    #[test]
    fn accepts_master_channel_operational_control_field_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut channel_coding = Loopback::new();

        expect(sending_end.master_channel_operational_control_field_request(&MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], master_channel_identifier: master_channel_identifier(1) }));

        channel_coding.store_all(sending_end.release());

        let first = &channel_coding.buffer[0..TRANSFER_FRAME_LENGTH];

        assert_eq!(channel_coding.length, TRANSFER_FRAME_LENGTH);
        assert_eq!(&first[26..30], &[0x01, 0x02, 0x03, 0x04]);
    }

    #[test]
    fn rejects_unmanaged_master_channel_operational_control_field_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        assert!(matches!(sending_end.master_channel_operational_control_field_request(&MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], master_channel_identifier: master_channel_identifier(2) }), Err(SendingEndError::UnmanagedServiceAccessPoint)));
    }

    #[test]
    fn transfers_master_channel_frame_requests() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut channel_coding = Loopback::new();
        let master_channel_frame = transfer_frame(1);

        channel_coding.store(expect(sending_end.master_channel_frame_request(&MasterChannelFrameRequest { frame: &master_channel_frame, master_channel_identifier: master_channel_identifier(1) })));
        channel_coding.store(expect(sending_end.master_channel_frame_request(&MasterChannelFrameRequest { frame: &master_channel_frame, master_channel_identifier: master_channel_identifier(1) })));

        let first = &channel_coding.buffer[0..TRANSFER_FRAME_LENGTH];

        assert_eq!(channel_coding.length, 2 * TRANSFER_FRAME_LENGTH);
        assert_eq!(&first[0..30], &master_channel_frame[0..30]);
        assert_eq!(expect(TmTransferFrame::new(first, true)).frame_error_control_field_decoding_procedure(), 0);
    }
}
