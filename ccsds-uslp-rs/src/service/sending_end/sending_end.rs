use ccsds_cop1_rs::function::Timer;
use ccsds_cop1_rs::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
use ccsds_cop1_rs::service::response::ResponseType;
use core::slice::IterMut;
use crate::function::AccessServiceDataUnitConstructionIterator;
use crate::function::ApplySecurity;
use crate::function::ChannelCodingRequest;
use crate::function::PacketConstructionIterator;
use crate::function::TransferFrameDataFieldConstructionError;
use crate::function::TransferFrameDataFieldRequest;
use crate::function::all_frames_generation_function::AllFramesGenerationFunctionInput;
use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use crate::function::master_channel_generation_function::MasterChannelGenerationFunctionInput;
use crate::function::master_channel_generation_function::master_channel_generation_function::MasterChannelGenerationFunction;
use crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction;
use crate::function::multiplexer_access_point_access_service_data_unit_generation_function::multiplexer_access_point_access_service_data_unit_generation_function::MultiplexerAccessPointAccessServiceDataUnitGenerationFunction;
use crate::function::multiplexer_access_point_multiplexing_function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunction;
use crate::function::multiplexer_access_point_octet_stream_processing_function::multiplexer_access_point_octet_stream_processing_function::MultiplexerAccessPointOctetStreamProcessingFunction;
use crate::function::multiplexer_access_point_octet_stream_processing_function::multiplexer_access_point_octet_stream_processing_function::OctetStreamProcessing;
use crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunction;
use crate::function::transfer_frame_address;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionInput;
use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::GeneratedOutput;
use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
use crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
use crate::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunction;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::ProtocolControlCommandFlag;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::ServiceType;
use crate::service::UslpSpaceDataLinkProtocolParameters;
use crate::service::communications_operation_procedures_management_service::directive_request::DirectiveRequest;
use crate::service::insert_service::insert_request::InsertRequest;
use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
use crate::service::multiplexer_access_point_octet_stream_service::octet_stream_request::OctetStreamRequest;
use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
use crate::service::sending_end::SendingEndOutput;
use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

pub use crate::service::sending_end::SendingEndError;

type ProviderError<Security> = SendingEndError<<Security as ApplySecurity>::Error>;

/// CCSDS 732.1-B-3 - 4.2.1 Overview
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TransferFrameEntry {
    VirtualChannelGeneration,
    VirtualChannelFrameService,
    MasterChannelFrameService,
}

/// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
pub struct SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
{
    pub multiplexer_access_point_packet_processing_functions: &'p mut [MultiplexerAccessPointPacketProcessingFunction<'c, 'b>],
    pub multiplexer_access_point_access_service_data_unit_generation_functions: &'p mut [MultiplexerAccessPointAccessServiceDataUnitGenerationFunction<'c, 'b>],
    pub multiplexer_access_point_octet_stream_processing_functions: &'p mut [MultiplexerAccessPointOctetStreamProcessingFunction<'b>],
    pub multiplexer_access_point_multiplexing_functions: &'p [MultiplexerAccessPointMultiplexingFunction<'c>],
    pub virtual_channel_packet_processing_functions: &'p mut [VirtualChannelPacketProcessingFunction<'c, 'b>],
    pub virtual_channel_generation_functions: &'p mut [VirtualChannelGenerationFunction<'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>],
    pub virtual_channel_multiplexing_functions: &'p [VirtualChannelMultiplexingFunction<'c>],
    pub master_channel_generation_functions: &'p mut [MasterChannelGenerationFunction<'c, 'b>],
    pub master_channel_multiplexing_function: Option<MasterChannelMultiplexingFunction<'c, 'b>>,
    pub all_frames_generation_function: AllFramesGenerationFunction<'c, 'b>,
    pub transfer_frame_data_field_buffer: &'p mut [u8],
    pub virtual_channel_frame_services: &'c [GlobalVirtualChannelIdentifier],
    pub master_channel_frame_services: &'c [MasterChannelIdentifier],
}

/// CCSDS 732.1-B-3 - 4.2.1 Overview
struct TransferFrameDelivery<'x, 'c, 'b> {
    virtual_channel_multiplexing_functions: &'x [VirtualChannelMultiplexingFunction<'c>],
    master_channel_generation_functions: &'x mut [MasterChannelGenerationFunction<'c, 'b>],
    master_channel_multiplexing_function: &'x mut Option<MasterChannelMultiplexingFunction<'c, 'b>>,
    all_frames_generation_function: &'x mut AllFramesGenerationFunction<'c, 'b>,
}

impl<'x, 'c, 'b> TransferFrameDelivery<'x, 'c, 'b> {
    /// CCSDS 732.1-B-3 - 4.2.1 Overview
    fn reborrow(&mut self) -> TransferFrameDelivery<'_, 'c, 'b> {
        TransferFrameDelivery {
            virtual_channel_multiplexing_functions: self.virtual_channel_multiplexing_functions,
            master_channel_generation_functions: &mut *self.master_channel_generation_functions,
            master_channel_multiplexing_function: &mut *self.master_channel_multiplexing_function,
            all_frames_generation_function: &mut *self.all_frames_generation_function,
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.1 Overview
    fn transfer<ApplySecurityError>(self, transfer_frame_entry: TransferFrameEntry, transfer_frame: &[u8], repetitions: Option<u32>) -> Result<ChannelCodingRequest<'x>, SendingEndError<ApplySecurityError>> {
        let transfer_frame = match transfer_frame_entry {
            TransferFrameEntry::MasterChannelFrameService => transfer_frame,
            _ => match virtual_channel_multiplexing(self.virtual_channel_multiplexing_functions, transfer_frame) {
                Ok(transfer_frame) => transfer_frame,
                Err(sending_end_error) => return Err(sending_end_error),
            },
        };

        let transfer_frame = match transfer_frame_entry {
            TransferFrameEntry::VirtualChannelGeneration => match master_channel_generation(self.master_channel_generation_functions, transfer_frame) {
                Ok(transfer_frame) => transfer_frame,
                Err(sending_end_error) => return Err(sending_end_error),
            },
            _ => transfer_frame,
        };

        let transfer_frame = match master_channel_multiplexing(self.master_channel_multiplexing_function, transfer_frame) {
            Ok(transfer_frame) => transfer_frame,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let all_frames_generation_function_input = match transfer_frame_entry {
            TransferFrameEntry::VirtualChannelGeneration => AllFramesGenerationFunctionInput::TransferFrame { transfer_frame, repetitions },
            _ => AllFramesGenerationFunctionInput::ExternallyGeneratedTransferFrame { transfer_frame, repetitions },
        };

        all_frames_generation(self.all_frames_generation_function, all_frames_generation_function_input)
    }

    /// CCSDS 732.1-B-3 - 4.2.10.4 Master Channel Multiplexing Function
    fn only_idle_data<ApplySecurityError>(self) -> Result<Option<ChannelCodingRequest<'x>>, SendingEndError<ApplySecurityError>> {
        let transfer_frame = match self.master_channel_multiplexing_function {
            Some(master_channel_multiplexing_function) => match master_channel_multiplexing_function.multiplex(None) {
                Ok(Some(transfer_frame)) => transfer_frame,
                Ok(None) => return Ok(None),
                Err(master_channel_multiplexing_function_error) => return Err(SendingEndError::MasterChannelMultiplexingFunctionError(master_channel_multiplexing_function_error)),
            },
            None => return Ok(None),
        };

        let transfer_frame = match master_channel_generation(self.master_channel_generation_functions, transfer_frame) {
            Ok(transfer_frame) => transfer_frame,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        match all_frames_generation(self.all_frames_generation_function, AllFramesGenerationFunctionInput::TransferFrame { transfer_frame, repetitions: None }) {
            Ok(channel_coding_request) => Ok(Some(channel_coding_request)),
            Err(sending_end_error) => Err(sending_end_error),
        }
    }
}

/// CCSDS 732.1-B-3 - 4.2.1 Overview
struct TransferFrameGeneration<'x, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
{
    multiplexer_access_point_multiplexing_functions: &'x [MultiplexerAccessPointMultiplexingFunction<'c>],
    virtual_channel_generation_functions: &'x mut [VirtualChannelGenerationFunction<'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>],
    transfer_frame_delivery: TransferFrameDelivery<'x, 'c, 'b>,
}

impl<Parameters, TimerImplementation, Security> TransferFrameGeneration<'_, '_, '_, '_, '_, Parameters, TimerImplementation, Security>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
{
    /// CCSDS 732.1-B-3 - 4.2.7 Virtual Channel Generation Function
    fn virtual_channel_generation(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, virtual_channel_generation_function_input: &VirtualChannelGenerationFunctionInput<'_, Parameters>) -> Result<usize, ProviderError<Security>> {
        let index = match self.virtual_channel_generation_functions.iter().position(|virtual_channel_generation_function| virtual_channel_generation_function.matches(global_virtual_channel_identifier)) {
            Some(index) => index,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        match self.virtual_channel_generation_functions[index].generate(virtual_channel_generation_function_input) {
            Ok(()) => Ok(index),
            Err(virtual_channel_generation_function_error) => Err(SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.5 MAP Multiplexing Function
    fn transfer_frame_data_field(&mut self, transfer_frame_data_field_request: TransferFrameDataFieldRequest<'_, Parameters>) -> Result<usize, ProviderError<Security>> {
        let global_virtual_channel_identifier = transfer_frame_data_field_request.global_multiplexer_access_point_identifier.global_virtual_channel_identifier;

        let transfer_frame_data_field_request = match self.multiplexer_access_point_multiplexing_functions.iter().find(|multiplexer_access_point_multiplexing_function| multiplexer_access_point_multiplexing_function.matches(&global_virtual_channel_identifier)) {
            Some(multiplexer_access_point_multiplexing_function) => match multiplexer_access_point_multiplexing_function.multiplex(transfer_frame_data_field_request) {
                Ok(transfer_frame_data_field_request) => transfer_frame_data_field_request,
                Err(multiplexer_access_point_multiplexing_function_error) => return Err(SendingEndError::MultiplexerAccessPointMultiplexingFunctionError(multiplexer_access_point_multiplexing_function_error)),
            },
            None => transfer_frame_data_field_request,
        };

        self.virtual_channel_generation(&global_virtual_channel_identifier, &VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(transfer_frame_data_field_request))
    }

    /// CCSDS 732.1-B-3 - 4.2.2.1.5 MAP Packet Processing for Fixed-Length TFDZ
    fn release(&mut self, global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier, service_type: Option<ServiceType>, transfer_frame_data_field: Option<&[u8]>) -> Result<Option<usize>, ProviderError<Security>> {
        let (service_type, transfer_frame_data_field) = match (service_type, transfer_frame_data_field) {
            (Some(service_type), Some(transfer_frame_data_field)) => (service_type, transfer_frame_data_field),
            _ => return Ok(None),
        };

        match self.transfer_frame_data_field(TransferFrameDataFieldRequest { global_multiplexer_access_point_identifier, transfer_frame_data_field, service_type, service_data_unit_identifier: None }) {
            Ok(index) => Ok(Some(index)),
            Err(sending_end_error) => Err(sending_end_error),
        }
    }
}

#[allow(clippy::type_complexity)]
impl<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security> SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
{
    /// CCSDS 732.1-B-3 - 2.2.5 Restrictions on Services
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        multiplexer_access_point_packet_processing_functions: &'p mut [MultiplexerAccessPointPacketProcessingFunction<'c, 'b>],
        multiplexer_access_point_access_service_data_unit_generation_functions: &'p mut [MultiplexerAccessPointAccessServiceDataUnitGenerationFunction<'c, 'b>],
        multiplexer_access_point_octet_stream_processing_functions: &'p mut [MultiplexerAccessPointOctetStreamProcessingFunction<'b>],
        multiplexer_access_point_multiplexing_functions: &'p [MultiplexerAccessPointMultiplexingFunction<'c>],
        virtual_channel_packet_processing_functions: &'p mut [VirtualChannelPacketProcessingFunction<'c, 'b>],
        virtual_channel_generation_functions: &'p mut [VirtualChannelGenerationFunction<'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>],
        virtual_channel_multiplexing_functions: &'p [VirtualChannelMultiplexingFunction<'c>],
        master_channel_generation_functions: &'p mut [MasterChannelGenerationFunction<'c, 'b>],
        master_channel_multiplexing_function: Option<MasterChannelMultiplexingFunction<'c, 'b>>,
        all_frames_generation_function: AllFramesGenerationFunction<'c, 'b>,
        transfer_frame_data_field_buffer: &'p mut [u8],
        virtual_channel_frame_services: &'c [GlobalVirtualChannelIdentifier],
        master_channel_frame_services: &'c [MasterChannelIdentifier],
    ) -> Result<Self, SendingEndError> {
        for global_virtual_channel_identifier in virtual_channel_frame_services.iter() {
            if virtual_channel_generation_functions.iter().any(|virtual_channel_generation_function| virtual_channel_generation_function.matches(global_virtual_channel_identifier)) {
                return Err(SendingEndError::ViolatedServiceRestriction);
            }
        }

        if !master_channel_frame_services.is_empty() && virtual_channel_generation_functions.iter().any(|virtual_channel_generation_function| virtual_channel_generation_function.frame_operation_procedure.is_some()) {
            return Err(SendingEndError::ViolatedServiceRestriction);
        }

        for master_channel_identifier in master_channel_frame_services.iter() {
            let virtual_channel_generation = virtual_channel_generation_functions.iter().any(|virtual_channel_generation_function| virtual_channel_generation_function.global_virtual_channel_identifier().master_channel_identifier == *master_channel_identifier);
            let virtual_channel_frame_service = virtual_channel_frame_services.iter().any(|global_virtual_channel_identifier| global_virtual_channel_identifier.master_channel_identifier == *master_channel_identifier);
            let master_channel_generation = master_channel_generation_functions.iter().any(|master_channel_generation_function| master_channel_generation_function.matches(master_channel_identifier));

            if virtual_channel_generation || virtual_channel_frame_service || master_channel_generation {
                return Err(SendingEndError::ViolatedServiceRestriction);
            }
        }

        Ok(Self {
            multiplexer_access_point_packet_processing_functions,
            multiplexer_access_point_access_service_data_unit_generation_functions,
            multiplexer_access_point_octet_stream_processing_functions,
            multiplexer_access_point_multiplexing_functions,
            virtual_channel_packet_processing_functions,
            virtual_channel_generation_functions,
            virtual_channel_multiplexing_functions,
            master_channel_generation_functions,
            master_channel_multiplexing_function,
            all_frames_generation_function,
            transfer_frame_data_field_buffer,
            virtual_channel_frame_services,
            master_channel_frame_services,
        })
    }

    /// CCSDS 732.1-B-3 - 3.3.3.2.4 Effect on Receipt
    pub fn multiplexer_access_point_packet_request<'e, 'r, PacketBuffer: AsRef<[u8]>>(&'e mut self, multiplexer_access_point_packet_request: &'r MultiplexerAccessPointPacketRequest<PacketBuffer, Parameters>) -> Result<SendingEndOutputs<'e, 'r, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        let global_multiplexer_access_point_identifier = multiplexer_access_point_packet_request.global_multiplexer_access_point_identifier;
        let service_type = multiplexer_access_point_packet_request.quality_of_service;

        let multiplexer_access_point_packet_processing_function = match self.multiplexer_access_point_packet_processing_functions.iter_mut().find(|multiplexer_access_point_packet_processing_function| multiplexer_access_point_packet_processing_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_packet_processing_function) => multiplexer_access_point_packet_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let released_service_type = if multiplexer_access_point_packet_processing_function.is_empty() { None } else { multiplexer_access_point_packet_processing_function.service_type().filter(|released_service_type| *released_service_type != service_type) };

        if let Err(multiplexer_access_point_packet_processing_function_error) = multiplexer_access_point_packet_processing_function.process(multiplexer_access_point_packet_request.packet_version_number, multiplexer_access_point_packet_request.packet.as_ref(), service_type) {
            return Err(SendingEndError::MultiplexerAccessPointPacketProcessingFunctionError(multiplexer_access_point_packet_processing_function_error));
        }

        let mut transfer_frame_generation = TransferFrameGeneration {
            multiplexer_access_point_multiplexing_functions: self.multiplexer_access_point_multiplexing_functions,
            virtual_channel_generation_functions: self.virtual_channel_generation_functions,
            transfer_frame_delivery: TransferFrameDelivery {
                virtual_channel_multiplexing_functions: self.virtual_channel_multiplexing_functions,
                master_channel_generation_functions: self.master_channel_generation_functions,
                master_channel_multiplexing_function: &mut self.master_channel_multiplexing_function,
                all_frames_generation_function: &mut self.all_frames_generation_function,
            },
        };

        let mut virtual_channel_generation_function = None;

        if released_service_type.is_some() {
            let transfer_frame_data_field = match multiplexer_access_point_packet_processing_function.release() {
                Ok(transfer_frame_data_field) => transfer_frame_data_field,
                Err(multiplexer_access_point_packet_processing_function_error) => return Err(SendingEndError::MultiplexerAccessPointPacketProcessingFunctionError(multiplexer_access_point_packet_processing_function_error)),
            };

            virtual_channel_generation_function = match transfer_frame_generation.release(global_multiplexer_access_point_identifier, released_service_type, transfer_frame_data_field) {
                Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
                Err(sending_end_error) => return Err(sending_end_error),
            };
        }

        match multiplexer_access_point_packet_processing_function.process(multiplexer_access_point_packet_request.packet_version_number, multiplexer_access_point_packet_request.packet.as_ref(), service_type) {
            Ok(packet_construction_iterator) => Ok(SendingEndOutputs::new(transfer_frame_generation, PendingInput::PacketConstruction { packet_construction_iterator, global_multiplexer_access_point_identifier, service_type, service_data_unit_identifier: multiplexer_access_point_packet_request.service_data_unit_identifier }, virtual_channel_generation_function)),
            Err(multiplexer_access_point_packet_processing_function_error) => Err(SendingEndError::MultiplexerAccessPointPacketProcessingFunctionError(multiplexer_access_point_packet_processing_function_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 3.4.3.2.4 Effect On Receipt
    pub fn virtual_channel_packet_request<'e, 'r, PacketBuffer: AsRef<[u8]>>(&'e mut self, virtual_channel_packet_request: &'r VirtualChannelPacketRequest<PacketBuffer, Parameters>) -> Result<SendingEndOutputs<'e, 'r, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: virtual_channel_packet_request.global_virtual_channel_identifier, multiplexer_access_point_identifier: 0 };
        let service_type = virtual_channel_packet_request.service_type;

        let virtual_channel_packet_processing_function = match self.virtual_channel_packet_processing_functions.iter_mut().find(|virtual_channel_packet_processing_function| virtual_channel_packet_processing_function.matches(&virtual_channel_packet_request.global_virtual_channel_identifier)) {
            Some(virtual_channel_packet_processing_function) => virtual_channel_packet_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let released_service_type = if virtual_channel_packet_processing_function.is_empty() { None } else { virtual_channel_packet_processing_function.service_type().filter(|released_service_type| *released_service_type != service_type) };

        if let Err(virtual_channel_packet_processing_function_error) = virtual_channel_packet_processing_function.process(virtual_channel_packet_request.packet_version_number, virtual_channel_packet_request.packet.as_ref(), service_type) {
            return Err(SendingEndError::VirtualChannelPacketProcessingFunctionError(virtual_channel_packet_processing_function_error));
        }

        let mut transfer_frame_generation = TransferFrameGeneration {
            multiplexer_access_point_multiplexing_functions: self.multiplexer_access_point_multiplexing_functions,
            virtual_channel_generation_functions: self.virtual_channel_generation_functions,
            transfer_frame_delivery: TransferFrameDelivery {
                virtual_channel_multiplexing_functions: self.virtual_channel_multiplexing_functions,
                master_channel_generation_functions: self.master_channel_generation_functions,
                master_channel_multiplexing_function: &mut self.master_channel_multiplexing_function,
                all_frames_generation_function: &mut self.all_frames_generation_function,
            },
        };

        let mut virtual_channel_generation_function = None;

        if released_service_type.is_some() {
            let transfer_frame_data_field = match virtual_channel_packet_processing_function.release() {
                Ok(transfer_frame_data_field) => transfer_frame_data_field,
                Err(virtual_channel_packet_processing_function_error) => return Err(SendingEndError::VirtualChannelPacketProcessingFunctionError(virtual_channel_packet_processing_function_error)),
            };

            virtual_channel_generation_function = match transfer_frame_generation.release(global_multiplexer_access_point_identifier, released_service_type, transfer_frame_data_field) {
                Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
                Err(sending_end_error) => return Err(sending_end_error),
            };
        }

        match virtual_channel_packet_processing_function.process(virtual_channel_packet_request.packet_version_number, virtual_channel_packet_request.packet.as_ref(), service_type) {
            Ok(packet_construction_iterator) => Ok(SendingEndOutputs::new(transfer_frame_generation, PendingInput::PacketConstruction { packet_construction_iterator, global_multiplexer_access_point_identifier, service_type, service_data_unit_identifier: virtual_channel_packet_request.service_data_unit_identifier }, virtual_channel_generation_function)),
            Err(virtual_channel_packet_processing_function_error) => Err(SendingEndError::VirtualChannelPacketProcessingFunctionError(virtual_channel_packet_processing_function_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 3.5.3.2.4 Effect on Receipt
    pub fn multiplexer_access_point_access_request<'e, 'r, MultiplexerAccessPointAccessServiceDataUnitBuffer: AsRef<[u8]>>(&'e mut self, multiplexer_access_point_access_request: &'r MultiplexerAccessPointAccessRequest<MultiplexerAccessPointAccessServiceDataUnitBuffer, Parameters>) -> Result<SendingEndOutputs<'e, 'r, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        let global_multiplexer_access_point_identifier = multiplexer_access_point_access_request.global_multiplexer_access_point_identifier;

        let multiplexer_access_point_access_service_data_unit_generation_function = match self.multiplexer_access_point_access_service_data_unit_generation_functions.iter_mut().find(|multiplexer_access_point_access_service_data_unit_generation_function| multiplexer_access_point_access_service_data_unit_generation_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_access_service_data_unit_generation_function) => multiplexer_access_point_access_service_data_unit_generation_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let access_service_data_unit_construction_iterator = match multiplexer_access_point_access_service_data_unit_generation_function.generate(multiplexer_access_point_access_request.multiplexer_access_point_access_service_data_unit.as_ref()) {
            Ok(access_service_data_unit_construction_iterator) => access_service_data_unit_construction_iterator,
            Err(multiplexer_access_point_access_service_data_unit_generation_function_error) => return Err(SendingEndError::MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError(multiplexer_access_point_access_service_data_unit_generation_function_error)),
        };

        let transfer_frame_generation = TransferFrameGeneration {
            multiplexer_access_point_multiplexing_functions: self.multiplexer_access_point_multiplexing_functions,
            virtual_channel_generation_functions: self.virtual_channel_generation_functions,
            transfer_frame_delivery: TransferFrameDelivery {
                virtual_channel_multiplexing_functions: self.virtual_channel_multiplexing_functions,
                master_channel_generation_functions: self.master_channel_generation_functions,
                master_channel_multiplexing_function: &mut self.master_channel_multiplexing_function,
                all_frames_generation_function: &mut self.all_frames_generation_function,
            },
        };

        Ok(SendingEndOutputs::new(transfer_frame_generation, PendingInput::AccessServiceDataUnitConstruction { access_service_data_unit_construction_iterator, global_multiplexer_access_point_identifier, service_type: multiplexer_access_point_access_request.quality_of_service, service_data_unit_identifier: multiplexer_access_point_access_request.service_data_unit_identifier }, None))
    }

    /// CCSDS 732.1-B-3 - 3.6.4.2.4 Effect On Receipt
    pub fn virtual_channel_access_request<'e, 'r, VirtualChannelAccessServiceDataUnitBuffer: AsRef<[u8]>>(&'e mut self, virtual_channel_access_request: &'r VirtualChannelAccessRequest<VirtualChannelAccessServiceDataUnitBuffer, Parameters>) -> Result<SendingEndOutputs<'e, 'r, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        let global_virtual_channel_identifier = virtual_channel_access_request.global_virtual_channel_identifier;
        let virtual_channel_access_service_data_unit = virtual_channel_access_request.virtual_channel_access_service_data_unit.as_ref();

        if virtual_channel_access_service_data_unit.is_empty() {
            return Err(SendingEndError::InvalidServiceDataUnitLength);
        }

        let access_service_data_unit_construction = match self.virtual_channel_generation_functions.iter().find(|virtual_channel_generation_function| virtual_channel_generation_function.matches(&global_virtual_channel_identifier)) {
            Some(virtual_channel_generation_function) => match virtual_channel_generation_function.access_service_data_unit_construction() {
                Some(Ok(access_service_data_unit_construction)) => access_service_data_unit_construction,
                Some(Err(transfer_frame_data_field_construction_error)) => return Err(SendingEndError::TransferFrameDataFieldConstructionError(transfer_frame_data_field_construction_error)),
                None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
            },
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        if self.transfer_frame_data_field_buffer.len() < access_service_data_unit_construction.transfer_frame_data_field_length() {
            return Err(SendingEndError::TransferFrameDataFieldConstructionError(TransferFrameDataFieldConstructionError::InvalidTransferFrameDataFieldLength));
        }

        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier, multiplexer_access_point_identifier: 0 };
        let access_service_data_unit_construction_iterator = AccessServiceDataUnitConstructionIterator::new(access_service_data_unit_construction, self.transfer_frame_data_field_buffer, virtual_channel_access_service_data_unit);

        let transfer_frame_generation = TransferFrameGeneration {
            multiplexer_access_point_multiplexing_functions: self.multiplexer_access_point_multiplexing_functions,
            virtual_channel_generation_functions: self.virtual_channel_generation_functions,
            transfer_frame_delivery: TransferFrameDelivery {
                virtual_channel_multiplexing_functions: self.virtual_channel_multiplexing_functions,
                master_channel_generation_functions: self.master_channel_generation_functions,
                master_channel_multiplexing_function: &mut self.master_channel_multiplexing_function,
                all_frames_generation_function: &mut self.all_frames_generation_function,
            },
        };

        Ok(SendingEndOutputs::new(transfer_frame_generation, PendingInput::AccessServiceDataUnitConstruction { access_service_data_unit_construction_iterator, global_multiplexer_access_point_identifier, service_type: virtual_channel_access_request.service_type, service_data_unit_identifier: virtual_channel_access_request.service_data_unit_identifier }, None))
    }

    /// CCSDS 732.1-B-3 - 3.7.3.2.4 Effect on Receipt
    pub fn octet_stream_request<'e, 'r, OctetStreamDataBuffer: AsRef<[u8]>>(&'e mut self, octet_stream_request: &'r OctetStreamRequest<OctetStreamDataBuffer, Parameters>) -> Result<SendingEndOutputs<'e, 'r, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        let global_multiplexer_access_point_identifier = octet_stream_request.global_multiplexer_access_point_identifier;
        let service_type = octet_stream_request.quality_of_service;

        let multiplexer_access_point_octet_stream_processing_function = match self.multiplexer_access_point_octet_stream_processing_functions.iter_mut().find(|multiplexer_access_point_octet_stream_processing_function| multiplexer_access_point_octet_stream_processing_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_octet_stream_processing_function) => multiplexer_access_point_octet_stream_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let released_service_type = if multiplexer_access_point_octet_stream_processing_function.is_empty() { None } else { multiplexer_access_point_octet_stream_processing_function.service_type().filter(|released_service_type| *released_service_type != service_type) };

        if let Err(multiplexer_access_point_octet_stream_processing_function_error) = multiplexer_access_point_octet_stream_processing_function.process(octet_stream_request.octet_stream_data.as_ref(), service_type) {
            return Err(SendingEndError::MultiplexerAccessPointOctetStreamProcessingFunctionError(multiplexer_access_point_octet_stream_processing_function_error));
        }

        let mut transfer_frame_generation = TransferFrameGeneration {
            multiplexer_access_point_multiplexing_functions: self.multiplexer_access_point_multiplexing_functions,
            virtual_channel_generation_functions: self.virtual_channel_generation_functions,
            transfer_frame_delivery: TransferFrameDelivery {
                virtual_channel_multiplexing_functions: self.virtual_channel_multiplexing_functions,
                master_channel_generation_functions: self.master_channel_generation_functions,
                master_channel_multiplexing_function: &mut self.master_channel_multiplexing_function,
                all_frames_generation_function: &mut self.all_frames_generation_function,
            },
        };

        let mut virtual_channel_generation_function = None;

        if released_service_type.is_some() {
            let transfer_frame_data_field = multiplexer_access_point_octet_stream_processing_function.release();

            virtual_channel_generation_function = match transfer_frame_generation.release(global_multiplexer_access_point_identifier, released_service_type, transfer_frame_data_field) {
                Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
                Err(sending_end_error) => return Err(sending_end_error),
            };
        }

        match multiplexer_access_point_octet_stream_processing_function.process(octet_stream_request.octet_stream_data.as_ref(), service_type) {
            Ok(octet_stream_processing) => Ok(SendingEndOutputs::new(transfer_frame_generation, PendingInput::OctetStreamProcessing { octet_stream_processing, global_multiplexer_access_point_identifier, service_type, service_data_unit_identifier: octet_stream_request.service_data_unit_identifier }, virtual_channel_generation_function)),
            Err(multiplexer_access_point_octet_stream_processing_function_error) => Err(SendingEndError::MultiplexerAccessPointOctetStreamProcessingFunctionError(multiplexer_access_point_octet_stream_processing_function_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 3.8.3.2.4 Effect on Receipt
    pub fn master_channel_operational_control_field_request<OperationalControlFieldServiceDataUnitBuffer: AsRef<[u8]>>(&mut self, master_channel_operational_control_field_request: &MasterChannelOperationalControlFieldRequest<OperationalControlFieldServiceDataUnitBuffer>) -> Result<(), ProviderError<Security>> {
        let global_virtual_channel_identifier = master_channel_operational_control_field_request.global_virtual_channel_identifier;

        let master_channel_generation_function = match self.master_channel_generation_functions.iter_mut().find(|master_channel_generation_function| master_channel_generation_function.matches(&global_virtual_channel_identifier.master_channel_identifier)) {
            Some(master_channel_generation_function) => master_channel_generation_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let operational_control_field_service_data_unit = match OperationalControlFieldServiceDataUnit::new(master_channel_operational_control_field_request.operational_control_field_service_data_unit.as_ref()) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit,
            Err(operational_control_field_service_data_unit_error) => return Err(SendingEndError::OperationalControlFieldServiceDataUnitError(operational_control_field_service_data_unit_error)),
        };

        match master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit { operational_control_field_service_data_unit, global_virtual_channel_identifier }) {
            Ok(_) => Ok(()),
            Err(master_channel_generation_function_error) => Err(SendingEndError::MasterChannelGenerationFunctionError(master_channel_generation_function_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 3.9.3.2.4 Effect on Receipt
    pub fn virtual_channel_frame_request<UslpTransferFrameBuffer: AsRef<[u8]>>(&mut self, virtual_channel_frame_request: &VirtualChannelFrameRequest<UslpTransferFrameBuffer>) -> Result<ChannelCodingRequest<'_>, ProviderError<Security>> {
        if !self.virtual_channel_frame_services.contains(&virtual_channel_frame_request.global_virtual_channel_identifier) {
            return Err(SendingEndError::UnmanagedServiceAccessPoint);
        }

        self.transfer_frame_generation().transfer_frame_delivery.transfer(TransferFrameEntry::VirtualChannelFrameService, virtual_channel_frame_request.frame.as_ref(), None)
    }

    /// CCSDS 732.1-B-3 - 3.10.3.2.4 Effect on Receipt
    pub fn master_channel_frame_request<UslpTransferFrameBuffer: AsRef<[u8]>>(&mut self, master_channel_frame_request: &MasterChannelFrameRequest<UslpTransferFrameBuffer>) -> Result<ChannelCodingRequest<'_>, ProviderError<Security>> {
        if !self.master_channel_frame_services.contains(&master_channel_frame_request.master_channel_identifier) {
            return Err(SendingEndError::UnmanagedServiceAccessPoint);
        }

        self.transfer_frame_generation().transfer_frame_delivery.transfer(TransferFrameEntry::MasterChannelFrameService, master_channel_frame_request.frame.as_ref(), None)
    }

    /// CCSDS 732.1-B-3 - 3.11.3.2.4 Effect on Receipt
    pub fn insert_request<InsertServiceDataUnitBuffer: AsRef<[u8]>>(&mut self, insert_request: &InsertRequest<'_, InsertServiceDataUnitBuffer>) -> Result<(), ProviderError<Security>> {
        if self.all_frames_generation_function.physical_channel().physical_channel_name != insert_request.physical_channel_name {
            return Err(SendingEndError::UnmanagedServiceAccessPoint);
        }

        match self.all_frames_generation_function.generate(AllFramesGenerationFunctionInput::InsertServiceDataUnit(insert_request.insert_service_data_unit.as_ref())) {
            Ok(_) => Ok(()),
            Err(all_frames_generation_function_error) => Err(SendingEndError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 3.12.3.2.4 Effect on Receipt
    pub fn directive_request<'e, 'r>(&'e mut self, directive_request: DirectiveRequest<Parameters>) -> Result<SendingEndOutputs<'e, 'r, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        let global_virtual_channel_identifier = directive_request.global_virtual_channel_identifier;

        self.virtual_channel_generation(&global_virtual_channel_identifier, &VirtualChannelGenerationFunctionInput::DirectiveRequest(directive_request))
    }

    /// CCSDS 732.1-B-3 - 4.2.7.3 FOP Procedure
    pub fn communications_link_control_word_report<'e, 'r>(&'e mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, communications_link_control_word_report: CommunicationsLinkControlWordReport) -> Result<SendingEndOutputs<'e, 'r, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        self.virtual_channel_generation(global_virtual_channel_identifier, &VirtualChannelGenerationFunctionInput::CommunicationsLinkControlWordReport(communications_link_control_word_report))
    }

    /// CCSDS 732.1-B-3 - 4.2.7.3 FOP Procedure
    pub fn timer_expired<'e, 'r>(&'e mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<SendingEndOutputs<'e, 'r, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        self.virtual_channel_generation(global_virtual_channel_identifier, &VirtualChannelGenerationFunctionInput::TimerExpired)
    }

    /// CCSDS 732.1-B-3 - 4.1.4.3.4 Transfer Frame Data Zone
    pub fn release<'e, 'r>(&'e mut self) -> SendingEndOutputs<'e, 'r, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security> {
        let pending_input = PendingInput::Release {
            multiplexer_access_point_packet_processing_functions: self.multiplexer_access_point_packet_processing_functions.iter_mut(),
            multiplexer_access_point_octet_stream_processing_functions: self.multiplexer_access_point_octet_stream_processing_functions.iter_mut(),
            virtual_channel_packet_processing_functions: self.virtual_channel_packet_processing_functions.iter_mut(),
            released: false,
        };

        let transfer_frame_generation = TransferFrameGeneration {
            multiplexer_access_point_multiplexing_functions: self.multiplexer_access_point_multiplexing_functions,
            virtual_channel_generation_functions: self.virtual_channel_generation_functions,
            transfer_frame_delivery: TransferFrameDelivery {
                virtual_channel_multiplexing_functions: self.virtual_channel_multiplexing_functions,
                master_channel_generation_functions: self.master_channel_generation_functions,
                master_channel_multiplexing_function: &mut self.master_channel_multiplexing_function,
                all_frames_generation_function: &mut self.all_frames_generation_function,
            },
        };

        SendingEndOutputs::new(transfer_frame_generation, pending_input, None)
    }

    /// CCSDS 732.1-B-3 - 4.2.1 Overview
    fn transfer_frame_generation(&mut self) -> TransferFrameGeneration<'_, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security> {
        TransferFrameGeneration {
            multiplexer_access_point_multiplexing_functions: self.multiplexer_access_point_multiplexing_functions,
            virtual_channel_generation_functions: self.virtual_channel_generation_functions,
            transfer_frame_delivery: TransferFrameDelivery {
                virtual_channel_multiplexing_functions: self.virtual_channel_multiplexing_functions,
                master_channel_generation_functions: self.master_channel_generation_functions,
                master_channel_multiplexing_function: &mut self.master_channel_multiplexing_function,
                all_frames_generation_function: &mut self.all_frames_generation_function,
            },
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.7 Virtual Channel Generation Function
    fn virtual_channel_generation<'e, 'r>(&'e mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, virtual_channel_generation_function_input: &VirtualChannelGenerationFunctionInput<'_, Parameters>) -> Result<SendingEndOutputs<'e, 'r, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, ProviderError<Security>> {
        let mut transfer_frame_generation = self.transfer_frame_generation();

        match transfer_frame_generation.virtual_channel_generation(global_virtual_channel_identifier, virtual_channel_generation_function_input) {
            Ok(index) => Ok(SendingEndOutputs::new(transfer_frame_generation, PendingInput::None, Some(index))),
            Err(sending_end_error) => Err(sending_end_error),
        }
    }
}

/// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
enum PendingInput<'e, 'r, 'c, 'b, Parameters: UslpSpaceDataLinkProtocolParameters> {
    None,
    PacketConstruction { packet_construction_iterator: PacketConstructionIterator<'e, 'c, 'b, 'r>, global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier, service_type: ServiceType, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier },
    AccessServiceDataUnitConstruction { access_service_data_unit_construction_iterator: AccessServiceDataUnitConstructionIterator<'e, 'c, 'r>, global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier, service_type: ServiceType, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier },
    OctetStreamProcessing { octet_stream_processing: OctetStreamProcessing<'e, 'b, 'r>, global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier, service_type: ServiceType, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier },
    Release { multiplexer_access_point_packet_processing_functions: IterMut<'e, MultiplexerAccessPointPacketProcessingFunction<'c, 'b>>, multiplexer_access_point_octet_stream_processing_functions: IterMut<'e, MultiplexerAccessPointOctetStreamProcessingFunction<'b>>, virtual_channel_packet_processing_functions: IterMut<'e, VirtualChannelPacketProcessingFunction<'c, 'b>>, released: bool },
}

/// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
enum NextInput {
    None,
    VirtualChannelGeneration(usize),
    OnlyIdleData,
}

/// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
pub struct SendingEndOutputs<'e, 'r, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
{
    transfer_frame_generation: TransferFrameGeneration<'e, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>,
    pending_input: PendingInput<'e, 'r, 'c, 'b, Parameters>,
    virtual_channel_generation_function: Option<usize>,
    transfer_frame: Option<(usize, ServiceType, ProtocolControlCommandFlag)>,
    rejected: bool,
}

impl<'e, 'r, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security> SendingEndOutputs<'e, 'r, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
{
    /// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
    fn new(transfer_frame_generation: TransferFrameGeneration<'e, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, pending_input: PendingInput<'e, 'r, 'c, 'b, Parameters>, virtual_channel_generation_function: Option<usize>) -> Self {
        Self { transfer_frame_generation, pending_input, virtual_channel_generation_function, transfer_frame: None, rejected: false }
    }

    /// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
    pub fn poll(&mut self) -> Result<Option<SendingEndOutput<'_, Parameters>>, ProviderError<Security>> {
        if self.rejected {
            self.rejected = false;

            if let Err(sending_end_error) = self.response(false) {
                return Err(sending_end_error);
            }
        }

        let generated = loop {
            let index = match self.virtual_channel_generation_function {
                Some(index) => index,
                None => match self.next_input() {
                    Ok(NextInput::VirtualChannelGeneration(index)) => {
                        self.virtual_channel_generation_function = Some(index);

                        index
                    },
                    Ok(NextInput::OnlyIdleData) => break None,
                    Ok(NextInput::None) => {
                        self.pending_input = PendingInput::None;

                        return Ok(None);
                    },
                    Err(sending_end_error) => {
                        self.pending_input = PendingInput::None;

                        return Err(sending_end_error);
                    },
                },
            };

            match self.transfer_frame_generation.virtual_channel_generation_functions[index].next_output() {
                Ok(Some(GeneratedOutput::TransferFrame(generated_transfer_frame))) => break Some((index, generated_transfer_frame)),
                Ok(Some(GeneratedOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))) => return Ok(Some(SendingEndOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))),
                Ok(None) => self.virtual_channel_generation_function = None,
                Err(virtual_channel_generation_function_error) => {
                    self.virtual_channel_generation_function = None;
                    self.pending_input = PendingInput::None;

                    return Err(SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error));
                },
            }
        };

        let (index, generated_transfer_frame) = match generated {
            Some(generated) => generated,
            None => {
                self.pending_input = PendingInput::None;

                return match self.transfer_frame_generation.transfer_frame_delivery.reborrow().only_idle_data() {
                    Ok(channel_coding_request) => Ok(channel_coding_request.map(SendingEndOutput::ChannelCodingRequest)),
                    Err(sending_end_error) => Err(sending_end_error),
                };
            },
        };

        let transfer_frame = self.transfer_frame_generation.virtual_channel_generation_functions[index].transfer_frame(&generated_transfer_frame);

        self.transfer_frame = Some((index, generated_transfer_frame.service_type, generated_transfer_frame.protocol_control_command_flag));

        match self.transfer_frame_generation.transfer_frame_delivery.reborrow().transfer(TransferFrameEntry::VirtualChannelGeneration, transfer_frame, generated_transfer_frame.repetitions) {
            Ok(channel_coding_request) => Ok(Some(SendingEndOutput::ChannelCodingRequest(channel_coding_request))),
            Err(sending_end_error) => {
                self.rejected = true;

                Err(sending_end_error)
            },
        }
    }

    /// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
    pub fn response(&mut self, accepted: bool) -> Result<(), ProviderError<Security>> {
        let (index, service_type, protocol_control_command_flag) = match self.transfer_frame.take() {
            Some(transfer_frame) => transfer_frame,
            None => return Ok(()),
        };

        if !accepted {
            self.pending_input = PendingInput::None;
        }

        let virtual_channel_generation_function = &mut self.transfer_frame_generation.virtual_channel_generation_functions[index];

        if virtual_channel_generation_function.frame_operation_procedure.is_none() {
            return Ok(());
        }

        let response_type = match (service_type, protocol_control_command_flag, accepted) {
            (ServiceType::SequenceControlled, _, true) => ResponseType::AdAccept,
            (ServiceType::SequenceControlled, _, false) => ResponseType::AdReject,
            (ServiceType::Expedited, ProtocolControlCommandFlag::ProtocolControlInformation, true) => ResponseType::BcAccept,
            (ServiceType::Expedited, ProtocolControlCommandFlag::ProtocolControlInformation, false) => ResponseType::BcReject,
            (ServiceType::Expedited, ProtocolControlCommandFlag::UserData, true) => ResponseType::BdAccept,
            (ServiceType::Expedited, ProtocolControlCommandFlag::UserData, false) => ResponseType::BdReject,
        };

        match virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::Response(response_type)) {
            Ok(()) => Ok(()),
            Err(virtual_channel_generation_function_error) => Err(SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
    fn next_input(&mut self) -> Result<NextInput, ProviderError<Security>> {
        let transfer_frame_data_field_request = match &mut self.pending_input {
            PendingInput::None => return Ok(NextInput::None),
            PendingInput::PacketConstruction { packet_construction_iterator, global_multiplexer_access_point_identifier, service_type, service_data_unit_identifier } => match packet_construction_iterator.next_transfer_frame_data_field() {
                Some(transfer_frame_data_field) => TransferFrameDataFieldRequest { global_multiplexer_access_point_identifier: *global_multiplexer_access_point_identifier, transfer_frame_data_field, service_type: *service_type, service_data_unit_identifier: Some(*service_data_unit_identifier) },
                None => return Ok(NextInput::None),
            },
            PendingInput::AccessServiceDataUnitConstruction { access_service_data_unit_construction_iterator, global_multiplexer_access_point_identifier, service_type, service_data_unit_identifier } => match access_service_data_unit_construction_iterator.next_transfer_frame_data_field() {
                Some(transfer_frame_data_field) => TransferFrameDataFieldRequest { global_multiplexer_access_point_identifier: *global_multiplexer_access_point_identifier, transfer_frame_data_field, service_type: *service_type, service_data_unit_identifier: Some(*service_data_unit_identifier) },
                None => return Ok(NextInput::None),
            },
            PendingInput::OctetStreamProcessing { octet_stream_processing, global_multiplexer_access_point_identifier, service_type, service_data_unit_identifier } => match octet_stream_processing.next_transfer_frame_data_field() {
                Some(transfer_frame_data_field) => TransferFrameDataFieldRequest { global_multiplexer_access_point_identifier: *global_multiplexer_access_point_identifier, transfer_frame_data_field, service_type: *service_type, service_data_unit_identifier: Some(*service_data_unit_identifier) },
                None => return Ok(NextInput::None),
            },
            PendingInput::Release { multiplexer_access_point_packet_processing_functions, multiplexer_access_point_octet_stream_processing_functions, virtual_channel_packet_processing_functions, released } => {
                for multiplexer_access_point_packet_processing_function in multiplexer_access_point_packet_processing_functions {
                    let global_multiplexer_access_point_identifier = multiplexer_access_point_packet_processing_function.global_multiplexer_access_point_identifier();
                    let service_type = multiplexer_access_point_packet_processing_function.service_type();

                    let transfer_frame_data_field = match multiplexer_access_point_packet_processing_function.release() {
                        Ok(transfer_frame_data_field) => transfer_frame_data_field,
                        Err(multiplexer_access_point_packet_processing_function_error) => return Err(SendingEndError::MultiplexerAccessPointPacketProcessingFunctionError(multiplexer_access_point_packet_processing_function_error)),
                    };

                    match self.transfer_frame_generation.release(global_multiplexer_access_point_identifier, service_type, transfer_frame_data_field) {
                        Ok(Some(index)) => {
                            *released = true;

                            return Ok(NextInput::VirtualChannelGeneration(index));
                        },
                        Ok(None) => {},
                        Err(sending_end_error) => return Err(sending_end_error),
                    }
                }

                for multiplexer_access_point_octet_stream_processing_function in multiplexer_access_point_octet_stream_processing_functions {
                    let global_multiplexer_access_point_identifier = multiplexer_access_point_octet_stream_processing_function.global_multiplexer_access_point_identifier();
                    let service_type = multiplexer_access_point_octet_stream_processing_function.service_type();
                    let transfer_frame_data_field = multiplexer_access_point_octet_stream_processing_function.release();

                    match self.transfer_frame_generation.release(global_multiplexer_access_point_identifier, service_type, transfer_frame_data_field) {
                        Ok(Some(index)) => {
                            *released = true;

                            return Ok(NextInput::VirtualChannelGeneration(index));
                        },
                        Ok(None) => {},
                        Err(sending_end_error) => return Err(sending_end_error),
                    }
                }

                for virtual_channel_packet_processing_function in virtual_channel_packet_processing_functions {
                    let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: virtual_channel_packet_processing_function.global_virtual_channel_identifier(), multiplexer_access_point_identifier: 0 };
                    let service_type = virtual_channel_packet_processing_function.service_type();

                    let transfer_frame_data_field = match virtual_channel_packet_processing_function.release() {
                        Ok(transfer_frame_data_field) => transfer_frame_data_field,
                        Err(virtual_channel_packet_processing_function_error) => return Err(SendingEndError::VirtualChannelPacketProcessingFunctionError(virtual_channel_packet_processing_function_error)),
                    };

                    match self.transfer_frame_generation.release(global_multiplexer_access_point_identifier, service_type, transfer_frame_data_field) {
                        Ok(Some(index)) => {
                            *released = true;

                            return Ok(NextInput::VirtualChannelGeneration(index));
                        },
                        Ok(None) => {},
                        Err(sending_end_error) => return Err(sending_end_error),
                    }
                }

                return Ok(if *released { NextInput::None } else { NextInput::OnlyIdleData });
            },
        };

        match self.transfer_frame_generation.transfer_frame_data_field(transfer_frame_data_field_request) {
            Ok(index) => Ok(NextInput::VirtualChannelGeneration(index)),
            Err(sending_end_error) => Err(sending_end_error),
        }
    }
}

/// CCSDS 732.1-B-3 - 4.2.8 Virtual Channel Multiplexing Function
fn virtual_channel_multiplexing<'a, ApplySecurityError>(virtual_channel_multiplexing_functions: &[VirtualChannelMultiplexingFunction<'_>], transfer_frame: &'a [u8]) -> Result<&'a [u8], SendingEndError<ApplySecurityError>> {
    let master_channel_identifier = match transfer_frame_address(transfer_frame) {
        Some(transfer_frame_address) => transfer_frame_address.global_multiplexer_access_point_identifier.global_virtual_channel_identifier.master_channel_identifier,
        None => return Err(SendingEndError::VirtualChannelMultiplexingFunctionError(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength)),
    };

    match virtual_channel_multiplexing_functions.iter().find(|virtual_channel_multiplexing_function| virtual_channel_multiplexing_function.matches(&master_channel_identifier)) {
        Some(virtual_channel_multiplexing_function) => match virtual_channel_multiplexing_function.multiplex(transfer_frame) {
            Ok(transfer_frame) => Ok(transfer_frame),
            Err(virtual_channel_multiplexing_function_error) => Err(SendingEndError::VirtualChannelMultiplexingFunctionError(virtual_channel_multiplexing_function_error)),
        },
        None => Ok(transfer_frame),
    }
}

/// CCSDS 732.1-B-3 - 4.2.9 Master Channel Generation Function
fn master_channel_generation<'a, ApplySecurityError>(master_channel_generation_functions: &'a mut [MasterChannelGenerationFunction<'_, '_>], transfer_frame: &'a [u8]) -> Result<&'a [u8], SendingEndError<ApplySecurityError>> {
    let master_channel_identifier = match transfer_frame_address(transfer_frame) {
        Some(transfer_frame_address) => transfer_frame_address.global_multiplexer_access_point_identifier.global_virtual_channel_identifier.master_channel_identifier,
        None => return Ok(transfer_frame),
    };

    match master_channel_generation_functions.iter_mut().find(|master_channel_generation_function| master_channel_generation_function.matches(&master_channel_identifier)) {
        Some(master_channel_generation_function) => match master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(transfer_frame)) {
            Ok(Some(transfer_frame)) => Ok(transfer_frame),
            Ok(None) => unreachable!(),
            Err(master_channel_generation_function_error) => Err(SendingEndError::MasterChannelGenerationFunctionError(master_channel_generation_function_error)),
        },
        None => Ok(transfer_frame),
    }
}

/// CCSDS 732.1-B-3 - 4.2.10 Master Channel Multiplexing Function
fn master_channel_multiplexing<'a, ApplySecurityError>(master_channel_multiplexing_function: &'a mut Option<MasterChannelMultiplexingFunction<'_, '_>>, transfer_frame: &'a [u8]) -> Result<&'a [u8], SendingEndError<ApplySecurityError>> {
    match master_channel_multiplexing_function {
        Some(master_channel_multiplexing_function) => match master_channel_multiplexing_function.multiplex(Some(transfer_frame)) {
            Ok(Some(transfer_frame)) => Ok(transfer_frame),
            Ok(None) => Ok(transfer_frame),
            Err(master_channel_multiplexing_function_error) => Err(SendingEndError::MasterChannelMultiplexingFunctionError(master_channel_multiplexing_function_error)),
        },
        None => Ok(transfer_frame),
    }
}

/// CCSDS 732.1-B-3 - 4.2.11 All Frames Generation Function
fn all_frames_generation<'a, ApplySecurityError>(all_frames_generation_function: &'a mut AllFramesGenerationFunction<'_, '_>, all_frames_generation_function_input: AllFramesGenerationFunctionInput<'_>) -> Result<ChannelCodingRequest<'a>, SendingEndError<ApplySecurityError>> {
    match all_frames_generation_function.generate(all_frames_generation_function_input) {
        Ok(Some(channel_coding_request)) => Ok(channel_coding_request),
        Ok(None) => unreachable!(),
        Err(all_frames_generation_function_error) => Err(SendingEndError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
    }
}

#[cfg(test)]
pub(crate) mod test {
    use crate::service::sending_end::SendingEndOutput;
    use ccsds_cop1_rs::service::asynchronous_notification::NotificationType as AsynchronousNotificationType;
    use ccsds_cop1_rs::function::frame_operation_procedure::State;
    use ccsds_cop1_rs::service::asynchronous_notification::ReasonCode;
    use ccsds_cop1_rs::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
    use ccsds_cop1_rs::service::directive_notification::NotificationType;
    use ccsds_cop1_rs::service::directive_request::DirectiveType;
    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_generation_function::master_channel_generation_function::MasterChannelGenerationFunction;
    use crate::function::multiplexer_access_point_access_service_data_unit_generation_function::multiplexer_access_point_access_service_data_unit_generation_function::MultiplexerAccessPointAccessServiceDataUnitGenerationFunction;
    use crate::function::multiplexer_access_point_octet_stream_processing_function::multiplexer_access_point_octet_stream_processing_function::MultiplexerAccessPointOctetStreamProcessingFunction;
    use crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunction;
    use crate::function::test::frame_operation_procedure_fixture;
    use crate::function::test::space_packet;
    use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
    use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
    use crate::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunction;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::MasterChannelIdentifier;
    use crate::service::ServiceType;
    use crate::service::communications_operation_procedures_management_service::async_notify_indication::AsyncNotifyIndication;
    use crate::service::communications_operation_procedures_management_service::directive_notify_indication::DirectiveNotifyIndication;
    use crate::service::communications_operation_procedures_management_service::directive_request::DirectiveRequest;
    use crate::service::insert_service::insert_request::InsertRequest;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
    use crate::service::multiplexer_access_point_octet_stream_service::octet_stream_request::OctetStreamRequest;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
    use crate::service::sending_end::SendingEndError;
    use crate::service::sending_end::sending_end::SendingEnd;
    use crate::service::test::DIRECTIVE_IDENTIFIER;
    use crate::service::test::Loopback;
    use crate::service::test::NotificationRecorder;
    use crate::service::test::OTHER_SPACECRAFT_IDENTIFIER;
    use crate::service::test::SERVICE_DATA_UNIT_IDENTIFIER;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::TestParameters;
    use crate::service::test::expect;
    use crate::service::test::global_multiplexer_access_point_identifier;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::loopback_fixture;
    use crate::service::test::master_channel_identifier;
    use crate::service::test::master_channels;
    use crate::service::test::transfer;
    use crate::service::test::virtual_channels;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    fn violates_service_restriction(virtual_channel_frame_services: &[GlobalVirtualChannelIdentifier], master_channel_frame_services: &[MasterChannelIdentifier]) -> bool {
        let physical_channel = physical_channel(TransferFrameType::VariableLength, TRANSFER_FRAME_LENGTH, false);
        let master_channels = master_channels();
        let virtual_channels = virtual_channels();
        let master_channel = master_channels[0];

        frame_operation_procedure_fixture!(frame_operation_procedure, 3, State::Active);

        let mut virtual_channel_generation_buffer = [0u8; 2 * TRANSFER_FRAME_LENGTH];
        let mut virtual_channel_generation_functions = [expect(VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channels[2], Some(frame_operation_procedure), NoSpaceDataLinkSecurity, &mut virtual_channel_generation_buffer))];
        let mut master_channel_generation_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let mut master_channel_generation_functions = [expect(MasterChannelGenerationFunction::new(physical_channel, master_channel, &virtual_channels, &mut master_channel_generation_buffer))];
        let mut all_frames_generation_buffer = [0u8; TRANSFER_FRAME_LENGTH];
        let all_frames_generation_function = expect(AllFramesGenerationFunction::new(physical_channel, &mut all_frames_generation_buffer));
        let mut multiplexer_access_point_packet_processing_functions: [MultiplexerAccessPointPacketProcessingFunction<'_, '_>; 0] = [];
        let mut multiplexer_access_point_access_service_data_unit_generation_functions: [MultiplexerAccessPointAccessServiceDataUnitGenerationFunction<'_, '_>; 0] = [];
        let mut multiplexer_access_point_octet_stream_processing_functions: [MultiplexerAccessPointOctetStreamProcessingFunction<'_>; 0] = [];
        let mut virtual_channel_packet_processing_functions: [VirtualChannelPacketProcessingFunction<'_, '_>; 0] = [];
        let mut transfer_frame_data_field_buffer = [0u8; TRANSFER_FRAME_LENGTH];

        let sending_end = SendingEnd::new(
            &mut multiplexer_access_point_packet_processing_functions,
            &mut multiplexer_access_point_access_service_data_unit_generation_functions,
            &mut multiplexer_access_point_octet_stream_processing_functions,
            &[],
            &mut virtual_channel_packet_processing_functions,
            &mut virtual_channel_generation_functions,
            &[],
            &mut master_channel_generation_functions,
            None,
            all_frames_generation_function,
            &mut transfer_frame_data_field_buffer,
            virtual_channel_frame_services,
            master_channel_frame_services,
        );

        matches!(sending_end, Err(SendingEndError::ViolatedServiceRestriction))
    }

    pub(crate) fn virtual_channel_access_request(virtual_channel_identifier: u8, data: &[u8], service_type: ServiceType) -> VirtualChannelAccessRequest<&'_ [u8], TestParameters> {
        VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: data, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier), service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type }
    }

    pub(crate) fn octet_stream_request(data: &[u8], quality_of_service: ServiceType) -> OctetStreamRequest<&'_ [u8], TestParameters> {
        OctetStreamRequest { octet_stream_data: data, global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 3), service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, quality_of_service }
    }

    #[test]
    fn rejects_unmanaged_service_access_points() {
        loopback_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        let data = [1u8, 2];
        let packet = space_packet::<8>(0x11);
        let operational_control_field_service_data_unit = [1u8, 2, 3, 4];
        let multiplexer_access_point_packet_request = MultiplexerAccessPointPacketRequest { packet: &packet, global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 5), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, quality_of_service: ServiceType::Expedited };
        let multiplexer_access_point_access_request = MultiplexerAccessPointAccessRequest { multiplexer_access_point_access_service_data_unit: &data, global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 1), service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, quality_of_service: ServiceType::Expedited };
        let virtual_channel_packet_request = VirtualChannelPacketRequest { packet: &packet, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };
        let master_channel_operational_control_field_request = MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &operational_control_field_service_data_unit, global_virtual_channel_identifier: global_virtual_channel_identifier(OTHER_SPACECRAFT_IDENTIFIER, 1) };
        let insert_request = InsertRequest { insert_service_data_unit: &data, physical_channel_name: "other" };
        let directive_request: DirectiveRequest<TestParameters> = DirectiveRequest { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0), directive_identifier: DIRECTIVE_IDENTIFIER, directive_type: DirectiveType::SetFopSlidingWindowWidth(4) };

        assert_eq!(sending_end.virtual_channel_access_request(&virtual_channel_access_request(2, &data, ServiceType::Expedited)).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.virtual_channel_access_request(&virtual_channel_access_request(3, &[], ServiceType::Expedited)).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Err(SendingEndError::InvalidServiceDataUnitLength));
        assert_eq!(sending_end.multiplexer_access_point_packet_request(&multiplexer_access_point_packet_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.multiplexer_access_point_access_request(&multiplexer_access_point_access_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.virtual_channel_packet_request(&virtual_channel_packet_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.master_channel_operational_control_field_request(&master_channel_operational_control_field_request), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.insert_request(&insert_request), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.directive_request(directive_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.timer_expired(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0)).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(channel_coding.count, 0);
        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    #[test]
    fn releases_transfer_frame_data_fields_on_quality_of_service_change() {
        loopback_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        assert_eq!(sending_end.octet_stream_request(&octet_stream_request(&[1, 2, 3], ServiceType::Expedited)).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Ok(()));
        assert_eq!(channel_coding.count, 0);
        assert_eq!(sending_end.octet_stream_request(&octet_stream_request(&[4, 5], ServiceType::SequenceControlled)).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Ok(()));
        assert_eq!(channel_coding.count, 1);
        assert_eq!(transfer(&mut sending_end.release(), &mut channel_coding, &mut notification_recorder), Ok(()));
        assert_eq!(channel_coding.count, 2);
        assert_eq!(transfer(&mut sending_end.release(), &mut channel_coding, &mut notification_recorder), Ok(()));
        assert_eq!(channel_coding.count, 2);
        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    #[test]
    fn handles_frame_operation_procedure_events() {
        loopback_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        let global_virtual_channel_identifier = global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3);
        let directive_request: DirectiveRequest<TestParameters> = DirectiveRequest { global_virtual_channel_identifier, directive_identifier: DIRECTIVE_IDENTIFIER, directive_type: DirectiveType::SetFopSlidingWindowWidth(4) };
        let communications_link_control_word_report = CommunicationsLinkControlWordReport { lockout_flag: false, wait_flag: false, retransmit_flag: false, farm_b_counter: 0, report_value: 1 };

        let results = [
            sending_end.virtual_channel_access_request(&virtual_channel_access_request(3, &[1, 2], ServiceType::SequenceControlled)).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)),
            sending_end.timer_expired(&global_virtual_channel_identifier).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)),
            sending_end.communications_link_control_word_report(&global_virtual_channel_identifier, communications_link_control_word_report).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)),
            sending_end.directive_request(directive_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)),
        ];

        assert_eq!(results, [Ok(()), Ok(()), Ok(()), Ok(())]);
        assert_eq!(channel_coding.count, 2);
        assert_eq!(channel_coding.repetitions[0], Some(2));
        assert!(notification_recorder.contains(&CommunicationsOperationProcedureNotification::DirectiveNotifyIndication(DirectiveNotifyIndication { global_virtual_channel_identifier, directive_identifier: DIRECTIVE_IDENTIFIER, notification_type: NotificationType::PositiveConfirmResponseToDirective })));
        assert_eq!(sending_end.timer_expired(&crate::service::test::global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1)).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Err(SendingEndError::VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError::CommunicationsOperationProcedureNotInEffect)));
        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    #[test]
    fn returns_transfer_frames_before_accepting_responses() {
        loopback_fixture!(sending_end, receiving_end);

        let virtual_channel_access_request = virtual_channel_access_request(3, &[1, 2], ServiceType::SequenceControlled);

        match sending_end.virtual_channel_access_request(&virtual_channel_access_request) {
            Ok(mut sending_end_outputs) => {
                let mut notified = false;

                loop {
                    match sending_end_outputs.poll() {
                        Ok(Some(SendingEndOutput::ChannelCodingRequest(_))) => break,
                        Ok(Some(SendingEndOutput::CommunicationsOperationProcedureNotification(_))) => notified = true,
                        Ok(None) => panic!("missing channel coding request"),
                        Err(sending_end_error) => panic!("{sending_end_error:?}"),
                    }
                }

                assert!(notified);
                assert_eq!(sending_end_outputs.response(true), Ok(()));
                assert_eq!(sending_end_outputs.response(true), Ok(()));
                assert!(matches!(sending_end_outputs.poll(), Ok(None)));
            },
            Err(sending_end_error) => panic!("{sending_end_error:?}"),
        }

        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    #[test]
    fn stops_segmentation_on_reject_response() {
        loopback_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        let service_data_unit = [0x11u8; 2 * TRANSFER_FRAME_LENGTH];
        let multiplexer_access_point_access_request: MultiplexerAccessPointAccessRequest<_, TestParameters> = MultiplexerAccessPointAccessRequest { multiplexer_access_point_access_service_data_unit: &service_data_unit, global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 2), service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, quality_of_service: ServiceType::Expedited };

        match sending_end.multiplexer_access_point_access_request(&multiplexer_access_point_access_request) {
            Ok(mut sending_end_outputs) => {
                assert!(matches!(sending_end_outputs.poll(), Ok(Some(SendingEndOutput::ChannelCodingRequest(_)))));
                assert_eq!(sending_end_outputs.response(false), Ok(()));
                assert!(matches!(sending_end_outputs.poll(), Ok(None)));
            },
            Err(sending_end_error) => panic!("{sending_end_error:?}"),
        }

        assert_eq!(sending_end.multiplexer_access_point_access_request(&multiplexer_access_point_access_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Ok(()));
        assert_eq!(channel_coding.count, 3);
        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    #[test]
    fn retains_transfer_frame_data_fields_on_invalid_packets() {
        loopback_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        assert_eq!(sending_end.octet_stream_request(&octet_stream_request(&[1, 2, 3], ServiceType::Expedited)).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Ok(()));
        assert!(sending_end.octet_stream_request(&octet_stream_request(&[], ServiceType::SequenceControlled)).is_err());
        assert_eq!(channel_coding.count, 0);
        assert_eq!(transfer(&mut sending_end.release(), &mut channel_coding, &mut notification_recorder), Ok(()));
        assert_eq!(channel_coding.count, 1);
        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    #[test]
    fn notifies_of_reject_response() {
        loopback_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        channel_coding.failing = true;

        assert_eq!(sending_end.virtual_channel_access_request(&virtual_channel_access_request(3, &[1, 2], ServiceType::Expedited)).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Ok(()));
        assert_eq!(channel_coding.count, 0);
        assert!(notification_recorder.contains(&CommunicationsOperationProcedureNotification::AsyncNotifyIndication(AsyncNotifyIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3), notification_type: AsynchronousNotificationType::Alert(ReasonCode::LowerLayerInterface) })));
        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    #[test]
    fn rejects_violated_service_restrictions() {
        assert!(!violates_service_restriction(&[global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0)], &[]));
        assert!(violates_service_restriction(&[global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3)], &[]));
        assert!(violates_service_restriction(&[global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0)], &[master_channel_identifier(OTHER_SPACECRAFT_IDENTIFIER)]));
    }
}
