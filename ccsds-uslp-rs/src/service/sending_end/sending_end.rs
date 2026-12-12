use ccsds_cop1_rs::function::Timer;
use ccsds_cop1_rs::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
use ccsds_cop1_rs::service::response::ResponseType;
use ccsds_io_rs::sender::Sender;

use crate::function::AccessServiceDataUnitConstructionIterator;
use crate::function::ApplySecurity;
use crate::function::ChannelCodingRequest;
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
use crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunction;
use crate::function::transfer_frame_address;
use crate::function::transfer_frame_primary_header;
use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionInput;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionOutput;
use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
use crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
use crate::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunction;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::ProtocolControlCommandFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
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
use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

pub use crate::service::sending_end::SendingEndError;

type ProviderError<Security, ChannelCodingError, UserError> = SendingEndError<<Security as ApplySecurity>::Error, ChannelCodingError, UserError>;

/// CCSDS 732.1-B-3 - 4.2.1 Overview
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TransferFrameEntry {
    VirtualChannelGeneration,
    VirtualChannelFrameService,
    MasterChannelFrameService,
}

/// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
pub struct SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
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
    pub channel_coding: ChannelCoding,
    pub communications_operation_procedure_management_service_user: CommunicationsOperationProcedureManagementServiceUser,
    pub transfer_frame_data_field_buffer: &'p mut [u8],
    pub virtual_channel_frame_services: &'c [GlobalVirtualChannelIdentifier],
    pub master_channel_frame_services: &'c [MasterChannelIdentifier],
}

/// CCSDS 732.1-B-3 - 4.2.1 Overview
struct TransferFrameDelivery<'x, 'c, 'b, ChannelCoding> {
    virtual_channel_multiplexing_functions: &'x [VirtualChannelMultiplexingFunction<'c>],
    master_channel_generation_functions: &'x mut [MasterChannelGenerationFunction<'c, 'b>],
    master_channel_multiplexing_function: &'x mut Option<MasterChannelMultiplexingFunction<'c, 'b>>,
    all_frames_generation_function: &'x mut AllFramesGenerationFunction<'c, 'b>,
    channel_coding: &'x mut ChannelCoding,
}

impl<'c, 'b, ChannelCoding> TransferFrameDelivery<'_, 'c, 'b, ChannelCoding> {
    /// CCSDS 732.1-B-3 - 4.2.1 Overview
    async fn transfer<ApplySecurityError, ChannelCodingError, UserError>(&mut self, transfer_frame_entry: TransferFrameEntry, transfer_frame: &[u8], repetitions: Option<u32>) -> Result<(), SendingEndError<ApplySecurityError, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
    {
        let transfer_frame = match transfer_frame_entry {
            TransferFrameEntry::MasterChannelFrameService => transfer_frame,
            _ => match virtual_channel_multiplexing(self.virtual_channel_multiplexing_functions, transfer_frame) {
                Ok(transfer_frame) => transfer_frame,
                Err(sending_end_error) => return Err(sending_end_error),
            },
        };

        let transfer_frame = match transfer_frame_entry {
            TransferFrameEntry::VirtualChannelGeneration => match master_channel_generation(self.master_channel_generation_functions, transfer_frame) {
                Ok(Some(transfer_frame)) => transfer_frame,
                Ok(None) => return Ok(()),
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

        all_frames_generation(self.all_frames_generation_function, self.channel_coding, all_frames_generation_function_input).await
    }

    /// CCSDS 732.1-B-3 - 4.2.10.4 Master Channel Multiplexing Function
    async fn only_idle_data<ApplySecurityError, ChannelCodingError, UserError>(&mut self) -> Result<bool, SendingEndError<ApplySecurityError, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
    {
        let transfer_frame = match self.master_channel_multiplexing_function {
            Some(master_channel_multiplexing_function) => match master_channel_multiplexing_function.multiplex(None) {
                Ok(Some(transfer_frame)) => transfer_frame,
                Ok(None) => return Ok(false),
                Err(master_channel_multiplexing_function_error) => return Err(SendingEndError::MasterChannelMultiplexingFunctionError(master_channel_multiplexing_function_error)),
            },
            None => return Ok(false),
        };

        let transfer_frame = match master_channel_generation(self.master_channel_generation_functions, transfer_frame) {
            Ok(Some(transfer_frame)) => transfer_frame,
            Ok(None) => return Ok(false),
            Err(sending_end_error) => return Err(sending_end_error),
        };

        match all_frames_generation(self.all_frames_generation_function, self.channel_coding, AllFramesGenerationFunctionInput::TransferFrame { transfer_frame, repetitions: None }).await {
            Ok(()) => Ok(true),
            Err(sending_end_error) => Err(sending_end_error),
        }
    }
}

/// CCSDS 732.1-B-3 - 4.2.1 Overview
struct TransferFrameGeneration<'x, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
{
    multiplexer_access_point_multiplexing_functions: &'x [MultiplexerAccessPointMultiplexingFunction<'c>],
    virtual_channel_generation_functions: &'x mut [VirtualChannelGenerationFunction<'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>],
    communications_operation_procedure_management_service_user: &'x mut CommunicationsOperationProcedureManagementServiceUser,
    transfer_frame_delivery: TransferFrameDelivery<'x, 'c, 'b, ChannelCoding>,
}

impl<Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser> TransferFrameGeneration<'_, '_, '_, '_, '_, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
{
    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    fn virtual_channel_generation_function<ChannelCodingError, UserError>(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<usize, ProviderError<Security, ChannelCodingError, UserError>> {
        match self.virtual_channel_generation_functions.iter().position(|virtual_channel_generation_function| virtual_channel_generation_function.matches(global_virtual_channel_identifier)) {
            Some(index) => Ok(index),
            None => Err(SendingEndError::UnmanagedServiceAccessPoint),
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.5 MAP Multiplexing Function
    async fn transfer_frame_data_field<ChannelCodingError, UserError>(&mut self, transfer_frame_data_field_request: TransferFrameDataFieldRequest<'_, Parameters>) -> Result<(), ProviderError<Security, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
        CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
    {
        let global_virtual_channel_identifier = transfer_frame_data_field_request.global_multiplexer_access_point_identifier.global_virtual_channel_identifier;

        let transfer_frame_data_field_request = match self.multiplexer_access_point_multiplexing_functions.iter().find(|multiplexer_access_point_multiplexing_function| multiplexer_access_point_multiplexing_function.matches(&global_virtual_channel_identifier)) {
            Some(multiplexer_access_point_multiplexing_function) => match multiplexer_access_point_multiplexing_function.multiplex(transfer_frame_data_field_request) {
                Ok(transfer_frame_data_field_request) => transfer_frame_data_field_request,
                Err(multiplexer_access_point_multiplexing_function_error) => return Err(SendingEndError::MultiplexerAccessPointMultiplexingFunctionError(multiplexer_access_point_multiplexing_function_error)),
            },
            None => transfer_frame_data_field_request,
        };

        let index = match self.virtual_channel_generation_function(&global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        self.generate(index, &VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(transfer_frame_data_field_request)).await
    }

    /// CCSDS 732.1-B-3 - 4.2.2.1.5 MAP Packet Processing for Fixed-Length TFDZ
    async fn release<ChannelCodingError, UserError>(&mut self, global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier, service_type: Option<ServiceType>, transfer_frame_data_field: Option<&[u8]>) -> Result<bool, ProviderError<Security, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
        CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
    {
        let (service_type, transfer_frame_data_field) = match (service_type, transfer_frame_data_field) {
            (Some(service_type), Some(transfer_frame_data_field)) => (service_type, transfer_frame_data_field),
            _ => return Ok(false),
        };

        let transfer_frame_data_field_request = TransferFrameDataFieldRequest { global_multiplexer_access_point_identifier, transfer_frame_data_field, service_type, service_data_unit_identifier: None };

        match self.transfer_frame_data_field(transfer_frame_data_field_request).await {
            Ok(()) => Ok(true),
            Err(sending_end_error) => Err(sending_end_error),
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.7 Virtual Channel Generation Function
    async fn generate<ChannelCodingError, UserError>(&mut self, index: usize, virtual_channel_generation_function_input: &VirtualChannelGenerationFunctionInput<'_, Parameters>) -> Result<(), ProviderError<Security, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
        CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
    {
        let virtual_channel_generation_function = match self.virtual_channel_generation_functions.get_mut(index) {
            Some(virtual_channel_generation_function) => virtual_channel_generation_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let communications_operation_procedure = virtual_channel_generation_function.frame_operation_procedure.is_some();

        let mut result = match virtual_channel_generation_function.generate(virtual_channel_generation_function_input) {
            Ok(()) => Ok(()),
            Err(virtual_channel_generation_function_error) => Err(SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
        };

        loop {
            let response_type = match virtual_channel_generation_function.output() {
                Ok(Some(VirtualChannelGenerationFunctionOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))) => {
                    if let Err(user_error) = self.communications_operation_procedure_management_service_user.send(&communications_operation_procedure_notification).await {
                        first_error(&mut result, SendingEndError::UserError(user_error));
                    }

                    continue;
                },
                Ok(Some(VirtualChannelGenerationFunctionOutput::TransferFrame { transfer_frame, service_type, repetitions })) => {
                    let delivered = self.transfer_frame_delivery.transfer(TransferFrameEntry::VirtualChannelGeneration, transfer_frame, repetitions).await;

                    let response_type = if communications_operation_procedure {
                        match response_type(transfer_frame, service_type, delivered.is_ok()) {
                            Ok(response_type) => Some(response_type),
                            Err(transfer_frame_primary_header_error) => {
                                first_error(&mut result, SendingEndError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));

                                None
                            },
                        }
                    } else {
                        None
                    };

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

            if let Some(response_type) = response_type
                && let Err(virtual_channel_generation_function_error) = virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::Response(response_type))
            {
                first_error(&mut result, SendingEndError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error));
            }
        }

        result
    }
}

#[allow(clippy::type_complexity)]
impl<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser> SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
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
        channel_coding: ChannelCoding,
        communications_operation_procedure_management_service_user: CommunicationsOperationProcedureManagementServiceUser,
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
            channel_coding,
            communications_operation_procedure_management_service_user,
            transfer_frame_data_field_buffer,
            virtual_channel_frame_services,
            master_channel_frame_services,
        })
    }

    /// CCSDS 732.1-B-3 - 4.2.1 Overview
    fn split(
        &mut self,
    ) -> (
        &mut [MultiplexerAccessPointPacketProcessingFunction<'c, 'b>],
        &mut [MultiplexerAccessPointAccessServiceDataUnitGenerationFunction<'c, 'b>],
        &mut [MultiplexerAccessPointOctetStreamProcessingFunction<'b>],
        &mut [VirtualChannelPacketProcessingFunction<'c, 'b>],
        &mut [u8],
        TransferFrameGeneration<'_, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>,
    ) {
        (
            self.multiplexer_access_point_packet_processing_functions,
            self.multiplexer_access_point_access_service_data_unit_generation_functions,
            self.multiplexer_access_point_octet_stream_processing_functions,
            self.virtual_channel_packet_processing_functions,
            self.transfer_frame_data_field_buffer,
            TransferFrameGeneration {
                multiplexer_access_point_multiplexing_functions: self.multiplexer_access_point_multiplexing_functions,
                virtual_channel_generation_functions: self.virtual_channel_generation_functions,
                communications_operation_procedure_management_service_user: &mut self.communications_operation_procedure_management_service_user,
                transfer_frame_delivery: TransferFrameDelivery {
                    virtual_channel_multiplexing_functions: self.virtual_channel_multiplexing_functions,
                    master_channel_generation_functions: self.master_channel_generation_functions,
                    master_channel_multiplexing_function: &mut self.master_channel_multiplexing_function,
                    all_frames_generation_function: &mut self.all_frames_generation_function,
                    channel_coding: &mut self.channel_coding,
                },
            },
        )
    }

    /// CCSDS 732.1-B-3 - 4.1.4.3.4 Transfer Frame Data Zone
    pub async fn release<ChannelCodingError, UserError>(&mut self) -> Result<(), ProviderError<Security, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
        CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
    {
        let (multiplexer_access_point_packet_processing_functions, _, multiplexer_access_point_octet_stream_processing_functions, virtual_channel_packet_processing_functions, _, mut transfer_frame_generation) = self.split();
        let mut released = false;

        for multiplexer_access_point_packet_processing_function in multiplexer_access_point_packet_processing_functions.iter_mut() {
            let global_multiplexer_access_point_identifier = multiplexer_access_point_packet_processing_function.global_multiplexer_access_point_identifier();
            let service_type = multiplexer_access_point_packet_processing_function.service_type();

            let transfer_frame_data_field = match multiplexer_access_point_packet_processing_function.release() {
                Ok(transfer_frame_data_field) => transfer_frame_data_field,
                Err(multiplexer_access_point_packet_processing_function_error) => return Err(SendingEndError::MultiplexerAccessPointPacketProcessingFunctionError(multiplexer_access_point_packet_processing_function_error)),
            };

            match transfer_frame_generation.release(global_multiplexer_access_point_identifier, service_type, transfer_frame_data_field).await {
                Ok(transfer_frame_data_field_released) => released |= transfer_frame_data_field_released,
                Err(sending_end_error) => return Err(sending_end_error),
            }
        }

        for multiplexer_access_point_octet_stream_processing_function in multiplexer_access_point_octet_stream_processing_functions.iter_mut() {
            let global_multiplexer_access_point_identifier = multiplexer_access_point_octet_stream_processing_function.global_multiplexer_access_point_identifier();
            let service_type = multiplexer_access_point_octet_stream_processing_function.service_type();
            let transfer_frame_data_field = multiplexer_access_point_octet_stream_processing_function.release();

            match transfer_frame_generation.release(global_multiplexer_access_point_identifier, service_type, transfer_frame_data_field).await {
                Ok(transfer_frame_data_field_released) => released |= transfer_frame_data_field_released,
                Err(sending_end_error) => return Err(sending_end_error),
            }
        }

        for virtual_channel_packet_processing_function in virtual_channel_packet_processing_functions.iter_mut() {
            let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: virtual_channel_packet_processing_function.global_virtual_channel_identifier(), multiplexer_access_point_identifier: 0 };
            let service_type = virtual_channel_packet_processing_function.service_type();

            let transfer_frame_data_field = match virtual_channel_packet_processing_function.release() {
                Ok(transfer_frame_data_field) => transfer_frame_data_field,
                Err(virtual_channel_packet_processing_function_error) => return Err(SendingEndError::VirtualChannelPacketProcessingFunctionError(virtual_channel_packet_processing_function_error)),
            };

            match transfer_frame_generation.release(global_multiplexer_access_point_identifier, service_type, transfer_frame_data_field).await {
                Ok(transfer_frame_data_field_released) => released |= transfer_frame_data_field_released,
                Err(sending_end_error) => return Err(sending_end_error),
            }
        }

        if released {
            return Ok(());
        }

        match transfer_frame_generation.transfer_frame_delivery.only_idle_data().await {
            Ok(_) => Ok(()),
            Err(sending_end_error) => Err(sending_end_error),
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.7.3 FOP Procedure
    pub async fn communications_link_control_word_report<ChannelCodingError, UserError>(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, communications_link_control_word_report: CommunicationsLinkControlWordReport) -> Result<(), ProviderError<Security, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
        CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
    {
        let (_, _, _, _, _, mut transfer_frame_generation) = self.split();

        let index = match transfer_frame_generation.virtual_channel_generation_function(global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        transfer_frame_generation.generate(index, &VirtualChannelGenerationFunctionInput::CommunicationsLinkControlWordReport(communications_link_control_word_report)).await
    }

    /// CCSDS 732.1-B-3 - 4.2.7.3 FOP Procedure
    pub async fn timer_expired<ChannelCodingError, UserError>(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<(), ProviderError<Security, ChannelCodingError, UserError>>
    where
        ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
        CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
    {
        let (_, _, _, _, _, mut transfer_frame_generation) = self.split();

        let index = match transfer_frame_generation.virtual_channel_generation_function(global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        transfer_frame_generation.generate(index, &VirtualChannelGenerationFunctionInput::TimerExpired).await
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> Sender<MultiplexerAccessPointPacketRequest<'r, Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 732.1-B-3 - 3.3.3.2.4 Effect on Receipt
    async fn send(&mut self, multiplexer_access_point_packet_request: &MultiplexerAccessPointPacketRequest<'r, Parameters>) -> Result<(), Self::Error> {
        let (multiplexer_access_point_packet_processing_functions, _, _, _, _, mut transfer_frame_generation) = self.split();
        let global_multiplexer_access_point_identifier = multiplexer_access_point_packet_request.global_multiplexer_access_point_identifier;
        let service_type = multiplexer_access_point_packet_request.quality_of_service;

        let multiplexer_access_point_packet_processing_function = match multiplexer_access_point_packet_processing_functions.iter_mut().find(|multiplexer_access_point_packet_processing_function| multiplexer_access_point_packet_processing_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_packet_processing_function) => multiplexer_access_point_packet_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        if !multiplexer_access_point_packet_processing_function.is_empty() && multiplexer_access_point_packet_processing_function.service_type() != Some(service_type) {
            let released_service_type = multiplexer_access_point_packet_processing_function.service_type();

            let transfer_frame_data_field = match multiplexer_access_point_packet_processing_function.release() {
                Ok(transfer_frame_data_field) => transfer_frame_data_field,
                Err(multiplexer_access_point_packet_processing_function_error) => return Err(SendingEndError::MultiplexerAccessPointPacketProcessingFunctionError(multiplexer_access_point_packet_processing_function_error)),
            };

            if let Err(sending_end_error) = transfer_frame_generation.release(global_multiplexer_access_point_identifier, released_service_type, transfer_frame_data_field).await {
                return Err(sending_end_error);
            }
        }

        let mut packet_construction_iterator = match multiplexer_access_point_packet_processing_function.process(multiplexer_access_point_packet_request.packet_version_number, multiplexer_access_point_packet_request.packet.buffer, service_type) {
            Ok(packet_construction_iterator) => packet_construction_iterator,
            Err(multiplexer_access_point_packet_processing_function_error) => return Err(SendingEndError::MultiplexerAccessPointPacketProcessingFunctionError(multiplexer_access_point_packet_processing_function_error)),
        };

        while let Some(transfer_frame_data_field) = packet_construction_iterator.next_transfer_frame_data_field() {
            let transfer_frame_data_field_request = TransferFrameDataFieldRequest { global_multiplexer_access_point_identifier, transfer_frame_data_field, service_type, service_data_unit_identifier: Some(multiplexer_access_point_packet_request.service_data_unit_identifier) };

            if let Err(sending_end_error) = transfer_frame_generation.transfer_frame_data_field(transfer_frame_data_field_request).await {
                return Err(sending_end_error);
            }
        }

        Ok(())
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> Sender<VirtualChannelPacketRequest<'r, Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 732.1-B-3 - 3.4.3.2.4 Effect On Receipt
    async fn send(&mut self, virtual_channel_packet_request: &VirtualChannelPacketRequest<'r, Parameters>) -> Result<(), Self::Error> {
        let (_, _, _, virtual_channel_packet_processing_functions, _, mut transfer_frame_generation) = self.split();
        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: virtual_channel_packet_request.global_virtual_channel_identifier, multiplexer_access_point_identifier: 0 };
        let service_type = virtual_channel_packet_request.service_type;

        let virtual_channel_packet_processing_function = match virtual_channel_packet_processing_functions.iter_mut().find(|virtual_channel_packet_processing_function| virtual_channel_packet_processing_function.matches(&virtual_channel_packet_request.global_virtual_channel_identifier)) {
            Some(virtual_channel_packet_processing_function) => virtual_channel_packet_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        if !virtual_channel_packet_processing_function.is_empty() && virtual_channel_packet_processing_function.service_type() != Some(service_type) {
            let released_service_type = virtual_channel_packet_processing_function.service_type();

            let transfer_frame_data_field = match virtual_channel_packet_processing_function.release() {
                Ok(transfer_frame_data_field) => transfer_frame_data_field,
                Err(virtual_channel_packet_processing_function_error) => return Err(SendingEndError::VirtualChannelPacketProcessingFunctionError(virtual_channel_packet_processing_function_error)),
            };

            if let Err(sending_end_error) = transfer_frame_generation.release(global_multiplexer_access_point_identifier, released_service_type, transfer_frame_data_field).await {
                return Err(sending_end_error);
            }
        }

        let mut packet_construction_iterator = match virtual_channel_packet_processing_function.process(virtual_channel_packet_request.packet_version_number, virtual_channel_packet_request.packet.buffer, service_type) {
            Ok(packet_construction_iterator) => packet_construction_iterator,
            Err(virtual_channel_packet_processing_function_error) => return Err(SendingEndError::VirtualChannelPacketProcessingFunctionError(virtual_channel_packet_processing_function_error)),
        };

        while let Some(transfer_frame_data_field) = packet_construction_iterator.next_transfer_frame_data_field() {
            let transfer_frame_data_field_request = TransferFrameDataFieldRequest { global_multiplexer_access_point_identifier, transfer_frame_data_field, service_type, service_data_unit_identifier: Some(virtual_channel_packet_request.service_data_unit_identifier) };

            if let Err(sending_end_error) = transfer_frame_generation.transfer_frame_data_field(transfer_frame_data_field_request).await {
                return Err(sending_end_error);
            }
        }

        Ok(())
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> Sender<MultiplexerAccessPointAccessRequest<'r, Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 732.1-B-3 - 3.5.3.2.4 Effect on Receipt
    async fn send(&mut self, multiplexer_access_point_access_request: &MultiplexerAccessPointAccessRequest<'r, Parameters>) -> Result<(), Self::Error> {
        let (_, multiplexer_access_point_access_service_data_unit_generation_functions, _, _, _, mut transfer_frame_generation) = self.split();
        let global_multiplexer_access_point_identifier = multiplexer_access_point_access_request.global_multiplexer_access_point_identifier;

        let multiplexer_access_point_access_service_data_unit_generation_function = match multiplexer_access_point_access_service_data_unit_generation_functions.iter_mut().find(|multiplexer_access_point_access_service_data_unit_generation_function| multiplexer_access_point_access_service_data_unit_generation_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_access_service_data_unit_generation_function) => multiplexer_access_point_access_service_data_unit_generation_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let mut access_service_data_unit_construction_iterator = match multiplexer_access_point_access_service_data_unit_generation_function.generate(multiplexer_access_point_access_request.multiplexer_access_point_access_service_data_unit.buffer) {
            Ok(access_service_data_unit_construction_iterator) => access_service_data_unit_construction_iterator,
            Err(multiplexer_access_point_access_service_data_unit_generation_function_error) => return Err(SendingEndError::MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError(multiplexer_access_point_access_service_data_unit_generation_function_error)),
        };

        while let Some(transfer_frame_data_field) = access_service_data_unit_construction_iterator.next_transfer_frame_data_field() {
            let transfer_frame_data_field_request = TransferFrameDataFieldRequest { global_multiplexer_access_point_identifier, transfer_frame_data_field, service_type: multiplexer_access_point_access_request.quality_of_service, service_data_unit_identifier: Some(multiplexer_access_point_access_request.service_data_unit_identifier) };

            if let Err(sending_end_error) = transfer_frame_generation.transfer_frame_data_field(transfer_frame_data_field_request).await {
                return Err(sending_end_error);
            }
        }

        Ok(())
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> Sender<VirtualChannelAccessRequest<'r, Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 732.1-B-3 - 3.6.4.2.4 Effect On Receipt
    async fn send(&mut self, virtual_channel_access_request: &VirtualChannelAccessRequest<'r, Parameters>) -> Result<(), Self::Error> {
        let (_, _, _, _, transfer_frame_data_field_buffer, mut transfer_frame_generation) = self.split();
        let global_virtual_channel_identifier = virtual_channel_access_request.global_virtual_channel_identifier;
        let virtual_channel_access_service_data_unit = virtual_channel_access_request.virtual_channel_access_service_data_unit.buffer;

        if virtual_channel_access_service_data_unit.is_empty() {
            return Err(SendingEndError::InvalidServiceDataUnitLength);
        }

        let access_service_data_unit_construction = match transfer_frame_generation.virtual_channel_generation_functions.iter().find(|virtual_channel_generation_function| virtual_channel_generation_function.matches(&global_virtual_channel_identifier)) {
            Some(virtual_channel_generation_function) => match virtual_channel_generation_function.access_service_data_unit_construction() {
                Some(Ok(access_service_data_unit_construction)) => access_service_data_unit_construction,
                Some(Err(transfer_frame_data_field_construction_error)) => return Err(SendingEndError::TransferFrameDataFieldConstructionError(transfer_frame_data_field_construction_error)),
                None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
            },
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        if transfer_frame_data_field_buffer.len() < access_service_data_unit_construction.transfer_frame_data_field_length() {
            return Err(SendingEndError::TransferFrameDataFieldConstructionError(TransferFrameDataFieldConstructionError::InvalidTransferFrameDataFieldLength));
        }

        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier, multiplexer_access_point_identifier: 0 };
        let mut access_service_data_unit_construction_iterator = AccessServiceDataUnitConstructionIterator::new(&access_service_data_unit_construction, transfer_frame_data_field_buffer, virtual_channel_access_service_data_unit);

        while let Some(transfer_frame_data_field) = access_service_data_unit_construction_iterator.next_transfer_frame_data_field() {
            let transfer_frame_data_field_request = TransferFrameDataFieldRequest { global_multiplexer_access_point_identifier, transfer_frame_data_field, service_type: virtual_channel_access_request.service_type, service_data_unit_identifier: Some(virtual_channel_access_request.service_data_unit_identifier) };

            if let Err(sending_end_error) = transfer_frame_generation.transfer_frame_data_field(transfer_frame_data_field_request).await {
                return Err(sending_end_error);
            }
        }

        Ok(())
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> Sender<OctetStreamRequest<'r, Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 732.1-B-3 - 3.7.3.2.4 Effect on Receipt
    async fn send(&mut self, octet_stream_request: &OctetStreamRequest<'r, Parameters>) -> Result<(), Self::Error> {
        let (_, _, multiplexer_access_point_octet_stream_processing_functions, _, _, mut transfer_frame_generation) = self.split();
        let global_multiplexer_access_point_identifier = octet_stream_request.global_multiplexer_access_point_identifier;
        let service_type = octet_stream_request.quality_of_service;

        let multiplexer_access_point_octet_stream_processing_function = match multiplexer_access_point_octet_stream_processing_functions.iter_mut().find(|multiplexer_access_point_octet_stream_processing_function| multiplexer_access_point_octet_stream_processing_function.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_octet_stream_processing_function) => multiplexer_access_point_octet_stream_processing_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        if !multiplexer_access_point_octet_stream_processing_function.is_empty() && multiplexer_access_point_octet_stream_processing_function.service_type() != Some(service_type) {
            let released_service_type = multiplexer_access_point_octet_stream_processing_function.service_type();
            let transfer_frame_data_field = multiplexer_access_point_octet_stream_processing_function.release();

            if let Err(sending_end_error) = transfer_frame_generation.release(global_multiplexer_access_point_identifier, released_service_type, transfer_frame_data_field).await {
                return Err(sending_end_error);
            }
        }

        let mut octet_stream_processing = match multiplexer_access_point_octet_stream_processing_function.process(octet_stream_request.octet_stream_data.buffer, service_type) {
            Ok(octet_stream_processing) => octet_stream_processing,
            Err(multiplexer_access_point_octet_stream_processing_function_error) => return Err(SendingEndError::MultiplexerAccessPointOctetStreamProcessingFunctionError(multiplexer_access_point_octet_stream_processing_function_error)),
        };

        while let Some(transfer_frame_data_field) = octet_stream_processing.next_transfer_frame_data_field() {
            let transfer_frame_data_field_request = TransferFrameDataFieldRequest { global_multiplexer_access_point_identifier, transfer_frame_data_field, service_type, service_data_unit_identifier: Some(octet_stream_request.service_data_unit_identifier) };

            if let Err(sending_end_error) = transfer_frame_generation.transfer_frame_data_field(transfer_frame_data_field_request).await {
                return Err(sending_end_error);
            }
        }

        Ok(())
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> Sender<MasterChannelOperationalControlFieldRequest<'r>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 732.1-B-3 - 3.8.3.2.4 Effect on Receipt
    async fn send(&mut self, master_channel_operational_control_field_request: &MasterChannelOperationalControlFieldRequest<'r>) -> Result<(), Self::Error> {
        let global_virtual_channel_identifier = master_channel_operational_control_field_request.global_virtual_channel_identifier;

        let master_channel_generation_function = match self.master_channel_generation_functions.iter_mut().find(|master_channel_generation_function| master_channel_generation_function.matches(&global_virtual_channel_identifier.master_channel_identifier)) {
            Some(master_channel_generation_function) => master_channel_generation_function,
            None => return Err(SendingEndError::UnmanagedServiceAccessPoint),
        };

        let master_channel_generation_function_input = MasterChannelGenerationFunctionInput::OperationalControlFieldServiceDataUnit { operational_control_field_service_data_unit: OperationalControlFieldServiceDataUnit { buffer: master_channel_operational_control_field_request.operational_control_field_service_data_unit.buffer }, global_virtual_channel_identifier };

        match master_channel_generation_function.generate(master_channel_generation_function_input) {
            Ok(_) => Ok(()),
            Err(master_channel_generation_function_error) => Err(SendingEndError::MasterChannelGenerationFunctionError(master_channel_generation_function_error)),
        }
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> Sender<VirtualChannelFrameRequest<'r>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 732.1-B-3 - 3.9.3.2.4 Effect on Receipt
    async fn send(&mut self, virtual_channel_frame_request: &VirtualChannelFrameRequest<'r>) -> Result<(), Self::Error> {
        if !self.virtual_channel_frame_services.contains(&virtual_channel_frame_request.global_virtual_channel_identifier) {
            return Err(SendingEndError::UnmanagedServiceAccessPoint);
        }

        let (_, _, _, _, _, mut transfer_frame_generation) = self.split();

        transfer_frame_generation.transfer_frame_delivery.transfer(TransferFrameEntry::VirtualChannelFrameService, virtual_channel_frame_request.frame.buffer, None).await
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> Sender<MasterChannelFrameRequest<'r>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 732.1-B-3 - 3.10.3.2.4 Effect on Receipt
    async fn send(&mut self, master_channel_frame_request: &MasterChannelFrameRequest<'r>) -> Result<(), Self::Error> {
        if !self.master_channel_frame_services.contains(&master_channel_frame_request.master_channel_identifier) {
            return Err(SendingEndError::UnmanagedServiceAccessPoint);
        }

        let (_, _, _, _, _, mut transfer_frame_generation) = self.split();

        transfer_frame_generation.transfer_frame_delivery.transfer(TransferFrameEntry::MasterChannelFrameService, master_channel_frame_request.frame.buffer, None).await
    }
}

impl<'p, 'c, 'b, 'q, 's, 'r, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> Sender<InsertRequest<'r>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 732.1-B-3 - 3.11.3.2.4 Effect on Receipt
    async fn send(&mut self, insert_request: &InsertRequest<'r>) -> Result<(), Self::Error> {
        if self.all_frames_generation_function.physical_channel().physical_channel_name != insert_request.physical_channel_name {
            return Err(SendingEndError::UnmanagedServiceAccessPoint);
        }

        match self.all_frames_generation_function.generate(AllFramesGenerationFunctionInput::InsertServiceDataUnit(insert_request.insert_service_data_unit.buffer)) {
            Ok(_) => Ok(()),
            Err(all_frames_generation_function_error) => Err(SendingEndError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
        }
    }
}

impl<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser, ChannelCodingError, UserError> Sender<DirectiveRequest<Parameters>> for SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, ChannelCoding, CommunicationsOperationProcedureManagementServiceUser>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
    CommunicationsOperationProcedureManagementServiceUser: Sender<CommunicationsOperationProcedureNotification<Parameters>, Error = UserError>,
{
    type Error = ProviderError<Security, ChannelCodingError, UserError>;

    /// CCSDS 732.1-B-3 - 3.12.3.2.4 Effect on Receipt
    async fn send(&mut self, directive_request: &DirectiveRequest<Parameters>) -> Result<(), Self::Error> {
        let (_, _, _, _, _, mut transfer_frame_generation) = self.split();

        let index = match transfer_frame_generation.virtual_channel_generation_function(&directive_request.global_virtual_channel_identifier) {
            Ok(index) => index,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let directive_request = DirectiveRequest { global_virtual_channel_identifier: directive_request.global_virtual_channel_identifier, directive_identifier: directive_request.directive_identifier, directive_type: directive_request.directive_type };

        transfer_frame_generation.generate(index, &VirtualChannelGenerationFunctionInput::DirectiveRequest(directive_request)).await
    }
}

/// CCSDS 732.1-B-3 - 4.2.8 Virtual Channel Multiplexing Function
fn virtual_channel_multiplexing<'a, ApplySecurityError, ChannelCodingError, UserError>(virtual_channel_multiplexing_functions: &[VirtualChannelMultiplexingFunction<'_>], transfer_frame: &'a [u8]) -> Result<&'a [u8], SendingEndError<ApplySecurityError, ChannelCodingError, UserError>> {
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
fn master_channel_generation<'a, ApplySecurityError, ChannelCodingError, UserError>(master_channel_generation_functions: &'a mut [MasterChannelGenerationFunction<'_, '_>], transfer_frame: &'a [u8]) -> Result<Option<&'a [u8]>, SendingEndError<ApplySecurityError, ChannelCodingError, UserError>> {
    let master_channel_identifier = match transfer_frame_address(transfer_frame) {
        Some(transfer_frame_address) => transfer_frame_address.global_multiplexer_access_point_identifier.global_virtual_channel_identifier.master_channel_identifier,
        None => return Ok(Some(transfer_frame)),
    };

    match master_channel_generation_functions.iter_mut().find(|master_channel_generation_function| master_channel_generation_function.matches(&master_channel_identifier)) {
        Some(master_channel_generation_function) => match master_channel_generation_function.generate(MasterChannelGenerationFunctionInput::TransferFrame(transfer_frame)) {
            Ok(transfer_frame) => Ok(transfer_frame),
            Err(master_channel_generation_function_error) => Err(SendingEndError::MasterChannelGenerationFunctionError(master_channel_generation_function_error)),
        },
        None => Ok(Some(transfer_frame)),
    }
}

/// CCSDS 732.1-B-3 - 4.2.10 Master Channel Multiplexing Function
fn master_channel_multiplexing<'a, ApplySecurityError, ChannelCodingError, UserError>(master_channel_multiplexing_function: &'a mut Option<MasterChannelMultiplexingFunction<'_, '_>>, transfer_frame: &'a [u8]) -> Result<&'a [u8], SendingEndError<ApplySecurityError, ChannelCodingError, UserError>> {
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
async fn all_frames_generation<ChannelCoding, ApplySecurityError, ChannelCodingError, UserError>(all_frames_generation_function: &mut AllFramesGenerationFunction<'_, '_>, channel_coding: &mut ChannelCoding, all_frames_generation_function_input: AllFramesGenerationFunctionInput<'_>) -> Result<(), SendingEndError<ApplySecurityError, ChannelCodingError, UserError>>
where
    ChannelCoding: for<'y> Sender<ChannelCodingRequest<'y>, Error = ChannelCodingError>,
{
    let channel_coding_request = match all_frames_generation_function.generate(all_frames_generation_function_input) {
        Ok(Some(channel_coding_request)) => channel_coding_request,
        Ok(None) => return Ok(()),
        Err(all_frames_generation_function_error) => return Err(SendingEndError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
    };

    match channel_coding.send(&channel_coding_request).await {
        Ok(()) => Ok(()),
        Err(channel_coding_error) => Err(SendingEndError::ChannelCodingError(channel_coding_error)),
    }
}

/// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
fn response_type(transfer_frame: &[u8], service_type: ServiceType, accepted: bool) -> Result<ResponseType, TransferFramePrimaryHeaderError> {
    let protocol_control_command_flag = match transfer_frame_primary_header(transfer_frame) {
        Ok(transfer_frame_primary_header) => transfer_frame_primary_header.protocol_control_command_flag(),
        Err(transfer_frame_primary_header_error) => return Err(transfer_frame_primary_header_error),
    };

    let response_type = match (service_type, protocol_control_command_flag, accepted) {
        (ServiceType::SequenceControlled, _, true) => ResponseType::AdAccept,
        (ServiceType::SequenceControlled, _, false) => ResponseType::AdReject,
        (ServiceType::Expedited, ProtocolControlCommandFlag::ProtocolControlInformation, true) => ResponseType::BcAccept,
        (ServiceType::Expedited, ProtocolControlCommandFlag::ProtocolControlInformation, false) => ResponseType::BcReject,
        (ServiceType::Expedited, ProtocolControlCommandFlag::UserData, true) => ResponseType::BdAccept,
        (ServiceType::Expedited, ProtocolControlCommandFlag::UserData, false) => ResponseType::BdReject,
    };

    Ok(response_type)
}

/// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
fn first_error<Error>(result: &mut Result<(), Error>, error: Error) {
    if result.is_ok() {
        *result = Err(error);
    }
}

#[cfg(test)]
mod test {
    use ccsds_cop1_rs::function::frame_operation_procedure::State;
    use ccsds_cop1_rs::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
    use ccsds_cop1_rs::service::directive_notification::NotificationType;
    use ccsds_cop1_rs::service::directive_request::DirectiveType;
    use ccsds_io_rs::sender::Sender;

    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_generation_function::master_channel_generation_function::MasterChannelGenerationFunction;
    use crate::function::multiplexer_access_point_access_service_data_unit_generation_function::multiplexer_access_point_access_service_data_unit_generation_function::MultiplexerAccessPointAccessServiceDataUnitGenerationFunction;
    use crate::function::multiplexer_access_point_octet_stream_processing_function::multiplexer_access_point_octet_stream_processing_function::MultiplexerAccessPointOctetStreamProcessingFunction;
    use crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunction;
    use crate::function::test::frame_operation_procedure_fixture;
    use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
    use crate::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunction;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::MasterChannelIdentifier;
    use crate::service::sending_end::sending_end::SendingEnd;
    use crate::service::test::Loopback;
    use crate::service::test::NotificationRecorder;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::master_channel_identifier;
    use crate::service::test::master_channels;
    use crate::service::test::virtual_channels;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::test::block_on;
    use crate::function::test::space_packet;
    use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
    use crate::service::ServiceType;
    use crate::service::communications_operation_procedures_management_service::directive_notify_indication::DirectiveNotifyIndication;
    use crate::service::communications_operation_procedures_management_service::directive_request::DirectiveRequest;
    use crate::service::insert_service::insert_request::InsertRequest;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
    use crate::service::multiplexer_access_point_octet_stream_service::octet_stream_request::OctetStreamRequest;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
    use crate::service::sending_end::SendingEndError;
    use crate::service::test::DIRECTIVE_IDENTIFIER;
    use crate::service::test::OTHER_SPACECRAFT_IDENTIFIER;
    use crate::service::test::SERVICE_DATA_UNIT_IDENTIFIER;
    use crate::service::test::TestParameters;
    use crate::service::test::expect;
    use crate::service::test::global_multiplexer_access_point_identifier;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::loopback_fixture;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
    use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;
    use crate::service_data_unit::multiplexer_access_point_access_service_data_unit::multiplexer_access_point_access_service_data_unit::MultiplexerAccessPointAccessServiceDataUnit;
    use crate::service_data_unit::octet_stream_data::octet_stream_data::OctetStreamData;
    use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;
    use crate::service_data_unit::packet::packet::Packet;
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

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
            Loopback::new(),
            NotificationRecorder::new(),
            &mut transfer_frame_data_field_buffer,
            virtual_channel_frame_services,
            master_channel_frame_services,
        );

        matches!(sending_end, Err(SendingEndError::ViolatedServiceRestriction))
    }

    fn virtual_channel_access_request(virtual_channel_identifier: u8, data: &[u8], service_type: ServiceType) -> VirtualChannelAccessRequest<'_, TestParameters> {
        VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(data), global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier), service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type }
    }

    fn octet_stream_request(data: &[u8], quality_of_service: ServiceType) -> OctetStreamRequest<'_, TestParameters> {
        OctetStreamRequest { octet_stream_data: OctetStreamData::new(data), global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 3), service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, quality_of_service }
    }

    #[test]
    fn rejects_unmanaged_service_access_points() {
        loopback_fixture!(sending_end, receiving_end);

        let data = [1u8, 2];
        let packet = space_packet::<8>(0x11);
        let operational_control_field_service_data_unit = [1u8, 2, 3, 4];
        let multiplexer_access_point_packet_request = MultiplexerAccessPointPacketRequest { packet: Packet::new(&packet), global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 5), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, quality_of_service: ServiceType::Expedited };
        let multiplexer_access_point_access_request = MultiplexerAccessPointAccessRequest { multiplexer_access_point_access_service_data_unit: MultiplexerAccessPointAccessServiceDataUnit::new(&data), global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 1), service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, quality_of_service: ServiceType::Expedited };
        let virtual_channel_packet_request = VirtualChannelPacketRequest { packet: Packet::new(&packet), global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };
        let master_channel_operational_control_field_request = MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: expect(OperationalControlFieldServiceDataUnit::new(&operational_control_field_service_data_unit)), global_virtual_channel_identifier: global_virtual_channel_identifier(OTHER_SPACECRAFT_IDENTIFIER, 1) };
        let insert_request = InsertRequest { insert_service_data_unit: expect(InsertServiceDataUnit::new(&data)), physical_channel_name: "other" };
        let directive_request: DirectiveRequest<TestParameters> = DirectiveRequest { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0), directive_identifier: DIRECTIVE_IDENTIFIER, directive_type: DirectiveType::SetFopSlidingWindowWidth(4) };

        assert_eq!(block_on(sending_end.send(&virtual_channel_access_request(2, &data, ServiceType::Expedited))), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(sending_end.send(&virtual_channel_access_request(3, &[], ServiceType::Expedited))), Err(SendingEndError::InvalidServiceDataUnitLength));
        assert_eq!(block_on(sending_end.send(&multiplexer_access_point_packet_request)), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(sending_end.send(&multiplexer_access_point_access_request)), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(sending_end.send(&virtual_channel_packet_request)), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(sending_end.send(&master_channel_operational_control_field_request)), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(sending_end.send(&insert_request)), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(sending_end.send(&directive_request)), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(block_on(sending_end.timer_expired(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0))), Err(SendingEndError::UnmanagedServiceAccessPoint));
        assert_eq!(sending_end.channel_coding.count, 0);
        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    #[test]
    fn releases_transfer_frame_data_fields_on_quality_of_service_change() {
        loopback_fixture!(sending_end, receiving_end);

        assert_eq!(block_on(sending_end.send(&octet_stream_request(&[1, 2, 3], ServiceType::Expedited))), Ok(()));
        assert_eq!(sending_end.channel_coding.count, 0);
        assert_eq!(block_on(sending_end.send(&octet_stream_request(&[4, 5], ServiceType::SequenceControlled))), Ok(()));
        assert_eq!(sending_end.channel_coding.count, 1);
        assert_eq!(block_on(sending_end.release()), Ok(()));
        assert_eq!(sending_end.channel_coding.count, 2);
        assert_eq!(block_on(sending_end.release()), Ok(()));
        assert_eq!(sending_end.channel_coding.count, 2);
        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    #[test]
    fn handles_frame_operation_procedure_events() {
        loopback_fixture!(sending_end, receiving_end);

        let global_virtual_channel_identifier = global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3);
        let directive_request: DirectiveRequest<TestParameters> = DirectiveRequest { global_virtual_channel_identifier, directive_identifier: DIRECTIVE_IDENTIFIER, directive_type: DirectiveType::SetFopSlidingWindowWidth(4) };
        let communications_link_control_word_report = CommunicationsLinkControlWordReport { lockout_flag: false, wait_flag: false, retransmit_flag: false, farm_b_counter: 0, report_value: 1 };

        let results = [
            block_on(sending_end.send(&virtual_channel_access_request(3, &[1, 2], ServiceType::SequenceControlled))),
            block_on(sending_end.timer_expired(&global_virtual_channel_identifier)),
            block_on(sending_end.communications_link_control_word_report(&global_virtual_channel_identifier, communications_link_control_word_report)),
            block_on(sending_end.send(&directive_request)),
        ];

        assert_eq!(results, [Ok(()), Ok(()), Ok(()), Ok(())]);
        assert_eq!(sending_end.channel_coding.count, 2);
        assert_eq!(sending_end.channel_coding.repetitions[0], Some(2));
        assert!(sending_end.communications_operation_procedure_management_service_user.contains(&CommunicationsOperationProcedureNotification::DirectiveNotifyIndication(DirectiveNotifyIndication { global_virtual_channel_identifier, directive_identifier: DIRECTIVE_IDENTIFIER, notification_type: NotificationType::PositiveConfirmResponseToDirective })));
        assert_eq!(block_on(sending_end.timer_expired(&crate::service::test::global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1))), Err(SendingEndError::VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError::CommunicationsOperationProcedureNotInEffect)));
        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    #[test]
    fn rejects_transfer_frames_on_channel_coding_failure() {
        loopback_fixture!(sending_end, receiving_end);

        sending_end.channel_coding.failing = true;

        assert_eq!(block_on(sending_end.send(&virtual_channel_access_request(3, &[1, 2], ServiceType::Expedited))), Err(SendingEndError::ChannelCodingError(())));
        assert_eq!(sending_end.channel_coding.count, 0);
        assert_eq!(receiving_end.virtual_channel_reception_functions.len(), 3);
    }

    #[test]
    fn rejects_violated_service_restrictions() {
        assert!(!violates_service_restriction(&[global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0)], &[]));
        assert!(violates_service_restriction(&[global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3)], &[]));
        assert!(violates_service_restriction(&[global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0)], &[master_channel_identifier(OTHER_SPACECRAFT_IDENTIFIER)]));
    }
}
