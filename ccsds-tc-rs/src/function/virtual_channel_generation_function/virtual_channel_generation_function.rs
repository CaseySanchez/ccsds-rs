use ccsds_cop1_rs::function::Timer;
use ccsds_cop1_rs::function::frame_operation_procedure::Event;
use ccsds_cop1_rs::function::frame_operation_procedure::HigherProceduresNotification;
use ccsds_cop1_rs::function::frame_operation_procedure::LowerProceduresRequest;
use ccsds_cop1_rs::function::frame_operation_procedure::Output;
use ccsds_cop1_rs::function::frame_operation_procedure::frame_operation_procedure::FrameOperationProcedure;
use ccsds_cop1_rs::service::BypassFlag;
use ccsds_cop1_rs::service::ControlCommandFlag;
use ccsds_cop1_rs::service::TransferFrameDataField;
use ccsds_cop1_rs::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
use ccsds_cop1_rs::service::request_to_transfer_frame_data_unit::RequestToTransferFrameDataUnit;
use ccsds_cop1_rs::service::response::Response;
use ccsds_cop1_rs::service::response::ResponseType;
use ccsds_cop1_rs::service::transmit_request_for_frame::TransmitRequestForFrame;

use crate::function::ApplySecurity;
use crate::function::FrameDataUnitRequest;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::PresenceOfSegmentHeader;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1;
use crate::protocol_data_unit::communications_link_control_word::communications_link_control_word::CommunicationsLinkControlWord;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommand;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SEGMENT_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::segment_header_mut::SegmentHeaderMut;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::ServiceType;
use crate::service::TcSpaceDataLinkProtocolParameters;
use crate::service::communications_operation_procedure_management_service::RequestIdentifier;
use crate::service::communications_operation_procedure_management_service::TcCommunicationsOperationProcedureParameters;
use crate::service::communications_operation_procedure_management_service::async_notify_indication::AsyncNotifyIndication;
use crate::service::communications_operation_procedure_management_service::directive_notify_indication::DirectiveNotifyIndication;
use crate::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;

pub use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
pub use crate::function::virtual_channel_generation_function::FrameDataUnitNotifyIndication;
pub use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
pub use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionInput;
pub use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionOutput;

type GenerationError<Security> = VirtualChannelGenerationFunctionError<<Security as ApplySecurity>::Error>;

/// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
pub type TcFrameOperationProcedure<'q, 's, Parameters, TimerImplementation> = FrameOperationProcedure<'q, 's, TcCommunicationsOperationProcedureParameters<Parameters>, TimerImplementation>;

/// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
pub struct VirtualChannelGenerationFunction<'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
{
    physical_channel: PhysicalChannelManagedParameters<'c>,
    master_channel: MasterChannelManagedParameters<'c>,
    virtual_channel: VirtualChannelManagedParameters<'c>,
    multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>],
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub frame_operation_procedure: TcFrameOperationProcedure<'q, 's, Parameters, TimerImplementation>,
    space_data_link_security: Security,
    frame_initialization_buffer: &'b mut [u8],
    transfer_frame_buffer: &'b mut [u8],
    type_bd_frame_end: Option<usize>,
}

impl<'c, 'b, 'q, 's, Parameters, TimerImplementation, Security> VirtualChannelGenerationFunction<'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
{
    /// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>, virtual_channel: VirtualChannelManagedParameters<'c>, multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>], frame_operation_procedure: TcFrameOperationProcedure<'q, 's, Parameters, TimerImplementation>, space_data_link_security: Security, buffer: &'b mut [u8]) -> Result<Self, GenerationError<Security>> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if let Err(managed_parameters_error) = master_channel.validate() {
            return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if let Err(managed_parameters_error) = virtual_channel.validate(&physical_channel) {
            return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if master_channel.spacecraft_identifier != virtual_channel.spacecraft_identifier || !master_channel.valid_virtual_channel_identifiers.contains(&virtual_channel.virtual_channel_identifier) {
            return Err(VirtualChannelGenerationFunctionError::UnmanagedVirtualChannel);
        }

        for multiplexer_access_point_channel in multiplexer_access_point_channels {
            if let Err(managed_parameters_error) = multiplexer_access_point_channel.validate() {
                return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
            }

            let managed = multiplexer_access_point_channel.spacecraft_identifier == virtual_channel.spacecraft_identifier
                && multiplexer_access_point_channel.virtual_channel_identifier == virtual_channel.virtual_channel_identifier
                && matches!(virtual_channel.presence_of_segment_header, PresenceOfSegmentHeader::Present { valid_multiplexer_access_point_identifiers } if valid_multiplexer_access_point_identifiers.contains(&multiplexer_access_point_channel.multiplexer_access_point_identifier));

            if !managed {
                return Err(VirtualChannelGenerationFunctionError::UnmanagedMultiplexerAccessPointChannel);
            }
        }

        let global_virtual_channel_identifier = GlobalVirtualChannelIdentifier {
            master_channel_identifier: MasterChannelIdentifier { transfer_frame_version_number: physical_channel.transfer_frame_version_number, spacecraft_identifier: virtual_channel.spacecraft_identifier },
            virtual_channel_identifier: virtual_channel.virtual_channel_identifier,
        };

        if frame_operation_procedure.global_virtual_channel_identifier != global_virtual_channel_identifier {
            return Err(VirtualChannelGenerationFunctionError::InvalidFrameOperationProcedure);
        }

        let maximum_transfer_frame_length = physical_channel.maximum_transfer_frame_length;

        let (frame_initialization_buffer, transfer_frame_buffer) = match buffer.split_at_mut_checked(maximum_transfer_frame_length) {
            Some(buffers) => buffers,
            None => return Err(VirtualChannelGenerationFunctionError::TransferFrameBufferTooSmall),
        };

        if transfer_frame_buffer.len() < maximum_transfer_frame_length {
            return Err(VirtualChannelGenerationFunctionError::TransferFrameBufferTooSmall);
        }

        Ok(Self {
            physical_channel,
            master_channel,
            virtual_channel,
            multiplexer_access_point_channels,
            global_virtual_channel_identifier,
            frame_operation_procedure,
            space_data_link_security,
            frame_initialization_buffer,
            transfer_frame_buffer,
            type_bd_frame_end: None,
        })
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier == *global_virtual_channel_identifier
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn global_virtual_channel_identifier(&self) -> GlobalVirtualChannelIdentifier {
        self.global_virtual_channel_identifier
    }

    /// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
    pub fn generate(&mut self, virtual_channel_generation_function_input: &VirtualChannelGenerationFunctionInput<'_, Parameters>) -> Result<(), GenerationError<Security>> {
        match virtual_channel_generation_function_input {
            VirtualChannelGenerationFunctionInput::FrameDataUnitRequest(frame_data_unit_request) => self.frame_data_unit(frame_data_unit_request),
            VirtualChannelGenerationFunctionInput::VirtualChannelAccessRequest(virtual_channel_access_request) => {
                if !matches!(self.virtual_channel.presence_of_segment_header, PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit, .. }) {
                    return Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint);
                }

                let frame_data_unit_request = FrameDataUnitRequest {
                    global_virtual_channel_identifier: virtual_channel_access_request.global_virtual_channel_identifier,
                    segment_header: None,
                    user_data: virtual_channel_access_request.virtual_channel_access_service_data_unit,
                    service_type: virtual_channel_access_request.service_type,
                    service_data_unit_identifier: Some(virtual_channel_access_request.service_data_unit_identifier),
                };

                self.frame_data_unit(&frame_data_unit_request)
            },
            VirtualChannelGenerationFunctionInput::DirectiveRequest(directive_request) => {
                if !self.matches(&directive_request.global_virtual_channel_identifier) {
                    return Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint);
                }

                self.operate(&Event::DirectiveRequest(frame_operation_procedure_directive_request(directive_request)))
            },
            VirtualChannelGenerationFunctionInput::CommunicationsLinkControlWord { master_channel_identifier, communications_link_control_word } => match self.communications_link_control_word_report(master_channel_identifier, communications_link_control_word) {
                Ok(Some(Some(communications_link_control_word_report))) => self.operate(&Event::CommunicationsLinkControlWordArrived(communications_link_control_word_report)),
                Ok(Some(None)) => self.operate(&Event::InvalidCommunicationsLinkControlWordArrived),
                Ok(None) => Ok(()),
                Err(virtual_channel_generation_function_error) => Err(virtual_channel_generation_function_error),
            },
            VirtualChannelGenerationFunctionInput::TimerExpired => self.operate(&Event::TimerExpired),
            VirtualChannelGenerationFunctionInput::Response(response_type) => self.operate(&Event::Response(Response::new(self.global_virtual_channel_identifier, *response_type))),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
    pub fn output(&mut self) -> Result<Option<VirtualChannelGenerationFunctionOutput<'_, Parameters>>, GenerationError<Security>> {
        match self.next_output() {
            Ok(Some(GeneratedOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))) => Ok(Some(VirtualChannelGenerationFunctionOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))),
            Ok(Some(GeneratedOutput::TransferFrame(generated_transfer_frame))) => Ok(Some(VirtualChannelGenerationFunctionOutput::TransferFrame { transfer_frame: self.transfer_frame(&generated_transfer_frame), transfer_frame_type: generated_transfer_frame.transfer_frame_type, repetitions: generated_transfer_frame.repetitions })),
            Ok(None) => Ok(None),
            Err(virtual_channel_generation_function_error) => Err(virtual_channel_generation_function_error),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
    pub(crate) fn transfer_frame(&mut self, generated_transfer_frame: &GeneratedTransferFrame) -> &mut [u8] {
        let transfer_frame_start = 0usize;
        let transfer_frame_end = generated_transfer_frame.transfer_frame_end;

        match generated_transfer_frame.transfer_frame_location {
            TransferFrameLocation::FrameInitializationBuffer => &mut self.frame_initialization_buffer[transfer_frame_start..transfer_frame_end],
            TransferFrameLocation::TransferFrameBuffer => &mut self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end],
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
    pub(crate) fn next_output(&mut self) -> Result<Option<GeneratedOutput<Parameters>>, GenerationError<Security>> {
        let maximum_transfer_frame_length = self.maximum_transfer_frame_length();

        loop {
            let transfer_frame = match self.frame_operation_procedure.output() {
                Ok(Some(Output::HigherProceduresNotification(higher_procedures_notification))) => {
                    if let Some(communications_operation_procedure_notification) = communications_operation_procedure_notification(&higher_procedures_notification) {
                        return Ok(Some(GeneratedOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification)));
                    }

                    continue;
                },
                Ok(Some(Output::LowerProceduresRequest(LowerProceduresRequest::AbortRequest(_)))) => continue,
                Ok(Some(Output::LowerProceduresRequest(LowerProceduresRequest::TransmitRequestForFrame(transmit_request_for_frame)))) => {
                    let transfer_frame_type = match (transmit_request_for_frame.bypass_flag, transmit_request_for_frame.control_command_flag) {
                        (BypassFlag::TypeA, ControlCommandFlag::TypeD) => TransferFrameType::TypeAD,
                        (BypassFlag::TypeB, ControlCommandFlag::TypeC) => TransferFrameType::TypeBC,
                        (BypassFlag::TypeB, ControlCommandFlag::TypeD) => TransferFrameType::TypeBD,
                        (BypassFlag::TypeA, ControlCommandFlag::TypeC) => return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError::ReservedBypassFlagAndControlCommandFlag)),
                    };

                    match frame_finalization_procedure(&mut *self.transfer_frame_buffer, maximum_transfer_frame_length, self.physical_channel.presence_of_frame_error_control, &transmit_request_for_frame, transfer_frame_type) {
                        Ok(transfer_frame_end) => Ok((transfer_frame_end, transfer_frame_type)),
                        Err(virtual_channel_generation_function_error) => Err((virtual_channel_generation_function_error, transfer_frame_type)),
                    }
                },
                Ok(None) => break,
                Err(frame_operation_procedure_error) => return Err(VirtualChannelGenerationFunctionError::FrameOperationProcedureError(frame_operation_procedure_error)),
            };

            match transfer_frame {
                Ok((transfer_frame_end, transfer_frame_type)) => {
                    let repetitions = match transfer_frame_type {
                        TransferFrameType::TypeAD => Some(self.virtual_channel.repetitions_for_type_a_service),
                        TransferFrameType::TypeBC => Some(self.virtual_channel.repetitions_for_control_commands),
                        TransferFrameType::TypeBD => None,
                    };

                    return Ok(Some(GeneratedOutput::TransferFrame(GeneratedTransferFrame { transfer_frame_location: TransferFrameLocation::TransferFrameBuffer, transfer_frame_end, transfer_frame_type, repetitions })));
                },
                Err((virtual_channel_generation_function_error, transfer_frame_type)) => {
                    let response_type = match transfer_frame_type {
                        TransferFrameType::TypeAD => ResponseType::AdReject,
                        TransferFrameType::TypeBC => ResponseType::BcReject,
                        TransferFrameType::TypeBD => ResponseType::BdReject,
                    };

                    if let Err(frame_operation_procedure_error) = self.frame_operation_procedure.operate(&Event::Response(Response::new(self.global_virtual_channel_identifier, response_type))) {
                        return Err(VirtualChannelGenerationFunctionError::FrameOperationProcedureError(frame_operation_procedure_error));
                    }

                    return Err(virtual_channel_generation_function_error);
                },
            }
        }

        match self.type_bd_frame_end.take() {
            Some(transfer_frame_end) => Ok(Some(GeneratedOutput::TransferFrame(GeneratedTransferFrame { transfer_frame_location: TransferFrameLocation::FrameInitializationBuffer, transfer_frame_end, transfer_frame_type: TransferFrameType::TypeBD, repetitions: None }))),
            None => Ok(None),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
    fn operate(&mut self, event: &Event<'_, TcCommunicationsOperationProcedureParameters<Parameters>>) -> Result<(), GenerationError<Security>> {
        match self.frame_operation_procedure.operate(event) {
            Ok(_) => Ok(()),
            Err(frame_operation_procedure_error) => Err(VirtualChannelGenerationFunctionError::FrameOperationProcedureError(frame_operation_procedure_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
    fn frame_data_unit(&mut self, frame_data_unit_request: &FrameDataUnitRequest<'_, Parameters>) -> Result<(), GenerationError<Security>> {
        if !self.matches(&frame_data_unit_request.global_virtual_channel_identifier) {
            return Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint);
        }

        self.type_bd_frame_end = None;

        let (frame_data_unit_start, frame_data_unit_end, transfer_frame_end) = match self.frame_initialization_procedure(frame_data_unit_request) {
            Ok(ranges) => ranges,
            Err(virtual_channel_generation_function_error) => return Err(virtual_channel_generation_function_error),
        };

        let request_to_transfer_frame_data_unit = request_to_transfer_frame_data_unit(frame_data_unit_request, &self.frame_initialization_buffer[frame_data_unit_start..frame_data_unit_end]);

        match self.frame_operation_procedure.operate(&Event::RequestToTransferFrameDataUnit(request_to_transfer_frame_data_unit)) {
            Ok(Some(_)) => {
                self.type_bd_frame_end = Some(transfer_frame_end);

                Ok(())
            },
            Ok(None) => Ok(()),
            Err(frame_operation_procedure_error) => Err(VirtualChannelGenerationFunctionError::FrameOperationProcedureError(frame_operation_procedure_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
    fn maximum_transfer_frame_length(&self) -> usize {
        self.virtual_channel.maximum_transfer_frame_length.min(self.master_channel.maximum_transfer_frame_length).min(self.physical_channel.maximum_transfer_frame_length)
    }

    /// CCSDS 232.0-B-4 - 4.2.1 Communications Link Control Word
    fn communications_link_control_word_report(&self, master_channel_identifier: &MasterChannelIdentifier, communications_link_control_word: &[u8]) -> Result<Option<Option<CommunicationsLinkControlWordReport>>, GenerationError<Security>> {
        let communications_link_control_word = match CommunicationsLinkControlWord::new(communications_link_control_word) {
            Ok(communications_link_control_word) => communications_link_control_word,
            Err(communications_link_control_word_error) => return Err(VirtualChannelGenerationFunctionError::CommunicationsLinkControlWordError(communications_link_control_word_error)),
        };

        let global_virtual_channel_identifier = GlobalVirtualChannelIdentifier { master_channel_identifier: *master_channel_identifier, virtual_channel_identifier: communications_link_control_word.virtual_channel_identification() };

        if !self.matches(&global_virtual_channel_identifier) {
            return Ok(None);
        }

        if communications_link_control_word.communications_operation_procedure_in_effect() != COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1 {
            return Ok(None);
        }

        if communications_link_control_word.validate().is_err() {
            return Ok(Some(None));
        }

        Ok(Some(Some(CommunicationsLinkControlWordReport {
            lockout_flag: communications_link_control_word.lockout_flag(),
            wait_flag: communications_link_control_word.wait_flag(),
            retransmit_flag: communications_link_control_word.retransmit_flag(),
            farm_b_counter: communications_link_control_word.farm_b_counter(),
            report_value: communications_link_control_word.report_value(),
        })))
    }

    /// CCSDS 232.0-B-4 - 4.3.5.2 Frame Initialization Procedure
    fn frame_initialization_procedure(&mut self, frame_data_unit_request: &FrameDataUnitRequest<'_, Parameters>) -> Result<(usize, usize, usize), GenerationError<Security>> {
        let global_virtual_channel_identifier = self.global_virtual_channel_identifier;

        let (global_multiplexer_access_point_identifier, space_data_link_security) = match (self.virtual_channel.presence_of_segment_header, frame_data_unit_request.segment_header) {
            (PresenceOfSegmentHeader::Present { .. }, Some(segment_header)) => {
                let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier, multiplexer_access_point_identifier: segment_header.multiplexer_access_point_identifier };

                let multiplexer_access_point_channel = match self.multiplexer_access_point_channels.iter().find(|multiplexer_access_point_channel| multiplexer_access_point_channel.matches(&global_multiplexer_access_point_identifier)) {
                    Some(multiplexer_access_point_channel) => multiplexer_access_point_channel,
                    None => return Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint),
                };

                if SEGMENT_HEADER_LENGTH + frame_data_unit_request.user_data.len() > multiplexer_access_point_channel.maximum_frame_data_unit_length {
                    return Err(VirtualChannelGenerationFunctionError::FrameDataUnitTooLong);
                }

                (Some(global_multiplexer_access_point_identifier), multiplexer_access_point_channel.space_data_link_security)
            },
            (PresenceOfSegmentHeader::Absent { space_data_link_security, .. }, None) => (None, space_data_link_security),
            _ => return Err(VirtualChannelGenerationFunctionError::InvalidFrameDataUnit),
        };

        let segment_header_length = if frame_data_unit_request.segment_header.is_some() { SEGMENT_HEADER_LENGTH } else { 0 };
        let security_header_length = space_data_link_security.map_or(0, |space_data_link_security| space_data_link_security.length_of_space_data_link_security_header);
        let security_trailer_length = space_data_link_security.and_then(|space_data_link_security| space_data_link_security.length_of_space_data_link_security_trailer).unwrap_or(0);
        let frame_error_control_field_length = if self.physical_channel.presence_of_frame_error_control { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 };

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let segment_header_start = transfer_frame_primary_header_end;
        let segment_header_end = segment_header_start + segment_header_length;
        let security_header_start = segment_header_end;
        let security_header_end = security_header_start + security_header_length;
        let user_data_start = security_header_end;
        let user_data_end = user_data_start + frame_data_unit_request.user_data.len();
        let security_trailer_start = user_data_end;
        let security_trailer_end = security_trailer_start + security_trailer_length;
        let frame_error_control_field_start = security_trailer_end;
        let frame_error_control_field_end = frame_error_control_field_start + frame_error_control_field_length;
        let transfer_frame_start = transfer_frame_primary_header_start;
        let transfer_frame_end = frame_error_control_field_end;

        if transfer_frame_end > self.maximum_transfer_frame_length() || transfer_frame_end > self.frame_initialization_buffer.len() {
            return Err(VirtualChannelGenerationFunctionError::FrameDataUnitTooLong);
        }

        let transfer_frame_type = match frame_data_unit_request.service_type {
            ServiceType::SequenceControlled => TransferFrameType::TypeAD,
            ServiceType::Expedited => TransferFrameType::TypeBD,
        };

        self.frame_initialization_buffer[transfer_frame_start..transfer_frame_end].fill(0);

        if let Err(virtual_channel_generation_function_error) = write_transfer_frame_primary_header(&mut self.frame_initialization_buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end], &global_virtual_channel_identifier, transfer_frame_type, transfer_frame_end, 0) {
            return Err(virtual_channel_generation_function_error);
        }

        if let Some(segment_header_parameters) = frame_data_unit_request.segment_header {
            let mut segment_header = match SegmentHeaderMut::new(&mut self.frame_initialization_buffer[segment_header_start..segment_header_end]) {
                Ok(segment_header) => segment_header,
                Err(segment_header_error) => return Err(VirtualChannelGenerationFunctionError::SegmentHeaderError(segment_header_error)),
            };

            segment_header.set_sequence_flags(segment_header_parameters.sequence_flags);

            if let Err(segment_header_error) = segment_header.set_multiplexer_access_point_identifier(segment_header_parameters.multiplexer_access_point_identifier) {
                return Err(VirtualChannelGenerationFunctionError::SegmentHeaderError(segment_header_error));
            }
        }

        self.frame_initialization_buffer[user_data_start..user_data_end].copy_from_slice(frame_data_unit_request.user_data);

        if space_data_link_security.is_some() {
            let secured_start = transfer_frame_start;
            let secured_end = frame_error_control_field_start;

            let secured_length = match self.space_data_link_security.apply_security(&mut self.frame_initialization_buffer[secured_start..secured_end], security_header_start, user_data_end, &global_virtual_channel_identifier, global_multiplexer_access_point_identifier.as_ref()) {
                Ok(secured) => secured.len(),
                Err(apply_security_error) => return Err(VirtualChannelGenerationFunctionError::ApplySecurityError(apply_security_error)),
            };

            if secured_length != security_trailer_end - security_header_start {
                return Err(VirtualChannelGenerationFunctionError::SpaceDataLinkSecurityLengthMismatch);
            }
        }

        Ok((segment_header_start, security_trailer_end, transfer_frame_end))
    }
}

/// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TransferFrameLocation {
    FrameInitializationBuffer,
    TransferFrameBuffer,
}

/// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct GeneratedTransferFrame {
    transfer_frame_location: TransferFrameLocation,
    transfer_frame_end: usize,
    pub(crate) transfer_frame_type: TransferFrameType,
    pub(crate) repetitions: Option<u32>,
}

/// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
pub(crate) enum GeneratedOutput<Parameters: TcSpaceDataLinkProtocolParameters> {
    CommunicationsOperationProcedureNotification(CommunicationsOperationProcedureNotification<Parameters>),
    TransferFrame(GeneratedTransferFrame),
}

/// CCSDS 232.0-B-4 - 4.3.5.4 The Frame Finalization Procedure
fn frame_finalization_procedure<Parameters: TcSpaceDataLinkProtocolParameters, ApplySecurityError>(transfer_frame_buffer: &mut [u8], maximum_transfer_frame_length: usize, presence_of_frame_error_control: bool, transmit_request_for_frame: &TransmitRequestForFrame<'_, TcCommunicationsOperationProcedureParameters<Parameters>>, transfer_frame_type: TransferFrameType) -> Result<usize, VirtualChannelGenerationFunctionError<ApplySecurityError>> {
    let control_command = match transmit_request_for_frame.transfer_frame_data_field {
        TransferFrameDataField::ControlCommand(control_command) => Some(ControlCommand::from(control_command)),
        TransferFrameDataField::FrameDataUnit(_) => None,
    };

    let transfer_frame_data_field_length = match (transmit_request_for_frame.transfer_frame_data_field, control_command) {
        (_, Some(control_command)) => control_command.length(),
        (TransferFrameDataField::FrameDataUnit(frame_data_unit), None) => frame_data_unit.len(),
        (TransferFrameDataField::ControlCommand(_), None) => 0,
    };

    let frame_error_control_field_length = if presence_of_frame_error_control { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 };

    let transfer_frame_primary_header_start = 0usize;
    let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
    let transfer_frame_data_field_start = transfer_frame_primary_header_end;
    let transfer_frame_data_field_end = transfer_frame_data_field_start + transfer_frame_data_field_length;
    let frame_error_control_field_start = transfer_frame_data_field_end;
    let frame_error_control_field_end = frame_error_control_field_start + frame_error_control_field_length;
    let transfer_frame_start = transfer_frame_primary_header_start;
    let transfer_frame_end = frame_error_control_field_end;

    if transfer_frame_end > maximum_transfer_frame_length || transfer_frame_end > transfer_frame_buffer.len() {
        return Err(VirtualChannelGenerationFunctionError::FrameDataUnitTooLong);
    }

    transfer_frame_buffer[transfer_frame_start..transfer_frame_end].fill(0);

    if let Err(virtual_channel_generation_function_error) = write_transfer_frame_primary_header(&mut transfer_frame_buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end], &transmit_request_for_frame.global_virtual_channel_identifier, transfer_frame_type, transfer_frame_end, transmit_request_for_frame.frame_sequence_number) {
        return Err(virtual_channel_generation_function_error);
    }

    match (transmit_request_for_frame.transfer_frame_data_field, control_command) {
        (_, Some(control_command)) => {
            if let Err(control_command_error) = control_command.encode(&mut transfer_frame_buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
                return Err(VirtualChannelGenerationFunctionError::ControlCommandError(control_command_error));
            }
        },
        (TransferFrameDataField::FrameDataUnit(frame_data_unit), None) => transfer_frame_buffer[transfer_frame_data_field_start..transfer_frame_data_field_end].copy_from_slice(frame_data_unit),
        (TransferFrameDataField::ControlCommand(_), None) => {},
    }

    Ok(transfer_frame_end)
}

/// CCSDS 232.0-B-4 - 3.9 COP Management Service
fn communications_operation_procedure_notification<Parameters: TcSpaceDataLinkProtocolParameters>(higher_procedures_notification: &HigherProceduresNotification<TcCommunicationsOperationProcedureParameters<Parameters>>) -> Option<CommunicationsOperationProcedureNotification<Parameters>> {
    match higher_procedures_notification {
        HigherProceduresNotification::DirectiveNotification(directive_notification) => match directive_notification.request_identifier {
            RequestIdentifier::DirectiveIdentifier(directive_identifier) => Some(CommunicationsOperationProcedureNotification::DirectiveNotifyIndication(DirectiveNotifyIndication { global_virtual_channel_identifier: directive_notification.global_virtual_channel_identifier, directive_identifier, notification_type: directive_notification.notification_type })),
            RequestIdentifier::FrameDataUnit { .. } => None,
        },
        HigherProceduresNotification::AsynchronousNotification(asynchronous_notification) => Some(CommunicationsOperationProcedureNotification::AsyncNotifyIndication(AsyncNotifyIndication { global_virtual_channel_identifier: asynchronous_notification.global_virtual_channel_identifier, notification_type: asynchronous_notification.notification_type })),
        HigherProceduresNotification::TransferNotification(transfer_notification) => match transfer_notification.request_identifier {
            RequestIdentifier::FrameDataUnit { multiplexer_access_point_identifier, service_data_unit_identifier, service_type } => Some(CommunicationsOperationProcedureNotification::FrameDataUnitNotifyIndication(FrameDataUnitNotifyIndication { global_virtual_channel_identifier: transfer_notification.global_virtual_channel_identifier, multiplexer_access_point_identifier, service_data_unit_identifier, service_type, notification_type: transfer_notification.notification_type })),
            RequestIdentifier::DirectiveIdentifier(_) => None,
        },
    }
}

/// CCSDS 232.1-B-2 - 3.2.2 Request to Transfer FDU
fn request_to_transfer_frame_data_unit<'a, Parameters: TcSpaceDataLinkProtocolParameters>(frame_data_unit_request: &FrameDataUnitRequest<'_, Parameters>, frame_data_unit: &'a [u8]) -> RequestToTransferFrameDataUnit<'a, TcCommunicationsOperationProcedureParameters<Parameters>> {
    let request_identifier = RequestIdentifier::FrameDataUnit {
        multiplexer_access_point_identifier: frame_data_unit_request.segment_header.map(|segment_header| segment_header.multiplexer_access_point_identifier),
        service_data_unit_identifier: frame_data_unit_request.service_data_unit_identifier,
        service_type: frame_data_unit_request.service_type,
    };

    let service_type = match frame_data_unit_request.service_type {
        ServiceType::SequenceControlled => ccsds_cop1_rs::service::ServiceType::SequenceControlledService,
        ServiceType::Expedited => ccsds_cop1_rs::service::ServiceType::ExpeditedService,
    };

    RequestToTransferFrameDataUnit::new(request_identifier, frame_data_unit_request.global_virtual_channel_identifier, frame_data_unit, service_type)
}

/// CCSDS 232.1-B-2 - 3.2.2 Directive Request
fn frame_operation_procedure_directive_request<Parameters: TcSpaceDataLinkProtocolParameters>(directive_request: &DirectiveRequest<Parameters>) -> ccsds_cop1_rs::service::directive_request::DirectiveRequest<TcCommunicationsOperationProcedureParameters<Parameters>> {
    ccsds_cop1_rs::service::directive_request::DirectiveRequest::new(RequestIdentifier::DirectiveIdentifier(directive_request.directive_identifier), directive_request.global_virtual_channel_identifier, directive_request.directive_type)
}

/// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
fn write_transfer_frame_primary_header<ApplySecurityError>(transfer_frame_primary_header: &mut [u8], global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, transfer_frame_type: TransferFrameType, transfer_frame_length: usize, frame_sequence_number: u8) -> Result<(), VirtualChannelGenerationFunctionError<ApplySecurityError>> {
    let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(transfer_frame_primary_header) {
        Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
        Err(transfer_frame_primary_header_error) => return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
    };

    transfer_frame_primary_header.set_transfer_frame_type(transfer_frame_type);
    transfer_frame_primary_header.set_frame_sequence_number(frame_sequence_number);

    if let Err(transfer_frame_primary_header_error) = transfer_frame_primary_header.set_spacecraft_identifier(global_virtual_channel_identifier.master_channel_identifier.spacecraft_identifier) {
        return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
    }

    if let Err(transfer_frame_primary_header_error) = transfer_frame_primary_header.set_virtual_channel_identifier(global_virtual_channel_identifier.virtual_channel_identifier) {
        return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
    }

    let frame_length = transfer_frame_length.saturating_sub(1);

    let frame_length = match u16::try_from(frame_length) {
        Ok(frame_length) => frame_length,
        Err(_) => return Err(VirtualChannelGenerationFunctionError::FrameDataUnitTooLong),
    };

    if let Err(transfer_frame_primary_header_error) = transfer_frame_primary_header.set_frame_length(frame_length) {
        return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
    }

    Ok(())
}

#[cfg(test)]
mod test {
    use core::fmt::Debug;

    use ccsds_cop1_rs::function::frame_operation_procedure::State;
    use ccsds_cop1_rs::service::asynchronous_notification::ReasonCode;
    use ccsds_cop1_rs::service::directive_notification::NotificationType as DirectiveNotificationType;
    use ccsds_cop1_rs::service::directive_request::DirectiveType;
    use ccsds_cop1_rs::service::response::ResponseType;
    use ccsds_cop1_rs::service::transfer_notification::NotificationType as TransferNotificationType;

    use crate::function::ApplySecurity;
    use crate::function::FrameDataUnitRequest;
    use crate::function::SegmentHeaderParameters;
    use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
    use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
    use crate::function::managed_parameters::PresenceOfSegmentHeader;
    use crate::function::managed_parameters::VirtualChannelDataFieldContent;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::multiplexer_access_point_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::test::SPACE_DATA_LINK_SECURITY;
    use crate::function::test::TOY_KEY;
    use crate::function::test::TOY_SECURITY_HEADER;
    use crate::function::test::TRANSFER_FRAME_BUFFER_LENGTH;
    use crate::function::test::TestFrameOperationProcedure;
    use crate::function::test::TestTimer;
    use crate::function::test::ToySecurity;
    use crate::function::test::frame_operation_procedure_fixture;
    use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
    use crate::function::virtual_channel_generation_function::FrameDataUnitNotifyIndication;
    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionInput;
    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionOutput;
    use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
    use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH;
    use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1;
    use crate::protocol_data_unit::communications_link_control_word::communications_link_control_word_mut::CommunicationsLinkControlWordMut;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;
    use crate::service::ServiceType;
    use crate::service::communications_operation_procedure_management_service::async_notify_indication::AsyncNotifyIndication;
    use crate::service::communications_operation_procedure_management_service::directive_notify_indication::DirectiveNotifyIndication;
    use crate::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;

    const CAPTURED_LENGTH: usize = 64;
    const GENERATED_COUNT: usize = 8;
    const SERVICE_DATA_UNIT_IDENTIFIER: u32 = 7;
    const DIRECTIVE_IDENTIFIER: u32 = 9;

    type TestVirtualChannelGenerationFunction<'c, 'b, 'q, 's> = VirtualChannelGenerationFunction<'c, 'b, 'q, 's, TestParameters, TestTimer, ToySecurity>;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Generated {
        Notification(CommunicationsOperationProcedureNotification<TestParameters>),
        TransferFrame { transfer_frame: [u8; CAPTURED_LENGTH], length: usize, transfer_frame_type: TransferFrameType, repetitions: Option<u32> },
    }

    fn virtual_channel_access() -> PresenceOfSegmentHeader<'static> {
        PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit, space_data_link_security: None }
    }

    fn segmented() -> PresenceOfSegmentHeader<'static> {
        PresenceOfSegmentHeader::Present { valid_multiplexer_access_point_identifiers: &VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS }
    }

    fn multiplexer_access_point_channels() -> [MultiplexerAccessPointChannelManagedParameters<'static>; 2] {
        [
            multiplexer_access_point_channel(5, MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 25, None),
            multiplexer_access_point_channel(6, MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 25, Some(SPACE_DATA_LINK_SECURITY)),
        ]
    }

    fn virtual_channel_generation<'c, 'b, 'q, 's>(virtual_channel: VirtualChannelManagedParameters<'c>, multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>], frame_operation_procedure: TestFrameOperationProcedure<'q, 's>, buffer: &'b mut [u8]) -> TestVirtualChannelGenerationFunction<'c, 'b, 'q, 's> {
        match VirtualChannelGenerationFunction::new(physical_channel(true), master_channel(), virtual_channel, multiplexer_access_point_channels, frame_operation_procedure, ToySecurity, buffer) {
            Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
            Err(virtual_channel_generation_function_error) => panic!("{virtual_channel_generation_function_error:?}"),
        }
    }

    fn virtual_channel_access_request(virtual_channel_identifier: u8, data: &[u8], service_type: ServiceType) -> VirtualChannelAccessRequest<&'_ [u8], TestParameters> {
        VirtualChannelAccessRequest {
            virtual_channel_access_service_data_unit: data,
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier),
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            service_type,
        }
    }

    fn frame_data_unit_request(virtual_channel_identifier: u8, multiplexer_access_point_identifier: Option<u8>, user_data: &[u8]) -> FrameDataUnitRequest<'_, TestParameters> {
        FrameDataUnitRequest {
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier),
            segment_header: multiplexer_access_point_identifier.map(|multiplexer_access_point_identifier| SegmentHeaderParameters { sequence_flags: SequenceFlags::NoSegmentation, multiplexer_access_point_identifier }),
            user_data,
            service_type: ServiceType::Expedited,
            service_data_unit_identifier: Some(SERVICE_DATA_UNIT_IDENTIFIER),
        }
    }

    fn communications_link_control_word(virtual_channel_identifier: u8, communications_operation_procedure_in_effect: u8, report_value: u8) -> [u8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH] {
        let mut buffer = [0u8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH];

        let mut communications_link_control_word = match CommunicationsLinkControlWordMut::new(&mut buffer) {
            Ok(communications_link_control_word) => communications_link_control_word,
            Err(communications_link_control_word_error) => panic!("{communications_link_control_word_error:?}"),
        };

        assert_eq!(communications_link_control_word.set_communications_operation_procedure_in_effect(communications_operation_procedure_in_effect), Ok(()));
        assert_eq!(communications_link_control_word.set_virtual_channel_identification(virtual_channel_identifier), Ok(()));
        communications_link_control_word.set_report_value(report_value);
        buffer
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
                Ok(Some(VirtualChannelGenerationFunctionOutput::TransferFrame { transfer_frame, transfer_frame_type, repetitions })) => {
                    let mut captured = [0u8; CAPTURED_LENGTH];
                    let captured_start = 0usize;
                    let captured_end = transfer_frame.len();

                    captured[captured_start..captured_end].copy_from_slice(transfer_frame);

                    Generated::TransferFrame { transfer_frame: captured, length: captured_end, transfer_frame_type, repetitions }
                },
                Ok(None) => break,
                Err(virtual_channel_generation_function_error) => panic!("{virtual_channel_generation_function_error:?}"),
            };

            generated[count] = Some(output);
            count += 1;
        }

        generated
    }

    fn transfer_frames(generated: &[Option<Generated>; GENERATED_COUNT]) -> impl Iterator<Item = (&[u8], TransferFrameType, Option<u32>)> {
        generated.iter().flatten().filter_map(|generated| match generated {
            Generated::TransferFrame { transfer_frame, length, transfer_frame_type, repetitions } => {
                let transfer_frame_start = 0usize;
                let transfer_frame_end = *length;

                Some((&transfer_frame[transfer_frame_start..transfer_frame_end], *transfer_frame_type, *repetitions))
            },
            Generated::Notification(_) => None,
        })
    }

    fn contains_notification(generated: &[Option<Generated>; GENERATED_COUNT], communications_operation_procedure_notification: CommunicationsOperationProcedureNotification<TestParameters>) -> bool {
        generated.contains(&Some(Generated::Notification(communications_operation_procedure_notification)))
    }

    fn transfer_notification(virtual_channel_identifier: u8, multiplexer_access_point_identifier: Option<u8>, service_type: ServiceType, notification_type: TransferNotificationType) -> CommunicationsOperationProcedureNotification<TestParameters> {
        CommunicationsOperationProcedureNotification::FrameDataUnitNotifyIndication(FrameDataUnitNotifyIndication {
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier),
            multiplexer_access_point_identifier,
            service_data_unit_identifier: Some(SERVICE_DATA_UNIT_IDENTIFIER),
            service_type,
            notification_type,
        })
    }

    fn alert(virtual_channel_identifier: u8, reason_code: ReasonCode) -> CommunicationsOperationProcedureNotification<TestParameters> {
        CommunicationsOperationProcedureNotification::AsyncNotifyIndication(AsyncNotifyIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier), notification_type: ccsds_cop1_rs::service::asynchronous_notification::NotificationType::Alert(reason_code) })
    }

    fn assert_transfer_frame(transfer_frame: &[u8], transfer_frame_type: TransferFrameType, virtual_channel_identifier: u8, frame_sequence_number: u8, transfer_frame_data_field: &[u8]) {
        let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(tc_transfer_frame_error) => panic!("{tc_transfer_frame_error:?}"),
        };

        assert_eq!(tc_transfer_frame.validate(), Ok(()));
        assert_eq!(tc_transfer_frame.transfer_frame_primary_header().transfer_frame_type(), Ok(transfer_frame_type));
        assert_eq!(tc_transfer_frame.transfer_frame_primary_header().spacecraft_identifier(), SPACECRAFT_IDENTIFIER);
        assert_eq!(tc_transfer_frame.transfer_frame_primary_header().virtual_channel_identifier(), virtual_channel_identifier);
        assert_eq!(tc_transfer_frame.transfer_frame_primary_header().frame_sequence_number(), frame_sequence_number);
        assert_eq!(tc_transfer_frame.transfer_frame_data_field().buffer(), transfer_frame_data_field);
    }

    #[test]
    fn validates_managed_parameters() {
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut buffer = [0u8; TRANSFER_FRAME_BUFFER_LENGTH];
        let mut short_buffer = [0u8; TRANSFER_FRAME_BUFFER_LENGTH - 1];

        frame_operation_procedure_fixture!(other_frame_operation_procedure, 2, State::Active);

        assert_eq!(VirtualChannelGenerationFunction::new(physical_channel(true), master_channel(), virtual_channel(1, virtual_channel_access()), &[], other_frame_operation_procedure, ToySecurity, &mut buffer).err(), Some(VirtualChannelGenerationFunctionError::InvalidFrameOperationProcedure));

        frame_operation_procedure_fixture!(short_frame_operation_procedure, 1, State::Active);

        assert_eq!(VirtualChannelGenerationFunction::new(physical_channel(true), master_channel(), virtual_channel(1, virtual_channel_access()), &[], short_frame_operation_procedure, ToySecurity, &mut short_buffer).err(), Some(VirtualChannelGenerationFunctionError::TransferFrameBufferTooSmall));

        frame_operation_procedure_fixture!(unmanaged_frame_operation_procedure, 5, State::Active);

        assert_eq!(VirtualChannelGenerationFunction::new(physical_channel(true), master_channel(), virtual_channel(5, virtual_channel_access()), &[], unmanaged_frame_operation_procedure, ToySecurity, &mut buffer).err(), Some(VirtualChannelGenerationFunctionError::UnmanagedVirtualChannel));

        frame_operation_procedure_fixture!(multiplexer_access_point_frame_operation_procedure, 2, State::Active);

        assert_eq!(VirtualChannelGenerationFunction::new(physical_channel(true), master_channel(), virtual_channel(2, segmented()), &multiplexer_access_point_channels, multiplexer_access_point_frame_operation_procedure, ToySecurity, &mut buffer).err(), Some(VirtualChannelGenerationFunctionError::UnmanagedMultiplexerAccessPointChannel));

        frame_operation_procedure_fixture!(frame_operation_procedure, 1, State::Active);

        let virtual_channel_generation_function = virtual_channel_generation(virtual_channel(1, segmented()), &multiplexer_access_point_channels, frame_operation_procedure, &mut buffer);

        assert!(virtual_channel_generation_function.matches(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1)));
        assert!(!virtual_channel_generation_function.matches(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2)));
        assert_eq!(virtual_channel_generation_function.global_virtual_channel_identifier(), global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1));
    }

    #[test]
    fn generates_type_ad_transfer_frames() {
        let mut buffer = [0u8; TRANSFER_FRAME_BUFFER_LENGTH];
        let data = [1u8, 2, 3];
        let virtual_channel_access_request = virtual_channel_access_request(4, &data, ServiceType::SequenceControlled);

        frame_operation_procedure_fixture!(frame_operation_procedure, 4, State::Active);

        let mut virtual_channel_generation_function = virtual_channel_generation(virtual_channel(4, virtual_channel_access()), &[], frame_operation_procedure, &mut buffer);

        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::VirtualChannelAccessRequest(virtual_channel_access_request)), Ok(()));

        let generated = drain(&mut virtual_channel_generation_function);
        let mut transfer_frames = transfer_frames(&generated);

        match transfer_frames.next() {
            Some((transfer_frame, transfer_frame_type, repetitions)) => {
                assert_eq!(transfer_frame_type, TransferFrameType::TypeAD);
                assert_eq!(repetitions, Some(2));
                assert_transfer_frame(transfer_frame, TransferFrameType::TypeAD, 4, 0, &data);
            },
            None => panic!("no transfer frame"),
        }

        assert_eq!(transfer_frames.next(), None);
        assert!(contains_notification(&generated, transfer_notification(4, None, ServiceType::SequenceControlled, TransferNotificationType::AcceptResponseToRequestToTransferFrameDataUnit)));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::Response(ResponseType::AdAccept)), Ok(()));

        drain(&mut virtual_channel_generation_function);

        let communications_link_control_word = communications_link_control_word(4, COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1, 1);

        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::CommunicationsLinkControlWord { master_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4).master_channel_identifier, communications_link_control_word: &communications_link_control_word }), Ok(()));
        assert!(contains_notification(&drain(&mut virtual_channel_generation_function), transfer_notification(4, None, ServiceType::SequenceControlled, TransferNotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit)));
    }

    #[test]
    fn generates_type_bd_transfer_frames() {
        let mut buffer = [0u8; TRANSFER_FRAME_BUFFER_LENGTH];
        let data = [4u8, 5];
        let virtual_channel_access_request = virtual_channel_access_request(4, &data, ServiceType::Expedited);

        frame_operation_procedure_fixture!(frame_operation_procedure, 4, State::Initial);

        let mut virtual_channel_generation_function = virtual_channel_generation(virtual_channel(4, virtual_channel_access()), &[], frame_operation_procedure, &mut buffer);

        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::VirtualChannelAccessRequest(virtual_channel_access_request)), Ok(()));

        let generated = drain(&mut virtual_channel_generation_function);
        let mut transfer_frames = transfer_frames(&generated);

        match transfer_frames.next() {
            Some((transfer_frame, transfer_frame_type, repetitions)) => {
                assert_eq!(transfer_frame_type, TransferFrameType::TypeBD);
                assert_eq!(repetitions, None);
                assert_transfer_frame(transfer_frame, TransferFrameType::TypeBD, 4, 0, &data);
            },
            None => panic!("no transfer frame"),
        }

        assert_eq!(transfer_frames.next(), None);
        assert!(contains_notification(&generated, transfer_notification(4, None, ServiceType::Expedited, TransferNotificationType::AcceptResponseToRequestToTransferFrameDataUnit)));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::Response(ResponseType::BdAccept)), Ok(()));
    }

    #[test]
    fn generates_type_bc_transfer_frames() {
        let mut buffer = [0u8; TRANSFER_FRAME_BUFFER_LENGTH];
        let global_virtual_channel_identifier = global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4);
        let directive_request = DirectiveRequest { global_virtual_channel_identifier, directive_identifier: DIRECTIVE_IDENTIFIER, directive_type: DirectiveType::InitiateAdServiceWithUnlock };

        frame_operation_procedure_fixture!(frame_operation_procedure, 4, State::Initial);

        let mut virtual_channel_generation_function = virtual_channel_generation(virtual_channel(4, virtual_channel_access()), &[], frame_operation_procedure, &mut buffer);

        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::DirectiveRequest(directive_request)), Ok(()));

        let generated = drain(&mut virtual_channel_generation_function);
        let mut transfer_frames = transfer_frames(&generated);

        match transfer_frames.next() {
            Some((transfer_frame, transfer_frame_type, repetitions)) => {
                assert_eq!(transfer_frame_type, TransferFrameType::TypeBC);
                assert_eq!(repetitions, Some(3));
                assert_transfer_frame(transfer_frame, TransferFrameType::TypeBC, 4, 0, &[0x00]);
            },
            None => panic!("no transfer frame"),
        }

        assert!(contains_notification(&generated, CommunicationsOperationProcedureNotification::DirectiveNotifyIndication(DirectiveNotifyIndication { global_virtual_channel_identifier, directive_identifier: DIRECTIVE_IDENTIFIER, notification_type: DirectiveNotificationType::AcceptResponseToDirective })));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::Response(ResponseType::BcAccept)), Ok(()));

        drain(&mut virtual_channel_generation_function);

        let communications_link_control_word = communications_link_control_word(4, COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1, 0);

        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::CommunicationsLinkControlWord { master_channel_identifier: global_virtual_channel_identifier.master_channel_identifier, communications_link_control_word: &communications_link_control_word }), Ok(()));
        assert!(contains_notification(&drain(&mut virtual_channel_generation_function), CommunicationsOperationProcedureNotification::DirectiveNotifyIndication(DirectiveNotifyIndication { global_virtual_channel_identifier, directive_identifier: DIRECTIVE_IDENTIFIER, notification_type: DirectiveNotificationType::PositiveConfirmResponseToDirective })));
        assert_eq!(virtual_channel_generation_function.frame_operation_procedure.state, State::Active);
    }

    #[test]
    fn generates_segment_header_and_applies_security() {
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut buffer = [0u8; TRANSFER_FRAME_BUFFER_LENGTH];
        let data = [1u8, 2];

        frame_operation_procedure_fixture!(frame_operation_procedure, 1, State::Initial);

        let mut virtual_channel_generation_function = virtual_channel_generation(virtual_channel(1, segmented()), &multiplexer_access_point_channels, frame_operation_procedure, &mut buffer);

        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::FrameDataUnitRequest(frame_data_unit_request(1, Some(5), &data))), Ok(()));

        let generated = drain(&mut virtual_channel_generation_function);

        match transfer_frames(&generated).next() {
            Some((transfer_frame, _, _)) => assert_transfer_frame(transfer_frame, TransferFrameType::TypeBD, 1, 0, &[0b1100_0101, 1, 2]),
            None => panic!("no transfer frame"),
        }

        assert!(contains_notification(&generated, transfer_notification(1, Some(5), ServiceType::Expedited, TransferNotificationType::AcceptResponseToRequestToTransferFrameDataUnit)));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::Response(ResponseType::BdAccept)), Ok(()));

        drain(&mut virtual_channel_generation_function);

        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::FrameDataUnitRequest(frame_data_unit_request(1, Some(6), &data))), Ok(()));

        match transfer_frames(&drain(&mut virtual_channel_generation_function)).next() {
            Some((transfer_frame, _, _)) => assert_transfer_frame(transfer_frame, TransferFrameType::TypeBD, 1, 0, &[0b1100_0110, TOY_SECURITY_HEADER[0], TOY_SECURITY_HEADER[1], 1 ^ TOY_KEY, 2 ^ TOY_KEY]),
            None => panic!("no transfer frame"),
        }
    }

    #[test]
    fn rejects_invalid_inputs() {
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut buffer = [0u8; TRANSFER_FRAME_BUFFER_LENGTH];
        let data = [1u8, 2];
        let long_data = [0u8; 25];
        let virtual_channel_access_request = virtual_channel_access_request(1, &data, ServiceType::Expedited);
        let directive_request = DirectiveRequest { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), directive_identifier: DIRECTIVE_IDENTIFIER, directive_type: DirectiveType::TerminateAdService };

        frame_operation_procedure_fixture!(frame_operation_procedure, 1, State::Active);

        let mut virtual_channel_generation_function = virtual_channel_generation(virtual_channel(1, segmented()), &multiplexer_access_point_channels, frame_operation_procedure, &mut buffer);

        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::VirtualChannelAccessRequest(virtual_channel_access_request)), Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::FrameDataUnitRequest(frame_data_unit_request(2, Some(5), &data))), Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::FrameDataUnitRequest(frame_data_unit_request(1, None, &data))), Err(VirtualChannelGenerationFunctionError::InvalidFrameDataUnit));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::FrameDataUnitRequest(frame_data_unit_request(1, Some(7), &data))), Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::FrameDataUnitRequest(frame_data_unit_request(1, Some(5), &long_data))), Err(VirtualChannelGenerationFunctionError::FrameDataUnitTooLong));
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::DirectiveRequest(directive_request)), Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint));
        assert!(matches!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::CommunicationsLinkControlWord { master_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1).master_channel_identifier, communications_link_control_word: &[0u8; 3] }), Err(VirtualChannelGenerationFunctionError::CommunicationsLinkControlWordError(_))));
        assert_eq!(drain(&mut virtual_channel_generation_function), [None; GENERATED_COUNT]);
    }

    #[test]
    fn handles_communications_link_control_words() {
        let mut buffer = [0u8; TRANSFER_FRAME_BUFFER_LENGTH];
        let master_channel_identifier = global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4).master_channel_identifier;
        let other_virtual_channel = communications_link_control_word(3, COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1, 0);
        let other_communications_operation_procedure = communications_link_control_word(4, 0, 0);
        let mut invalid = communications_link_control_word(4, COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1, 0);

        invalid[1] |= 0b0000_0001;

        frame_operation_procedure_fixture!(frame_operation_procedure, 4, State::Active);

        let mut virtual_channel_generation_function = virtual_channel_generation(virtual_channel(4, virtual_channel_access()), &[], frame_operation_procedure, &mut buffer);

        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::CommunicationsLinkControlWord { master_channel_identifier, communications_link_control_word: &other_virtual_channel }), Ok(()));
        assert_eq!(drain(&mut virtual_channel_generation_function), [None; GENERATED_COUNT]);
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::CommunicationsLinkControlWord { master_channel_identifier, communications_link_control_word: &other_communications_operation_procedure }), Ok(()));
        assert_eq!(drain(&mut virtual_channel_generation_function), [None; GENERATED_COUNT]);
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::CommunicationsLinkControlWord { master_channel_identifier, communications_link_control_word: &invalid }), Ok(()));
        assert!(contains_notification(&drain(&mut virtual_channel_generation_function), alert(4, ReasonCode::CommunicationsLinkControlWord)));
    }

    #[test]
    fn retransmits_on_timer_expiration() {
        let mut buffer = [0u8; TRANSFER_FRAME_BUFFER_LENGTH];
        let data = [1u8, 2, 3];
        let virtual_channel_access_request = virtual_channel_access_request(4, &data, ServiceType::SequenceControlled);

        frame_operation_procedure_fixture!(frame_operation_procedure, 4, State::Active);

        let mut virtual_channel_generation_function = virtual_channel_generation(virtual_channel(4, virtual_channel_access()), &[], frame_operation_procedure, &mut buffer);

        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::VirtualChannelAccessRequest(virtual_channel_access_request)), Ok(()));

        drain(&mut virtual_channel_generation_function);

        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::Response(ResponseType::AdAccept)), Ok(()));

        drain(&mut virtual_channel_generation_function);

        assert!(virtual_channel_generation_function.frame_operation_procedure.timer.running);
        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::TimerExpired), Ok(()));

        match transfer_frames(&drain(&mut virtual_channel_generation_function)).next() {
            Some((transfer_frame, _, _)) => assert_transfer_frame(transfer_frame, TransferFrameType::TypeAD, 4, 0, &data),
            None => panic!("no transfer frame"),
        }
    }

    #[test]
    fn alerts_on_lower_layer_rejection() {
        let mut buffer = [0u8; TRANSFER_FRAME_BUFFER_LENGTH];
        let data = [1u8, 2, 3];
        let virtual_channel_access_request = virtual_channel_access_request(4, &data, ServiceType::SequenceControlled);

        frame_operation_procedure_fixture!(frame_operation_procedure, 4, State::Active);

        let mut virtual_channel_generation_function = virtual_channel_generation(virtual_channel(4, virtual_channel_access()), &[], frame_operation_procedure, &mut buffer);

        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::VirtualChannelAccessRequest(virtual_channel_access_request)), Ok(()));

        drain(&mut virtual_channel_generation_function);

        assert_eq!(virtual_channel_generation_function.generate(&VirtualChannelGenerationFunctionInput::Response(ResponseType::AdReject)), Ok(()));
        assert!(contains_notification(&drain(&mut virtual_channel_generation_function), alert(4, ReasonCode::LowerLayerInterface)));
    }
}
