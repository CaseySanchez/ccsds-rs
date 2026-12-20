use ccsds_cop1_rs::function::Timer;
use ccsds_cop1_rs::function::frame_operation_procedure::Event;
use ccsds_cop1_rs::function::frame_operation_procedure::HigherProceduresNotification;
use ccsds_cop1_rs::function::frame_operation_procedure::LowerProceduresRequest;
use ccsds_cop1_rs::function::frame_operation_procedure::Output;
use ccsds_cop1_rs::function::frame_operation_procedure::frame_operation_procedure::FrameOperationProcedure;
use ccsds_cop1_rs::service::BypassFlag;
use ccsds_cop1_rs::service::ControlCommandFlag;
use ccsds_cop1_rs::service::request_to_transfer_frame_data_unit::RequestToTransferFrameDataUnit;
use ccsds_cop1_rs::service::response::Response;
use ccsds_cop1_rs::service::response::ResponseType;
use ccsds_cop1_rs::service::transmit_request_for_frame::TransmitRequestForFrame;

use crate::function::AccessServiceDataUnitConstruction;
use crate::function::ApplySecurity;
use crate::function::TransferFrameDataFieldConstructionError;
use crate::function::TransferFrameDataFieldRequest;
use crate::function::TransferFramePrimaryHeaderParameters;
use crate::function::managed_parameters::CommunicationsOperationProcedureInEffect;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::function::managed_parameters::TransferFrameType;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::function::next_virtual_channel_frame_count;
use crate::function::write_transfer_frame_primary_header;
use crate::function::write_truncated_transfer_frame_primary_header;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::TRANSFER_FRAME_DATA_FIELD_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::transfer_frame_data_field_header_mut::TransferFrameDataFieldHeaderMut;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::BypassSequenceControlFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::ProtocolControlCommandFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::UslpSpaceDataLinkProtocolParameters;
use crate::service::communications_operation_procedures_management_service::RequestIdentifier;
use crate::service::communications_operation_procedures_management_service::UslpCommunicationsOperationProcedureParameters;
use crate::service::communications_operation_procedures_management_service::async_notify_indication::AsyncNotifyIndication;
use crate::service::communications_operation_procedures_management_service::directive_notify_indication::DirectiveNotifyIndication;
use crate::service::communications_operation_procedures_management_service::directive_request::DirectiveRequest;

pub use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
pub use crate::function::virtual_channel_generation_function::TransferFrameDataFieldNotifyIndication;
pub use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
pub use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionInput;
pub use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionOutput;

type GenerationError<Security> = VirtualChannelGenerationFunctionError<<Security as ApplySecurity>::Error>;

/// CCSDS 732.1-B-3 - 4.2.7.3 FOP Procedure
pub type UslpFrameOperationProcedure<'q, 's, Parameters, TimerImplementation> = FrameOperationProcedure<'q, 's, UslpCommunicationsOperationProcedureParameters<Parameters>, TimerImplementation>;

/// CCSDS 732.1-B-3 - 4.2.7.4 The Frame Finalization Procedure
struct FrameFinalization<'v, 'c> {
    master_channel: &'v MasterChannelManagedParameters<'c>,
    virtual_channel: &'v VirtualChannelManagedParameters<'c>,
    control_commands_unified_space_data_link_protocol_identifier: u8,
    sequence_controlled_transfer_frame_layout: &'v TransferFrameLayout,
    expedited_transfer_frame_layout: &'v TransferFrameLayout,
}

/// CCSDS 732.1-B-3 - 4.2.7 Virtual Channel Generation Function
pub struct VirtualChannelGenerationFunction<'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
{
    master_channel: MasterChannelManagedParameters<'c>,
    virtual_channel: VirtualChannelManagedParameters<'c>,
    control_commands_unified_space_data_link_protocol_identifier: u8,
    sequence_controlled_transfer_frame_layout: TransferFrameLayout,
    expedited_transfer_frame_layout: TransferFrameLayout,
    pub frame_operation_procedure: Option<UslpFrameOperationProcedure<'q, 's, Parameters, TimerImplementation>>,
    space_data_link_security: Security,
    frame_initialization_buffer: &'b mut [u8],
    transfer_frame_buffer: &'b mut [u8],
    expedited_transfer_frame_end: Option<usize>,
    expedited_virtual_channel_frame_count: u64,
}

impl<'c, 'b, 'q, 's, Parameters, TimerImplementation, Security> VirtualChannelGenerationFunction<'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
{
    /// CCSDS 732.1-B-3 - 4.2.7 Virtual Channel Generation Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>, virtual_channel: VirtualChannelManagedParameters<'c>, frame_operation_procedure: Option<UslpFrameOperationProcedure<'q, 's, Parameters, TimerImplementation>>, space_data_link_security: Security, buffer: &'b mut [u8]) -> Result<Self, GenerationError<Security>> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if let Err(managed_parameters_error) = master_channel.validate(&physical_channel) {
            return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if let Err(managed_parameters_error) = virtual_channel.validate(&physical_channel, &master_channel) {
            return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let valid_frame_operation_procedure = match (virtual_channel.communications_operation_procedure_in_effect, &frame_operation_procedure) {
            (CommunicationsOperationProcedureInEffect::CommunicationsOperationProcedure1, Some(frame_operation_procedure)) => virtual_channel.matches(&frame_operation_procedure.global_virtual_channel_identifier),
            (CommunicationsOperationProcedureInEffect::None, None) => true,
            _ => false,
        };

        if !valid_frame_operation_procedure {
            return Err(VirtualChannelGenerationFunctionError::InvalidFrameOperationProcedure);
        }

        let sequence_controlled_transfer_frame_layout = match TransferFrameLayout::new(&physical_channel, &master_channel, &virtual_channel, ServiceType::SequenceControlled) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error)),
        };

        let expedited_transfer_frame_layout = match TransferFrameLayout::new(&physical_channel, &master_channel, &virtual_channel, ServiceType::Expedited) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error)),
        };

        let transfer_frame_length = physical_channel.transfer_frame_length;

        let (frame_initialization_buffer, transfer_frame_buffer) = match buffer.split_at_mut_checked(transfer_frame_length) {
            Some(buffers) => buffers,
            None => return Err(VirtualChannelGenerationFunctionError::TransferFrameBufferTooSmall),
        };

        if transfer_frame_buffer.len() < transfer_frame_length {
            return Err(VirtualChannelGenerationFunctionError::TransferFrameBufferTooSmall);
        }

        Ok(Self {
            master_channel,
            virtual_channel,
            control_commands_unified_space_data_link_protocol_identifier: physical_channel.control_commands_unified_space_data_link_protocol_identifier,
            sequence_controlled_transfer_frame_layout,
            expedited_transfer_frame_layout,
            frame_operation_procedure,
            space_data_link_security,
            frame_initialization_buffer,
            transfer_frame_buffer,
            expedited_transfer_frame_end: None,
            expedited_virtual_channel_frame_count: 0,
        })
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.virtual_channel.matches(global_virtual_channel_identifier)
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn global_virtual_channel_identifier(&self) -> GlobalVirtualChannelIdentifier {
        self.virtual_channel.global_virtual_channel_identifier()
    }

    /// CCSDS 732.1-B-3 - 4.2.7.2 Frame Initialization Procedure
    pub(crate) fn access_service_data_unit_construction(&self) -> Option<Result<AccessServiceDataUnitConstruction<'c>, TransferFrameDataFieldConstructionError>> {
        match self.virtual_channel.data_field_content {
            VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit { idle_pattern, unified_space_data_link_protocol_identifier } => Some(AccessServiceDataUnitConstruction::new(self.expedited_transfer_frame_layout.transfer_frame_type, self.expedited_transfer_frame_layout.transfer_frame_data_field_length, unified_space_data_link_protocol_identifier, idle_pattern)),
            _ => None,
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.7 Virtual Channel Generation Function
    pub fn generate(&mut self, virtual_channel_generation_function_input: &VirtualChannelGenerationFunctionInput<'_, Parameters>) -> Result<(), GenerationError<Security>> {
        match virtual_channel_generation_function_input {
            VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(transfer_frame_data_field_request) => self.transfer_frame_data_field(transfer_frame_data_field_request),
            VirtualChannelGenerationFunctionInput::DirectiveRequest(directive_request) => {
                if !self.matches(&directive_request.global_virtual_channel_identifier) {
                    return Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint);
                }

                self.operate(&Event::DirectiveRequest(frame_operation_procedure_directive_request(directive_request)))
            },
            VirtualChannelGenerationFunctionInput::CommunicationsLinkControlWordReport(communications_link_control_word_report) => self.operate(&Event::CommunicationsLinkControlWordArrived(*communications_link_control_word_report)),
            VirtualChannelGenerationFunctionInput::TimerExpired => self.operate(&Event::TimerExpired),
            VirtualChannelGenerationFunctionInput::Response(response_type) => self.operate(&Event::Response(Response::new(self.global_virtual_channel_identifier(), *response_type))),
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.7 Virtual Channel Generation Function
    pub fn output(&mut self) -> Result<Option<VirtualChannelGenerationFunctionOutput<'_, Parameters>>, GenerationError<Security>> {
        match self.next_output() {
            Ok(Some(GeneratedOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))) => Ok(Some(VirtualChannelGenerationFunctionOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))),
            Ok(Some(GeneratedOutput::TransferFrame(generated_transfer_frame))) => Ok(Some(VirtualChannelGenerationFunctionOutput::TransferFrame { transfer_frame: self.transfer_frame(&generated_transfer_frame), service_type: generated_transfer_frame.service_type, repetitions: generated_transfer_frame.repetitions })),
            Ok(None) => Ok(None),
            Err(virtual_channel_generation_function_error) => Err(virtual_channel_generation_function_error),
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.7 Virtual Channel Generation Function
    pub(crate) fn transfer_frame(&mut self, generated_transfer_frame: &GeneratedTransferFrame) -> &mut [u8] {
        let transfer_frame_start = 0usize;
        let transfer_frame_end = generated_transfer_frame.transfer_frame_end;

        match generated_transfer_frame.transfer_frame_location {
            TransferFrameLocation::FrameInitializationBuffer => &mut self.frame_initialization_buffer[transfer_frame_start..transfer_frame_end],
            TransferFrameLocation::TransferFrameBuffer => &mut self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end],
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.7 Virtual Channel Generation Function
    pub(crate) fn next_output(&mut self) -> Result<Option<GeneratedOutput<Parameters>>, GenerationError<Security>> {
        let global_virtual_channel_identifier = self.global_virtual_channel_identifier();

        let frame_finalization = FrameFinalization {
            master_channel: &self.master_channel,
            virtual_channel: &self.virtual_channel,
            control_commands_unified_space_data_link_protocol_identifier: self.control_commands_unified_space_data_link_protocol_identifier,
            sequence_controlled_transfer_frame_layout: &self.sequence_controlled_transfer_frame_layout,
            expedited_transfer_frame_layout: &self.expedited_transfer_frame_layout,
        };

        if let Some(frame_operation_procedure) = self.frame_operation_procedure.as_mut() {
            loop {
                let protocol_control_command_flag;

                let finalized = match frame_operation_procedure.output() {
                    Ok(Some(Output::HigherProceduresNotification(higher_procedures_notification))) => {
                        if let Some(communications_operation_procedure_notification) = communications_operation_procedure_notification(&higher_procedures_notification) {
                            return Ok(Some(GeneratedOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification)));
                        }

                        continue;
                    },
                    Ok(Some(Output::LowerProceduresRequest(LowerProceduresRequest::AbortRequest(_)))) => continue,
                    Ok(Some(Output::LowerProceduresRequest(LowerProceduresRequest::TransmitRequestForFrame(transmit_request_for_frame)))) => {
                        let response_type = match (transmit_request_for_frame.bypass_flag, transmit_request_for_frame.control_command_flag) {
                            (BypassFlag::TypeA, _) => ResponseType::AdReject,
                            (BypassFlag::TypeB, ControlCommandFlag::TypeC) => ResponseType::BcReject,
                            (BypassFlag::TypeB, ControlCommandFlag::TypeD) => ResponseType::BdReject,
                        };

                        protocol_control_command_flag = match transmit_request_for_frame.control_command_flag {
                            ControlCommandFlag::TypeC => ProtocolControlCommandFlag::ProtocolControlInformation,
                            ControlCommandFlag::TypeD => ProtocolControlCommandFlag::UserData,
                        };

                        match frame_finalization_procedure::<Parameters, Security::Error>(&mut *self.transfer_frame_buffer, &transmit_request_for_frame, &frame_finalization, &mut self.expedited_virtual_channel_frame_count) {
                            Ok(finalized) => Ok(finalized),
                            Err(virtual_channel_generation_function_error) => Err((virtual_channel_generation_function_error, response_type)),
                        }
                    },
                    Ok(None) => break,
                    Err(frame_operation_procedure_error) => return Err(VirtualChannelGenerationFunctionError::FrameOperationProcedureError(frame_operation_procedure_error)),
                };

                match finalized {
                    Ok((transfer_frame_end, service_type, repetitions)) => return Ok(Some(GeneratedOutput::TransferFrame(GeneratedTransferFrame { transfer_frame_location: TransferFrameLocation::TransferFrameBuffer, transfer_frame_end, service_type, protocol_control_command_flag, repetitions }))),
                    Err((virtual_channel_generation_function_error, response_type)) => {
                        if let Err(frame_operation_procedure_error) = frame_operation_procedure.operate(&Event::Response(Response::new(global_virtual_channel_identifier, response_type))) {
                            return Err(VirtualChannelGenerationFunctionError::FrameOperationProcedureError(frame_operation_procedure_error));
                        }

                        return Err(virtual_channel_generation_function_error);
                    },
                }
            }
        }

        let transfer_frame_end = match self.expedited_transfer_frame_end.take() {
            Some(transfer_frame_end) => transfer_frame_end,
            None => return Ok(None),
        };

        if self.virtual_channel.truncated_transfer_frame_length.is_none() {
            let transfer_frame_primary_header_start = 0usize;
            let transfer_frame_primary_header_end = self.expedited_transfer_frame_layout.transfer_frame_primary_header_length;

            if let Err(transfer_frame_primary_header_error) = set_virtual_channel_frame_count(&mut self.frame_initialization_buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end], self.expedited_virtual_channel_frame_count) {
                return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
            }

            self.expedited_virtual_channel_frame_count = next_virtual_channel_frame_count(self.expedited_virtual_channel_frame_count, self.virtual_channel.virtual_channel_count_length_for_expedited_quality_of_service);
        }

        Ok(Some(GeneratedOutput::TransferFrame(GeneratedTransferFrame { transfer_frame_location: TransferFrameLocation::FrameInitializationBuffer, transfer_frame_end, service_type: ServiceType::Expedited, protocol_control_command_flag: ProtocolControlCommandFlag::UserData, repetitions: None })))
    }

    /// CCSDS 732.1-B-3 - 4.2.7.3 FOP Procedure
    fn operate(&mut self, event: &Event<'_, UslpCommunicationsOperationProcedureParameters<Parameters>>) -> Result<(), GenerationError<Security>> {
        let frame_operation_procedure = match self.frame_operation_procedure.as_mut() {
            Some(frame_operation_procedure) => frame_operation_procedure,
            None => return Err(VirtualChannelGenerationFunctionError::CommunicationsOperationProcedureNotInEffect),
        };

        if let Err(frame_operation_procedure_error) = frame_operation_procedure.operate(event) {
            return Err(VirtualChannelGenerationFunctionError::FrameOperationProcedureError(frame_operation_procedure_error));
        }

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.2.7.1 General
    fn transfer_frame_data_field(&mut self, transfer_frame_data_field_request: &TransferFrameDataFieldRequest<'_, Parameters>) -> Result<(), GenerationError<Security>> {
        if !self.matches(&transfer_frame_data_field_request.global_multiplexer_access_point_identifier.global_virtual_channel_identifier) {
            return Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint);
        }

        self.expedited_transfer_frame_end = None;

        let service_type = if self.frame_operation_procedure.is_some() { transfer_frame_data_field_request.service_type } else { ServiceType::Expedited };

        let transfer_frame_end = match self.frame_initialization_procedure(transfer_frame_data_field_request, service_type) {
            Ok(transfer_frame_end) => transfer_frame_end,
            Err(virtual_channel_generation_function_error) => return Err(virtual_channel_generation_function_error),
        };

        let frame_operation_procedure = match self.frame_operation_procedure.as_mut() {
            Some(frame_operation_procedure) => frame_operation_procedure,
            None => {
                self.expedited_transfer_frame_end = Some(transfer_frame_end);

                return Ok(());
            },
        };

        let request_identifier = RequestIdentifier::TransferFrameDataField {
            multiplexer_access_point_identifier: transfer_frame_data_field_request.global_multiplexer_access_point_identifier.multiplexer_access_point_identifier,
            service_data_unit_identifier: transfer_frame_data_field_request.service_data_unit_identifier,
            service_type,
        };

        let frame_operation_procedure_service_type = match service_type {
            ServiceType::SequenceControlled => ccsds_cop1_rs::service::ServiceType::SequenceControlledService,
            ServiceType::Expedited => ccsds_cop1_rs::service::ServiceType::ExpeditedService,
        };

        let transfer_frame_start = 0usize;
        let request_to_transfer_frame_data_unit = RequestToTransferFrameDataUnit::new(request_identifier, self.virtual_channel.global_virtual_channel_identifier(), &self.frame_initialization_buffer[transfer_frame_start..transfer_frame_end], frame_operation_procedure_service_type);

        match frame_operation_procedure.operate(&Event::RequestToTransferFrameDataUnit(request_to_transfer_frame_data_unit)) {
            Ok(Some(_)) => {
                self.expedited_transfer_frame_end = Some(transfer_frame_end);

                Ok(())
            },
            Ok(None) => Ok(()),
            Err(frame_operation_procedure_error) => Err(VirtualChannelGenerationFunctionError::FrameOperationProcedureError(frame_operation_procedure_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.7.2 Frame Initialization Procedure
    fn frame_initialization_procedure(&mut self, transfer_frame_data_field_request: &TransferFrameDataFieldRequest<'_, Parameters>, service_type: ServiceType) -> Result<usize, GenerationError<Security>> {
        let global_multiplexer_access_point_identifier = transfer_frame_data_field_request.global_multiplexer_access_point_identifier;

        let managed_multiplexer_access_point = match self.virtual_channel.data_field_content {
            VirtualChannelDataFieldContent::MultiplexerAccessPointChannels { .. } => self.virtual_channel.multiplexer_access_point_channel(&global_multiplexer_access_point_identifier).is_some(),
            _ => global_multiplexer_access_point_identifier.multiplexer_access_point_identifier == 0,
        };

        if !managed_multiplexer_access_point {
            return Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint);
        }

        let transfer_frame_layout = match service_type {
            ServiceType::SequenceControlled => self.sequence_controlled_transfer_frame_layout,
            ServiceType::Expedited => self.expedited_transfer_frame_layout,
        };

        let transfer_frame_data_field = transfer_frame_data_field_request.transfer_frame_data_field;
        let truncated = self.virtual_channel.truncated_transfer_frame_length.is_some();

        let valid_length = if transfer_frame_layout.transfer_frame_type == TransferFrameType::FixedLength || truncated {
            transfer_frame_data_field.len() == transfer_frame_layout.transfer_frame_data_field_length
        } else {
            (TRANSFER_FRAME_DATA_FIELD_LENGTH_MINIMUM..=transfer_frame_layout.transfer_frame_data_field_length).contains(&transfer_frame_data_field.len())
        };

        if !valid_length {
            return Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameDataFieldLength);
        }

        if truncated {
            let transfer_frame_data_zone_construction_rules = match TransferFrameDataField::new(transfer_frame_data_field) {
                Ok(transfer_frame_data_field) => match transfer_frame_data_field.transfer_frame_data_field_header() {
                    Ok(transfer_frame_data_field_header) => Some(transfer_frame_data_field_header.transfer_frame_data_zone_construction_rules()),
                    Err(_) => None,
                },
                Err(_) => None,
            };

            if transfer_frame_data_zone_construction_rules != Some(TransferFrameDataZoneConstructionRules::NoSegmentation) {
                return Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameDataZoneConstructionRules);
            }
        }

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_layout.transfer_frame_primary_header_length;
        let security_header_start = transfer_frame_layout.security_header_start();
        let transfer_frame_data_field_start = transfer_frame_layout.transfer_frame_data_field_start();
        let transfer_frame_data_field_end = transfer_frame_data_field_start + transfer_frame_data_field.len();
        let security_trailer_end = transfer_frame_layout.operational_control_field_start(transfer_frame_data_field.len());
        let transfer_frame_start = transfer_frame_primary_header_start;
        let transfer_frame_end = transfer_frame_layout.transfer_frame_length(transfer_frame_data_field.len());

        if transfer_frame_end > self.frame_initialization_buffer.len() {
            return Err(VirtualChannelGenerationFunctionError::TransferFrameBufferTooSmall);
        }

        self.frame_initialization_buffer[transfer_frame_start..transfer_frame_end].fill(0);

        let transfer_frame_primary_header = &mut self.frame_initialization_buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end];

        if truncated {
            if let Err(truncated_transfer_frame_primary_header_error) = write_truncated_transfer_frame_primary_header(transfer_frame_primary_header, &global_multiplexer_access_point_identifier, self.master_channel.source_or_destination_identifier) {
                return Err(VirtualChannelGenerationFunctionError::TruncatedTransferFramePrimaryHeaderError(truncated_transfer_frame_primary_header_error));
            }
        } else {
            let transfer_frame_primary_header_parameters = TransferFramePrimaryHeaderParameters {
                global_multiplexer_access_point_identifier,
                source_or_destination_identifier: self.master_channel.source_or_destination_identifier,
                transfer_frame_length: transfer_frame_end,
                bypass_sequence_control_flag: BypassSequenceControlFlag::from(service_type),
                protocol_control_command_flag: ProtocolControlCommandFlag::UserData,
                operational_control_field_flag: transfer_frame_layout.operational_control_field_length > 0,
                virtual_channel_frame_count_length: self.virtual_channel.virtual_channel_count_length(service_type),
                virtual_channel_frame_count: 0,
            };

            if let Err(transfer_frame_primary_header_error) = write_transfer_frame_primary_header(transfer_frame_primary_header, &transfer_frame_primary_header_parameters) {
                return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
            }
        }

        self.frame_initialization_buffer[transfer_frame_data_field_start..transfer_frame_data_field_end].copy_from_slice(transfer_frame_data_field);

        if self.virtual_channel.space_data_link_security.is_some() {
            let secured_start = transfer_frame_start;
            let secured_end = security_trailer_end;

            let secured_length = match self.space_data_link_security.apply_security(&mut self.frame_initialization_buffer[secured_start..secured_end], security_header_start, transfer_frame_data_field_end, &global_multiplexer_access_point_identifier.global_virtual_channel_identifier, Some(&global_multiplexer_access_point_identifier)) {
                Ok(secured) => secured.len(),
                Err(apply_security_error) => return Err(VirtualChannelGenerationFunctionError::ApplySecurityError(apply_security_error)),
            };

            if secured_length != security_trailer_end - security_header_start {
                return Err(VirtualChannelGenerationFunctionError::SpaceDataLinkSecurityLengthMismatch);
            }
        }

        Ok(transfer_frame_end)
    }
}

/// CCSDS 732.1-B-3 - 4.2.7 Virtual Channel Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TransferFrameLocation {
    FrameInitializationBuffer,
    TransferFrameBuffer,
}

/// CCSDS 732.1-B-3 - 4.2.7 Virtual Channel Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct GeneratedTransferFrame {
    transfer_frame_location: TransferFrameLocation,
    transfer_frame_end: usize,
    pub(crate) service_type: ServiceType,
    pub(crate) protocol_control_command_flag: ProtocolControlCommandFlag,
    pub(crate) repetitions: Option<u32>,
}

/// CCSDS 732.1-B-3 - 4.2.7 Virtual Channel Generation Function
pub(crate) enum GeneratedOutput<Parameters: UslpSpaceDataLinkProtocolParameters> {
    CommunicationsOperationProcedureNotification(CommunicationsOperationProcedureNotification<Parameters>),
    TransferFrame(GeneratedTransferFrame),
}

/// CCSDS 732.1-B-3 - 4.1.2.12 Virtual Channel Frame Count
fn set_virtual_channel_frame_count(transfer_frame_primary_header: &mut [u8], virtual_channel_frame_count: u64) -> Result<(), TransferFramePrimaryHeaderError> {
    match TransferFramePrimaryHeaderMut::new(transfer_frame_primary_header) {
        Ok(mut transfer_frame_primary_header) => transfer_frame_primary_header.set_virtual_channel_frame_count(virtual_channel_frame_count),
        Err(transfer_frame_primary_header_error) => Err(transfer_frame_primary_header_error),
    }
}

/// CCSDS 732.1-B-3 - 4.2.7.4 The Frame Finalization Procedure
fn frame_finalization_procedure<Parameters: UslpSpaceDataLinkProtocolParameters, ApplySecurityError>(transfer_frame_buffer: &mut [u8], transmit_request_for_frame: &TransmitRequestForFrame<'_, UslpCommunicationsOperationProcedureParameters<Parameters>>, frame_finalization: &FrameFinalization<'_, '_>, expedited_virtual_channel_frame_count: &mut u64) -> Result<(usize, ServiceType, Option<u32>), VirtualChannelGenerationFunctionError<ApplySecurityError>> {
    let virtual_channel = frame_finalization.virtual_channel;

    match (transmit_request_for_frame.bypass_flag, transmit_request_for_frame.control_command_flag, transmit_request_for_frame.transfer_frame_data_field) {
        (bypass_flag, ControlCommandFlag::TypeD, ccsds_cop1_rs::service::TransferFrameDataField::FrameDataUnit(partially_complete_transfer_frame)) => {
            let (service_type, transfer_frame_layout, virtual_channel_frame_count, repetitions) = match bypass_flag {
                BypassFlag::TypeA => (ServiceType::SequenceControlled, frame_finalization.sequence_controlled_transfer_frame_layout, u64::from(transmit_request_for_frame.frame_sequence_number), Some(virtual_channel.repetitions_for_sequence_controlled_service)),
                BypassFlag::TypeB => (ServiceType::Expedited, frame_finalization.expedited_transfer_frame_layout, *expedited_virtual_channel_frame_count, None),
            };

            let transfer_frame_start = 0usize;
            let transfer_frame_end = partially_complete_transfer_frame.len();
            let transfer_frame_primary_header_start = transfer_frame_start;
            let transfer_frame_primary_header_end = transfer_frame_layout.transfer_frame_primary_header_length;

            if transfer_frame_end > transfer_frame_buffer.len() || transfer_frame_end < transfer_frame_primary_header_end {
                return Err(VirtualChannelGenerationFunctionError::TransferFrameBufferTooSmall);
            }

            transfer_frame_buffer[transfer_frame_start..transfer_frame_end].copy_from_slice(partially_complete_transfer_frame);

            let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut transfer_frame_buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
                Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
                Err(transfer_frame_primary_header_error) => return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
            };

            transfer_frame_primary_header.set_bypass_sequence_control_flag(BypassSequenceControlFlag::from(service_type));
            transfer_frame_primary_header.set_protocol_control_command_flag(ProtocolControlCommandFlag::UserData);

            if let Err(transfer_frame_primary_header_error) = transfer_frame_primary_header.set_virtual_channel_frame_count(virtual_channel_frame_count) {
                return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
            }

            if service_type == ServiceType::Expedited {
                *expedited_virtual_channel_frame_count = next_virtual_channel_frame_count(*expedited_virtual_channel_frame_count, virtual_channel.virtual_channel_count_length_for_expedited_quality_of_service);
            }

            Ok((transfer_frame_end, service_type, repetitions))
        },
        (BypassFlag::TypeB, ControlCommandFlag::TypeC, ccsds_cop1_rs::service::TransferFrameDataField::ControlCommand(control_command)) => {
            let transfer_frame_layout = frame_finalization.expedited_transfer_frame_layout;
            let transfer_frame_primary_header_start = 0usize;
            let transfer_frame_primary_header_end = transfer_frame_layout.transfer_frame_primary_header_length;
            let transfer_frame_data_field_header_start = transfer_frame_layout.security_header_start();
            let transfer_frame_data_field_header_end = transfer_frame_data_field_header_start + TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM;
            let control_command_start = transfer_frame_data_field_header_end;
            let control_command_end = transfer_frame_buffer.len();

            if control_command_start > transfer_frame_buffer.len() {
                return Err(VirtualChannelGenerationFunctionError::TransferFrameBufferTooSmall);
            }

            transfer_frame_buffer.fill(0);

            let control_command_length = match Parameters::encode_control_command(control_command, &mut transfer_frame_buffer[control_command_start..control_command_end]) {
                Some(control_command_length) => control_command_length,
                None => return Err(VirtualChannelGenerationFunctionError::InvalidControlCommand),
            };

            let control_command_end = control_command_start + control_command_length;
            let operational_control_field_end = control_command_end + transfer_frame_layout.operational_control_field_length;
            let transfer_frame_end = operational_control_field_end + transfer_frame_layout.frame_error_control_field_length;

            if transfer_frame_end > transfer_frame_buffer.len() {
                return Err(VirtualChannelGenerationFunctionError::InvalidControlCommand);
            }

            let mut transfer_frame_data_field_header = match TransferFrameDataFieldHeaderMut::new(&mut transfer_frame_buffer[transfer_frame_data_field_header_start..transfer_frame_data_field_header_end]) {
                Ok(transfer_frame_data_field_header) => transfer_frame_data_field_header,
                Err(_) => return Err(VirtualChannelGenerationFunctionError::InvalidControlCommand),
            };

            transfer_frame_data_field_header.set_transfer_frame_data_zone_construction_rules(TransferFrameDataZoneConstructionRules::NoSegmentation);

            if transfer_frame_data_field_header.set_unified_space_data_link_protocol_identifier(frame_finalization.control_commands_unified_space_data_link_protocol_identifier).is_err() {
                return Err(VirtualChannelGenerationFunctionError::InvalidControlCommand);
            }

            let transfer_frame_primary_header_parameters = TransferFramePrimaryHeaderParameters {
                global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: transmit_request_for_frame.global_virtual_channel_identifier, multiplexer_access_point_identifier: 0 },
                source_or_destination_identifier: frame_finalization.master_channel.source_or_destination_identifier,
                transfer_frame_length: transfer_frame_end,
                bypass_sequence_control_flag: BypassSequenceControlFlag::Expedited,
                protocol_control_command_flag: ProtocolControlCommandFlag::ProtocolControlInformation,
                operational_control_field_flag: transfer_frame_layout.operational_control_field_length > 0,
                virtual_channel_frame_count_length: virtual_channel.virtual_channel_count_length_for_expedited_quality_of_service,
                virtual_channel_frame_count: *expedited_virtual_channel_frame_count,
            };

            if let Err(transfer_frame_primary_header_error) = write_transfer_frame_primary_header(&mut transfer_frame_buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end], &transfer_frame_primary_header_parameters) {
                return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
            }

            *expedited_virtual_channel_frame_count = next_virtual_channel_frame_count(*expedited_virtual_channel_frame_count, virtual_channel.virtual_channel_count_length_for_expedited_quality_of_service);

            Ok((transfer_frame_end, ServiceType::Expedited, Some(virtual_channel.repetitions_for_control_commands)))
        },
        _ => Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError::ReservedFlagCombination)),
    }
}

/// CCSDS 732.1-B-3 - 3.12 COPs Management Service
fn communications_operation_procedure_notification<Parameters: UslpSpaceDataLinkProtocolParameters>(higher_procedures_notification: &HigherProceduresNotification<UslpCommunicationsOperationProcedureParameters<Parameters>>) -> Option<CommunicationsOperationProcedureNotification<Parameters>> {
    match higher_procedures_notification {
        HigherProceduresNotification::DirectiveNotification(directive_notification) => match directive_notification.request_identifier {
            RequestIdentifier::DirectiveIdentifier(directive_identifier) => Some(CommunicationsOperationProcedureNotification::DirectiveNotifyIndication(DirectiveNotifyIndication { global_virtual_channel_identifier: directive_notification.global_virtual_channel_identifier, directive_identifier, notification_type: directive_notification.notification_type })),
            RequestIdentifier::TransferFrameDataField { .. } => None,
        },
        HigherProceduresNotification::AsynchronousNotification(asynchronous_notification) => Some(CommunicationsOperationProcedureNotification::AsyncNotifyIndication(AsyncNotifyIndication { global_virtual_channel_identifier: asynchronous_notification.global_virtual_channel_identifier, notification_type: asynchronous_notification.notification_type })),
        HigherProceduresNotification::TransferNotification(transfer_notification) => match transfer_notification.request_identifier {
            RequestIdentifier::TransferFrameDataField { multiplexer_access_point_identifier, service_data_unit_identifier, service_type } => Some(CommunicationsOperationProcedureNotification::TransferFrameDataFieldNotifyIndication(TransferFrameDataFieldNotifyIndication {
                global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: transfer_notification.global_virtual_channel_identifier, multiplexer_access_point_identifier },
                service_data_unit_identifier,
                service_type,
                notification_type: transfer_notification.notification_type,
            })),
            RequestIdentifier::DirectiveIdentifier(_) => None,
        },
    }
}

/// CCSDS 232.1-B-2 - 3.2.2 Directive Request
fn frame_operation_procedure_directive_request<Parameters: UslpSpaceDataLinkProtocolParameters>(directive_request: &DirectiveRequest<Parameters>) -> ccsds_cop1_rs::service::directive_request::DirectiveRequest<UslpCommunicationsOperationProcedureParameters<Parameters>> {
    ccsds_cop1_rs::service::directive_request::DirectiveRequest::new(RequestIdentifier::DirectiveIdentifier(directive_request.directive_identifier), directive_request.global_virtual_channel_identifier, directive_request.directive_type)
}

#[cfg(test)]
mod test {
    use core::fmt::Debug;

    use ccsds_cop1_rs::function::frame_operation_procedure::State;
    use ccsds_cop1_rs::service::directive_request::DirectiveType;
    use ccsds_cop1_rs::service::transfer_notification::NotificationType;

    use crate::function::ApplySecurity;
    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::TransferFrameDataFieldRequest;
    use crate::function::managed_parameters::CommunicationsOperationProcedureInEffect;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::managed_parameters::test::virtual_channel_access;
    use crate::function::test::SPACE_DATA_LINK_SECURITY;
    use crate::function::test::TOY_KEY;
    use crate::function::test::TestTimer;
    use crate::function::test::ToySecurity;
    use crate::function::test::frame_operation_procedure_fixture;
    use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
    use crate::function::virtual_channel_generation_function::TransferFrameDataFieldNotifyIndication;
    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionInput;
    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionOutput;
    use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::UslpFrameOperationProcedure;
    use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
    use crate::service::ServiceType;
    use crate::service::communications_operation_procedures_management_service::directive_request::DirectiveRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_multiplexer_access_point_identifier;
    use crate::service::test::global_virtual_channel_identifier;

    const CAPTURED_LENGTH: usize = 64;
    const GENERATED_COUNT: usize = 8;
    const SERVICE_DATA_UNIT_IDENTIFIER: u32 = 7;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Generated {
        Notification(CommunicationsOperationProcedureNotification<TestParameters>),
        TransferFrame { transfer_frame: [u8; CAPTURED_LENGTH], length: usize, service_type: ServiceType, repetitions: Option<u32> },
    }

    fn request(virtual_channel_identifier: u8, multiplexer_access_point_identifier: u8, transfer_frame_data_field: &[u8], service_type: ServiceType) -> TransferFrameDataFieldRequest<'_, TestParameters> {
        TransferFrameDataFieldRequest { global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier, multiplexer_access_point_identifier), transfer_frame_data_field, service_type, service_data_unit_identifier: Some(SERVICE_DATA_UNIT_IDENTIFIER) }
    }

    fn generation<'c, 'b, 'q, 's, Security: ApplySecurity>(physical_channel_transfer_frame_type: TransferFrameType, transfer_frame_length: usize, inclusion_of_operational_control_field_required: bool, virtual_channel: VirtualChannelManagedParameters<'c>, frame_operation_procedure: Option<UslpFrameOperationProcedure<'q, 's, TestParameters, TestTimer>>, space_data_link_security: Security, buffer: &'b mut [u8]) -> VirtualChannelGenerationFunction<'c, 'b, 'q, 's, TestParameters, TestTimer, Security>
    where
        Security::Error: Debug,
    {
        match VirtualChannelGenerationFunction::new(physical_channel(physical_channel_transfer_frame_type, transfer_frame_length, false), master_channel(physical_channel_transfer_frame_type, inclusion_of_operational_control_field_required), virtual_channel, frame_operation_procedure, space_data_link_security, buffer) {
            Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
            Err(virtual_channel_generation_function_error) => panic!("{virtual_channel_generation_function_error:?}"),
        }
    }

    fn drain<Security>(virtual_channel_generation_function: &mut VirtualChannelGenerationFunction<'_, '_, '_, '_, TestParameters, TestTimer, Security>) -> [Option<Generated>; GENERATED_COUNT]
    where
        Security: ApplySecurity,
        Security::Error: Debug,
    {
        let mut generated = [None; GENERATED_COUNT];
        let mut count = 0usize;

        loop {
            let output = match virtual_channel_generation_function.output() {
                Ok(Some(VirtualChannelGenerationFunctionOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))) => Generated::Notification(communications_operation_procedure_notification),
                Ok(Some(VirtualChannelGenerationFunctionOutput::TransferFrame { transfer_frame, service_type, repetitions })) => {
                    let mut captured = [0u8; CAPTURED_LENGTH];
                    let captured_start = 0usize;
                    let captured_end = transfer_frame.len();

                    captured[captured_start..captured_end].copy_from_slice(transfer_frame);

                    Generated::TransferFrame { transfer_frame: captured, length: captured_end, service_type, repetitions }
                },
                Ok(None) => break,
                Err(virtual_channel_generation_function_error) => panic!("{virtual_channel_generation_function_error:?}"),
            };

            generated[count] = Some(output);
            count += 1;
        }

        generated
    }

    fn captured_transfer_frames(generated: &[Option<Generated>; GENERATED_COUNT]) -> impl Iterator<Item = (&[u8], ServiceType, Option<u32>)> {
        generated.iter().flatten().filter_map(|generated| match generated {
            Generated::TransferFrame { transfer_frame, length, service_type, repetitions } => {
                let transfer_frame_start = 0usize;
                let transfer_frame_end = *length;

                Some((&transfer_frame[transfer_frame_start..transfer_frame_end], *service_type, *repetitions))
            },
            Generated::Notification(_) => None,
        })
    }

    fn generate<Security>(virtual_channel_generation_function: &mut VirtualChannelGenerationFunction<'_, '_, '_, '_, TestParameters, TestTimer, Security>, virtual_channel_generation_function_input: &VirtualChannelGenerationFunctionInput<'_, TestParameters>)
    where
        Security: ApplySecurity,
        Security::Error: Debug,
    {
        if let Err(virtual_channel_generation_function_error) = virtual_channel_generation_function.generate(virtual_channel_generation_function_input) {
            panic!("{virtual_channel_generation_function_error:?}");
        }
    }

    #[test]
    fn generates_expedited_transfer_frames_without_communications_operation_procedure() {
        let mut buffer = [0u8; 128];
        let mut virtual_channel_generation_function = generation(TransferFrameType::VariableLength, 64, false, virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access()), None, NoSpaceDataLinkSecurity, &mut buffer);

        assert!(virtual_channel_generation_function.matches(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1)));
        assert_eq!(virtual_channel_generation_function.global_virtual_channel_identifier(), global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1));

        for virtual_channel_frame_count in [0x00u8, 0x01] {
            generate(&mut virtual_channel_generation_function, &VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(request(1, 0, &[0xE5, 1, 2, 3], ServiceType::SequenceControlled)));

            let generated = drain(&mut virtual_channel_generation_function);
            let mut transfer_frames = captured_transfer_frames(&generated);

            assert_eq!(transfer_frames.next(), Some((&[0xC1, 0x23, 0x40, 0x20, 0x00, 0x0D, 0x81, virtual_channel_frame_count, 0xE5, 1, 2, 3, 0x00, 0x00][..], ServiceType::Expedited, None)));
            assert_eq!(transfer_frames.next(), None);
        }
    }

    #[test]
    fn rejects_invalid_transfer_frame_data_field_requests() {
        let mut buffer = [0u8; 128];
        let mut virtual_channel_generation_function = generation(TransferFrameType::VariableLength, 64, false, virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access()), None, NoSpaceDataLinkSecurity, &mut buffer);
        let too_long = [0xE5u8; 55];

        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(request(2, 0, &[0xE5, 1], ServiceType::Expedited))), Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(request(1, 1, &[0xE5, 1], ServiceType::Expedited))), Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(request(1, 0, &[], ServiceType::Expedited))), Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameDataFieldLength));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(request(1, 0, &too_long, ServiceType::Expedited))), Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameDataFieldLength));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::TimerExpired), Err(VirtualChannelGenerationFunctionError::CommunicationsOperationProcedureNotInEffect));
        assert!(matches!(virtual_channel_generation_function.output(), Ok(None)));

        frame_operation_procedure_fixture!(frame_operation_procedure, 2, State::Active);

        let mut buffer = [0u8; 128];

        assert!(matches!(VirtualChannelGenerationFunction::new(physical_channel(TransferFrameType::VariableLength, 64, false), master_channel(TransferFrameType::VariableLength, false), virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access()), Some(frame_operation_procedure), NoSpaceDataLinkSecurity, &mut buffer), Err(VirtualChannelGenerationFunctionError::InvalidFrameOperationProcedure)));

        let mut buffer = [0u8; 100];

        assert!(matches!(VirtualChannelGenerationFunction::<TestParameters, TestTimer, NoSpaceDataLinkSecurity>::new(physical_channel(TransferFrameType::VariableLength, 64, false), master_channel(TransferFrameType::VariableLength, false), virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access()), None, NoSpaceDataLinkSecurity, &mut buffer), Err(VirtualChannelGenerationFunctionError::TransferFrameBufferTooSmall)));
    }

    #[test]
    fn generates_fixed_length_transfer_frames_with_operational_control_field() {
        let mut buffer = [0u8; 48];
        let mut virtual_channel_generation_function = generation(TransferFrameType::FixedLength, 24, true, virtual_channel(TransferFrameType::FixedLength, 1, virtual_channel_access()), None, NoSpaceDataLinkSecurity, &mut buffer);
        let transfer_frame_data_field = [0x25u8, 0x00, 0x00, 1, 2, 3, 4, 5, 6, 7];

        generate(&mut virtual_channel_generation_function, &VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(request(1, 0, &transfer_frame_data_field, ServiceType::Expedited)));

        let generated = drain(&mut virtual_channel_generation_function);
        let mut transfer_frames = captured_transfer_frames(&generated);

        assert_eq!(transfer_frames.next(), Some((&[0xC1, 0x23, 0x40, 0x20, 0x00, 0x17, 0x89, 0x00, 0x25, 0x00, 0x00, 1, 2, 3, 4, 5, 6, 7, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00][..], ServiceType::Expedited, None)));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(request(1, 0, &transfer_frame_data_field[..9], ServiceType::Expedited))), Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameDataFieldLength));
    }

    #[test]
    fn generates_truncated_transfer_frames() {
        let mut virtual_channel = virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access());

        virtual_channel.truncated_transfer_frame_length = Some(8);

        let mut buffer = [0u8; 128];
        let mut virtual_channel_generation_function = generation(TransferFrameType::VariableLength, 64, false, virtual_channel, None, NoSpaceDataLinkSecurity, &mut buffer);

        generate(&mut virtual_channel_generation_function, &VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(request(1, 0, &[0xE5, 1, 2, 3], ServiceType::Expedited)));

        let generated = drain(&mut virtual_channel_generation_function);
        let mut transfer_frames = captured_transfer_frames(&generated);

        assert_eq!(transfer_frames.next(), Some((&[0xC1, 0x23, 0x40, 0x21, 0xE5, 1, 2, 3][..], ServiceType::Expedited, None)));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(request(1, 0, &[0x85, 1, 2, 3], ServiceType::Expedited))), Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameDataZoneConstructionRules));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(request(1, 0, &[0xE5, 1, 2], ServiceType::Expedited))), Err(VirtualChannelGenerationFunctionError::InvalidTransferFrameDataFieldLength));
    }

    #[test]
    fn generates_transfer_frames_with_communications_operation_procedure_1() {
        let mut virtual_channel = virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access());

        virtual_channel.communications_operation_procedure_in_effect = CommunicationsOperationProcedureInEffect::CommunicationsOperationProcedure1;

        frame_operation_procedure_fixture!(frame_operation_procedure, 1, State::Active);

        let mut buffer = [0u8; 128];
        let mut virtual_channel_generation_function = generation(TransferFrameType::VariableLength, 64, false, virtual_channel, Some(frame_operation_procedure), NoSpaceDataLinkSecurity, &mut buffer);

        generate(&mut virtual_channel_generation_function, &VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(request(1, 0, &[0xE5, 1, 2, 3], ServiceType::SequenceControlled)));

        let generated = drain(&mut virtual_channel_generation_function);
        let mut transfer_frames = captured_transfer_frames(&generated);

        assert_eq!(transfer_frames.next(), Some((&[0xC1, 0x23, 0x40, 0x20, 0x00, 0x0D, 0x01, 0x00, 0xE5, 1, 2, 3, 0x00, 0x00][..], ServiceType::SequenceControlled, Some(2))));
        assert_eq!(transfer_frames.next(), None);
        assert!(generated.contains(&Some(Generated::Notification(CommunicationsOperationProcedureNotification::TransferFrameDataFieldNotifyIndication(TransferFrameDataFieldNotifyIndication { global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 0), service_data_unit_identifier: Some(SERVICE_DATA_UNIT_IDENTIFIER), service_type: ServiceType::SequenceControlled, notification_type: NotificationType::AcceptResponseToRequestToTransferFrameDataUnit })))));

        generate(&mut virtual_channel_generation_function, &VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(request(1, 0, &[0xE5, 4], ServiceType::Expedited)));

        let generated = drain(&mut virtual_channel_generation_function);
        let mut transfer_frames = captured_transfer_frames(&generated);

        assert_eq!(transfer_frames.next(), Some((&[0xC1, 0x23, 0x40, 0x20, 0x00, 0x0B, 0x81, 0x00, 0xE5, 4, 0x00, 0x00][..], ServiceType::Expedited, None)));
        assert_eq!(transfer_frames.next(), None);
    }

    #[test]
    fn generates_control_command_transfer_frames() {
        let mut virtual_channel = virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access());

        virtual_channel.communications_operation_procedure_in_effect = CommunicationsOperationProcedureInEffect::CommunicationsOperationProcedure1;

        frame_operation_procedure_fixture!(frame_operation_procedure, 1, State::Initial);

        let mut buffer = [0u8; 128];
        let mut virtual_channel_generation_function = generation(TransferFrameType::VariableLength, 64, false, virtual_channel, Some(frame_operation_procedure), NoSpaceDataLinkSecurity, &mut buffer);

        generate(&mut virtual_channel_generation_function, &VirtualChannelGenerationFunctionInput::DirectiveRequest(DirectiveRequest { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), directive_identifier: 9, directive_type: DirectiveType::InitiateAdServiceWithUnlock }));

        let generated = drain(&mut virtual_channel_generation_function);
        let mut transfer_frames = captured_transfer_frames(&generated);

        assert_eq!(transfer_frames.next(), Some((&[0xC1, 0x23, 0x40, 0x20, 0x00, 0x0B, 0xC1, 0x00, 0xE1, 0x00, 0x00, 0x00][..], ServiceType::Expedited, Some(3))));
        assert_eq!(transfer_frames.next(), None);
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::DirectiveRequest(DirectiveRequest { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), directive_identifier: 9, directive_type: DirectiveType::TerminateAdService })), Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint));
    }

    #[test]
    fn applies_space_data_link_security() {
        let mut virtual_channel = virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access());

        virtual_channel.space_data_link_security = Some(SPACE_DATA_LINK_SECURITY);

        let mut buffer = [0u8; 128];
        let mut virtual_channel_generation_function = generation(TransferFrameType::VariableLength, 64, false, virtual_channel, None, ToySecurity, &mut buffer);

        generate(&mut virtual_channel_generation_function, &VirtualChannelGenerationFunctionInput::TransferFrameDataFieldRequest(request(1, 0, &[0xE5, 1, 2], ServiceType::Expedited)));

        let generated = drain(&mut virtual_channel_generation_function);
        let mut transfer_frames = captured_transfer_frames(&generated);

        assert_eq!(transfer_frames.next(), Some((&[0xC1, 0x23, 0x40, 0x20, 0x00, 0x0E, 0x81, 0x00, 0x00, 0x01, 0xE5 ^ TOY_KEY, 1 ^ TOY_KEY, 2 ^ TOY_KEY, 0x00, 0x00][..], ServiceType::Expedited, None)));
    }
}
