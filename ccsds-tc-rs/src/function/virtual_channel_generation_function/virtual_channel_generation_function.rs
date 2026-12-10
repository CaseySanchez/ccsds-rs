use core::marker::PhantomData;

use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::ApplySecurity;
use crate::function::ChannelCodingRequest;
use crate::function::FrameOperationProcedure;
use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
use crate::function::managed_parameters::PresenceOfSegmentHeader;
use crate::function::managed_parameters::SpaceDataLinkSecurityManagedParameters;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommand;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SEGMENT_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::segment_header_mut::SegmentHeaderMut;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::ServiceType;
use crate::service::TcSpaceDataLinkProtocolParameters;
use crate::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;
use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;

pub use crate::function::virtual_channel_generation_function::FrameDataUnitRequest;
pub use crate::function::virtual_channel_generation_function::SegmentHeaderParameters;
pub use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;

type GenerationError<FrameOperation, Parameters, Security, SenderError> = VirtualChannelGenerationFunctionError<<FrameOperation as FrameOperationProcedure<Parameters>>::Error, <Security as ApplySecurity>::Error, SenderError>;

/// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
pub struct VirtualChannelGenerationFunction<'c, 'b, Parameters, FrameOperation, Security> {
    pub master_channels: &'c [MasterChannelManagedParameters<'c>],
    pub virtual_channels: &'c [VirtualChannelManagedParameters<'c>],
    pub multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>],
    pub all_frames_generation: AllFramesGenerationFunction<'c>,
    pub frame_operation_procedure: FrameOperation,
    pub space_data_link_security: Security,
    transfer_frame_buffer: &'b mut [u8],
    parameters: PhantomData<Parameters>,
}

impl<'c, 'b, Parameters, FrameOperation, Security> VirtualChannelGenerationFunction<'c, 'b, Parameters, FrameOperation, Security>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    FrameOperation: FrameOperationProcedure<Parameters>,
    Security: ApplySecurity,
{
    /// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
    pub fn new<SenderError>(all_frames_generation: AllFramesGenerationFunction<'c>, master_channels: &'c [MasterChannelManagedParameters<'c>], virtual_channels: &'c [VirtualChannelManagedParameters<'c>], multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>], frame_operation_procedure: FrameOperation, space_data_link_security: Security, transfer_frame_buffer: &'b mut [u8]) -> Result<Self, GenerationError<FrameOperation, Parameters, Security, SenderError>> {
        if let Err(virtual_channel_generation_function_error) = validate_channels(&all_frames_generation, master_channels, virtual_channels, multiplexer_access_point_channels) {
            return Err(virtual_channel_generation_function_error);
        }

        if transfer_frame_buffer.len() < all_frames_generation.physical_channel.maximum_transfer_frame_length {
            return Err(VirtualChannelGenerationFunctionError::TransferFrameBufferTooSmall);
        }

        Ok(Self {
            master_channels,
            virtual_channels,
            multiplexer_access_point_channels,
            all_frames_generation,
            frame_operation_procedure,
            space_data_link_security,
            transfer_frame_buffer,
            parameters: PhantomData,
        })
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn virtual_channel(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Option<&'c VirtualChannelManagedParameters<'c>> {
        let virtual_channels = self.virtual_channels;

        if global_virtual_channel_identifier.master_channel_identifier.transfer_frame_version_number != self.all_frames_generation.physical_channel.transfer_frame_version_number {
            return None;
        }

        virtual_channels.iter().find(|virtual_channel| virtual_channel.matches(global_virtual_channel_identifier))
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn multiplexer_access_point_channel(&self, global_multiplexer_access_point_identifier: &GlobalMultiplexerAccessPointIdentifier) -> Option<&'c MultiplexerAccessPointChannelManagedParameters<'c>> {
        let multiplexer_access_point_channels = self.multiplexer_access_point_channels;

        if self.virtual_channel(&global_multiplexer_access_point_identifier.global_virtual_channel_identifier).is_none() {
            return None;
        }

        multiplexer_access_point_channels.iter().find(|multiplexer_access_point_channel| multiplexer_access_point_channel.matches(global_multiplexer_access_point_identifier))
    }

    /// CCSDS 232.0-B-4 - 6.3.5 Transfer Frame Data Field in a Frame with SDLS
    pub fn maximum_user_data_length<SenderError>(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, multiplexer_access_point_identifier: Option<u8>) -> Result<usize, GenerationError<FrameOperation, Parameters, Security, SenderError>> {
        let virtual_channel = match self.virtual_channel(global_virtual_channel_identifier) {
            Some(virtual_channel) => virtual_channel,
            None => return Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint),
        };

        let master_channel = match self.master_channels.iter().find(|master_channel| master_channel.matches(&global_virtual_channel_identifier.master_channel_identifier)) {
            Some(master_channel) => master_channel,
            None => return Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint),
        };

        let (segment_header_length, space_data_link_security, maximum_frame_data_unit_length) = match (virtual_channel.presence_of_segment_header, multiplexer_access_point_identifier) {
            (PresenceOfSegmentHeader::Present { .. }, Some(multiplexer_access_point_identifier)) => {
                let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: *global_virtual_channel_identifier, multiplexer_access_point_identifier };

                match self.multiplexer_access_point_channel(&global_multiplexer_access_point_identifier) {
                    Some(multiplexer_access_point_channel) => (SEGMENT_HEADER_LENGTH, multiplexer_access_point_channel.space_data_link_security, Some(multiplexer_access_point_channel.maximum_frame_data_unit_length)),
                    None => return Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint),
                }
            },
            (PresenceOfSegmentHeader::Absent { space_data_link_security, .. }, None) => (0, space_data_link_security, None),
            _ => return Err(VirtualChannelGenerationFunctionError::InvalidFrameDataUnit),
        };

        let maximum_transfer_frame_length = virtual_channel.maximum_transfer_frame_length.min(master_channel.maximum_transfer_frame_length).min(self.all_frames_generation.physical_channel.maximum_transfer_frame_length);
        let overhead_length = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + segment_header_length + space_data_link_security.map_or(0, |space_data_link_security| space_data_link_security.length()) + self.frame_error_control_field_length();
        let maximum_user_data_length = maximum_transfer_frame_length.saturating_sub(overhead_length);

        match maximum_frame_data_unit_length {
            Some(maximum_frame_data_unit_length) => Ok(maximum_user_data_length.min(maximum_frame_data_unit_length.saturating_sub(segment_header_length))),
            None => Ok(maximum_user_data_length),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
    pub fn frame_data_unit_sync<Sender, SenderError>(&mut self, frame_data_unit_request: &FrameDataUnitRequest<'_, Parameters>, sender: &mut Sender) -> Result<(), GenerationError<FrameOperation, Parameters, Security, SenderError>>
    where
        Sender: for<'a> SyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        let transfer_frame_length = match self.frame_initialization_procedure(frame_data_unit_request) {
            Ok(transfer_frame_length) => transfer_frame_length,
            Err(virtual_channel_generation_function_error) => return Err(virtual_channel_generation_function_error),
        };

        self.transfer_sync(transfer_frame_length, frame_data_unit_request.service_data_unit_identifier, sender)
    }

    /// CCSDS 232.0-B-4 - 4.3.5 Virtual Channel Generation Function
    pub async fn frame_data_unit_async<Sender, SenderError>(&mut self, frame_data_unit_request: &FrameDataUnitRequest<'_, Parameters>, sender: &mut Sender) -> Result<(), GenerationError<FrameOperation, Parameters, Security, SenderError>>
    where
        Sender: for<'a> AsyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        let transfer_frame_length = match self.frame_initialization_procedure(frame_data_unit_request) {
            Ok(transfer_frame_length) => transfer_frame_length,
            Err(virtual_channel_generation_function_error) => return Err(virtual_channel_generation_function_error),
        };

        self.transfer_async(transfer_frame_length, frame_data_unit_request.service_data_unit_identifier, sender).await
    }

    /// CCSDS 232.0-B-4 - 3.6.3.2 VCA.request
    pub fn virtual_channel_access_request_sync<Sender, SenderError>(&mut self, virtual_channel_access_request: &VirtualChannelAccessRequest<'_, Parameters>, sender: &mut Sender) -> Result<(), GenerationError<FrameOperation, Parameters, Security, SenderError>>
    where
        Sender: for<'a> SyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        let frame_data_unit_request = match self.virtual_channel_access_frame_data_unit_request(virtual_channel_access_request) {
            Ok(frame_data_unit_request) => frame_data_unit_request,
            Err(virtual_channel_generation_function_error) => return Err(virtual_channel_generation_function_error),
        };

        self.frame_data_unit_sync(&frame_data_unit_request, sender)
    }

    /// CCSDS 232.0-B-4 - 3.6.3.2 VCA.request
    pub async fn virtual_channel_access_request_async<Sender, SenderError>(&mut self, virtual_channel_access_request: &VirtualChannelAccessRequest<'_, Parameters>, sender: &mut Sender) -> Result<(), GenerationError<FrameOperation, Parameters, Security, SenderError>>
    where
        Sender: for<'a> AsyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        let frame_data_unit_request = match self.virtual_channel_access_frame_data_unit_request(virtual_channel_access_request) {
            Ok(frame_data_unit_request) => frame_data_unit_request,
            Err(virtual_channel_generation_function_error) => return Err(virtual_channel_generation_function_error),
        };

        self.frame_data_unit_async(&frame_data_unit_request, sender).await
    }

    /// CCSDS 232.0-B-4 - 3.9.3.2 Directive.request
    pub fn directive_request_sync<Sender, SenderError>(&mut self, directive_request: &DirectiveRequest<Parameters>, sender: &mut Sender) -> Result<(), GenerationError<FrameOperation, Parameters, Security, SenderError>>
    where
        Sender: for<'a> SyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        let transfer_frame_length = match self.directive(directive_request) {
            Ok(Some(transfer_frame_length)) => transfer_frame_length,
            Ok(None) => return Ok(()),
            Err(virtual_channel_generation_function_error) => return Err(virtual_channel_generation_function_error),
        };

        self.transfer_sync(transfer_frame_length, None, sender)
    }

    /// CCSDS 232.0-B-4 - 3.9.3.2 Directive.request
    pub async fn directive_request_async<Sender, SenderError>(&mut self, directive_request: &DirectiveRequest<Parameters>, sender: &mut Sender) -> Result<(), GenerationError<FrameOperation, Parameters, Security, SenderError>>
    where
        Sender: for<'a> AsyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        let transfer_frame_length = match self.directive(directive_request) {
            Ok(Some(transfer_frame_length)) => transfer_frame_length,
            Ok(None) => return Ok(()),
            Err(virtual_channel_generation_function_error) => return Err(virtual_channel_generation_function_error),
        };

        self.transfer_async(transfer_frame_length, None, sender).await
    }

    /// CCSDS 232.0-B-4 - 4.3.5.4 The Frame Finalization Procedure
    pub fn frame_finalization_procedure_sync<Sender, SenderError>(&mut self, transfer_frame: &[u8], frame_sequence_number: u8, sender: &mut Sender) -> Result<(), GenerationError<FrameOperation, Parameters, Security, SenderError>>
    where
        Sender: for<'a> SyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        let repetitions = match self.retained_frame_finalization(transfer_frame, frame_sequence_number) {
            Ok(repetitions) => repetitions,
            Err(virtual_channel_generation_function_error) => return Err(virtual_channel_generation_function_error),
        };

        let transfer_frame_start = 0usize;
        let transfer_frame_end = transfer_frame.len();

        match self.all_frames_generation.all_frames_generation_sync(&mut self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end], repetitions, sender) {
            Ok(()) => Ok(()),
            Err(all_frames_generation_function_error) => Err(VirtualChannelGenerationFunctionError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5.4 The Frame Finalization Procedure
    pub async fn frame_finalization_procedure_async<Sender, SenderError>(&mut self, transfer_frame: &[u8], frame_sequence_number: u8, sender: &mut Sender) -> Result<(), GenerationError<FrameOperation, Parameters, Security, SenderError>>
    where
        Sender: for<'a> AsyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        let repetitions = match self.retained_frame_finalization(transfer_frame, frame_sequence_number) {
            Ok(repetitions) => repetitions,
            Err(virtual_channel_generation_function_error) => return Err(virtual_channel_generation_function_error),
        };

        let transfer_frame_start = 0usize;
        let transfer_frame_end = transfer_frame.len();

        match self.all_frames_generation.all_frames_generation_async(&mut self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end], repetitions, sender).await {
            Ok(()) => Ok(()),
            Err(all_frames_generation_function_error) => Err(VirtualChannelGenerationFunctionError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5.1 General
    fn transfer_sync<Sender, SenderError>(&mut self, transfer_frame_length: usize, service_data_unit_identifier: Option<&Parameters::ServiceDataUnitIdentifier>, sender: &mut Sender) -> Result<(), GenerationError<FrameOperation, Parameters, Security, SenderError>>
    where
        Sender: for<'a> SyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        let repetitions = match self.frame_operation_and_finalization(transfer_frame_length, service_data_unit_identifier) {
            Ok(Some(repetitions)) => repetitions,
            Ok(None) => return Ok(()),
            Err(virtual_channel_generation_function_error) => return Err(virtual_channel_generation_function_error),
        };

        let transfer_frame_start = 0usize;
        let transfer_frame_end = transfer_frame_length;

        match self.all_frames_generation.all_frames_generation_sync(&mut self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end], repetitions, sender) {
            Ok(()) => Ok(()),
            Err(all_frames_generation_function_error) => Err(VirtualChannelGenerationFunctionError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5.1 General
    async fn transfer_async<Sender, SenderError>(&mut self, transfer_frame_length: usize, service_data_unit_identifier: Option<&Parameters::ServiceDataUnitIdentifier>, sender: &mut Sender) -> Result<(), GenerationError<FrameOperation, Parameters, Security, SenderError>>
    where
        Sender: for<'a> AsyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        let repetitions = match self.frame_operation_and_finalization(transfer_frame_length, service_data_unit_identifier) {
            Ok(Some(repetitions)) => repetitions,
            Ok(None) => return Ok(()),
            Err(virtual_channel_generation_function_error) => return Err(virtual_channel_generation_function_error),
        };

        let transfer_frame_start = 0usize;
        let transfer_frame_end = transfer_frame_length;

        match self.all_frames_generation.all_frames_generation_async(&mut self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end], repetitions, sender).await {
            Ok(()) => Ok(()),
            Err(all_frames_generation_function_error) => Err(VirtualChannelGenerationFunctionError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 3.6.3.2 VCA.request
    fn virtual_channel_access_frame_data_unit_request<'r, SenderError>(&self, virtual_channel_access_request: &'r VirtualChannelAccessRequest<'_, Parameters>) -> Result<FrameDataUnitRequest<'r, Parameters>, GenerationError<FrameOperation, Parameters, Security, SenderError>> {
        let virtual_channel = match self.virtual_channel(&virtual_channel_access_request.global_virtual_channel_identifier) {
            Some(virtual_channel) => virtual_channel,
            None => return Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint),
        };

        if !matches!(virtual_channel.presence_of_segment_header, PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit, .. }) {
            return Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint);
        }

        Ok(FrameDataUnitRequest {
            global_virtual_channel_identifier: virtual_channel_access_request.global_virtual_channel_identifier,
            segment_header: None,
            user_data: virtual_channel_access_request.virtual_channel_access_service_data_unit.buffer,
            service_type: virtual_channel_access_request.service_type,
            service_data_unit_identifier: Some(&virtual_channel_access_request.service_data_unit_identifier),
        })
    }

    /// CCSDS 232.0-B-4 - 4.3.5.2 Frame Initialization Procedure
    fn frame_initialization_procedure<SenderError>(&mut self, frame_data_unit_request: &FrameDataUnitRequest<'_, Parameters>) -> Result<usize, GenerationError<FrameOperation, Parameters, Security, SenderError>> {
        let global_virtual_channel_identifier = frame_data_unit_request.global_virtual_channel_identifier;
        let multiplexer_access_point_identifier = frame_data_unit_request.segment_header.map(|segment_header| segment_header.multiplexer_access_point_identifier);

        let maximum_user_data_length = match self.maximum_user_data_length(&global_virtual_channel_identifier, multiplexer_access_point_identifier) {
            Ok(maximum_user_data_length) => maximum_user_data_length,
            Err(virtual_channel_generation_function_error) => return Err(virtual_channel_generation_function_error),
        };

        if frame_data_unit_request.user_data.len() > maximum_user_data_length {
            return Err(VirtualChannelGenerationFunctionError::FrameDataUnitTooLong);
        }

        let global_multiplexer_access_point_identifier = multiplexer_access_point_identifier.map(|multiplexer_access_point_identifier| GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier, multiplexer_access_point_identifier });

        let space_data_link_security = match self.space_data_link_security_managed_parameters(&global_virtual_channel_identifier, global_multiplexer_access_point_identifier.as_ref()) {
            Ok(space_data_link_security) => space_data_link_security,
            Err(virtual_channel_generation_function_error) => return Err(virtual_channel_generation_function_error),
        };

        let segment_header_length = if frame_data_unit_request.segment_header.is_some() { SEGMENT_HEADER_LENGTH } else { 0 };
        let security_header_length = space_data_link_security.map_or(0, |space_data_link_security| space_data_link_security.length_of_space_data_link_security_header);
        let security_trailer_length = space_data_link_security.and_then(|space_data_link_security| space_data_link_security.length_of_space_data_link_security_trailer).unwrap_or(0);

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
        let frame_error_control_field_end = frame_error_control_field_start + self.frame_error_control_field_length();
        let transfer_frame_start = transfer_frame_primary_header_start;
        let transfer_frame_end = frame_error_control_field_end;

        if transfer_frame_end > self.transfer_frame_buffer.len() || transfer_frame_end > self.all_frames_generation.physical_channel.maximum_transfer_frame_length {
            return Err(VirtualChannelGenerationFunctionError::FrameDataUnitTooLong);
        }

        let transfer_frame_type = match frame_data_unit_request.service_type {
            ServiceType::SequenceControlled => TransferFrameType::TypeAD,
            ServiceType::Expedited => TransferFrameType::TypeBD,
        };

        self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end].fill(0);

        if let Err(virtual_channel_generation_function_error) = self.write_transfer_frame_primary_header(&global_virtual_channel_identifier, transfer_frame_type, transfer_frame_end) {
            return Err(virtual_channel_generation_function_error);
        }

        if let Some(segment_header_parameters) = frame_data_unit_request.segment_header {
            let mut segment_header = match SegmentHeaderMut::new(&mut self.transfer_frame_buffer[segment_header_start..segment_header_end]) {
                Ok(segment_header) => segment_header,
                Err(segment_header_error) => return Err(VirtualChannelGenerationFunctionError::SegmentHeaderError(segment_header_error)),
            };

            segment_header.set_sequence_flags(segment_header_parameters.sequence_flags);

            if let Err(segment_header_error) = segment_header.set_multiplexer_access_point_identifier(segment_header_parameters.multiplexer_access_point_identifier) {
                return Err(VirtualChannelGenerationFunctionError::SegmentHeaderError(segment_header_error));
            }
        }

        self.transfer_frame_buffer[user_data_start..user_data_end].copy_from_slice(frame_data_unit_request.user_data);

        if space_data_link_security.is_some() {
            let secured_start = transfer_frame_start;
            let secured_end = frame_error_control_field_start;

            let secured_length = match self.space_data_link_security.apply_security(&mut self.transfer_frame_buffer[secured_start..secured_end], security_header_start, user_data_end, &global_virtual_channel_identifier, global_multiplexer_access_point_identifier.as_ref()) {
                Ok(secured) => secured.len(),
                Err(apply_security_error) => return Err(VirtualChannelGenerationFunctionError::ApplySecurityError(apply_security_error)),
            };

            if secured_length != security_trailer_end - security_header_start {
                return Err(VirtualChannelGenerationFunctionError::SpaceDataLinkSecurityLengthMismatch);
            }
        }

        Ok(transfer_frame_end)
    }

    /// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
    fn directive<SenderError>(&mut self, directive_request: &DirectiveRequest<Parameters>) -> Result<Option<usize>, GenerationError<FrameOperation, Parameters, Security, SenderError>> {
        if self.virtual_channel(&directive_request.global_virtual_channel_identifier).is_none() {
            return Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint);
        }

        let control_command = match self.frame_operation_procedure.directive(directive_request) {
            Ok(Some(control_command)) => control_command,
            Ok(None) => return Ok(None),
            Err(frame_operation_procedure_error) => return Err(VirtualChannelGenerationFunctionError::FrameOperationProcedureError(frame_operation_procedure_error)),
        };

        match self.control_command_initialization(&directive_request.global_virtual_channel_identifier, control_command) {
            Ok(transfer_frame_length) => Ok(Some(transfer_frame_length)),
            Err(virtual_channel_generation_function_error) => Err(virtual_channel_generation_function_error),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.3.3 Control Commands
    fn control_command_initialization<SenderError>(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, control_command: ControlCommand) -> Result<usize, GenerationError<FrameOperation, Parameters, Security, SenderError>> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let control_command_start = transfer_frame_primary_header_end;
        let control_command_end = control_command_start + control_command.length();
        let frame_error_control_field_start = control_command_end;
        let frame_error_control_field_end = frame_error_control_field_start + self.frame_error_control_field_length();
        let transfer_frame_start = transfer_frame_primary_header_start;
        let transfer_frame_end = frame_error_control_field_end;

        if transfer_frame_end > self.transfer_frame_buffer.len() || transfer_frame_end > self.all_frames_generation.physical_channel.maximum_transfer_frame_length {
            return Err(VirtualChannelGenerationFunctionError::FrameDataUnitTooLong);
        }

        self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end].fill(0);

        if let Err(virtual_channel_generation_function_error) = self.write_transfer_frame_primary_header(global_virtual_channel_identifier, TransferFrameType::TypeBC, transfer_frame_end) {
            return Err(virtual_channel_generation_function_error);
        }

        match control_command.encode(&mut self.transfer_frame_buffer[control_command_start..control_command_end]) {
            Ok(_) => Ok(transfer_frame_end),
            Err(control_command_error) => Err(VirtualChannelGenerationFunctionError::ControlCommandError(control_command_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5.2 Frame Initialization Procedure
    fn write_transfer_frame_primary_header<SenderError>(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, transfer_frame_type: TransferFrameType, transfer_frame_length: usize) -> Result<(), GenerationError<FrameOperation, Parameters, Security, SenderError>> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut self.transfer_frame_buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        transfer_frame_primary_header.set_transfer_frame_type(transfer_frame_type);

        if let Err(transfer_frame_primary_header_error) = transfer_frame_primary_header.set_spacecraft_identifier(global_virtual_channel_identifier.master_channel_identifier.spacecraft_identifier) {
            return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
        }

        if let Err(transfer_frame_primary_header_error) = transfer_frame_primary_header.set_virtual_channel_identifier(global_virtual_channel_identifier.virtual_channel_identifier) {
            return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
        }

        match transfer_frame_primary_header.set_frame_length((transfer_frame_length - 1) as u16) {
            Ok(()) => Ok(()),
            Err(transfer_frame_primary_header_error) => Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 6.4.7.2 Field Lengths and Positions
    fn space_data_link_security_managed_parameters<SenderError>(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<Option<SpaceDataLinkSecurityManagedParameters>, GenerationError<FrameOperation, Parameters, Security, SenderError>> {
        match global_multiplexer_access_point_identifier {
            Some(global_multiplexer_access_point_identifier) => match self.multiplexer_access_point_channel(global_multiplexer_access_point_identifier) {
                Some(multiplexer_access_point_channel) => Ok(multiplexer_access_point_channel.space_data_link_security),
                None => Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint),
            },
            None => match self.virtual_channel(global_virtual_channel_identifier) {
                Some(VirtualChannelManagedParameters { presence_of_segment_header: PresenceOfSegmentHeader::Absent { space_data_link_security, .. }, .. }) => Ok(*space_data_link_security),
                Some(_) => Err(VirtualChannelGenerationFunctionError::InvalidFrameDataUnit),
                None => Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint),
            },
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
    fn frame_operation_and_finalization<SenderError>(&mut self, transfer_frame_length: usize, service_data_unit_identifier: Option<&Parameters::ServiceDataUnitIdentifier>) -> Result<Option<Option<u32>>, GenerationError<FrameOperation, Parameters, Security, SenderError>> {
        let transfer_frame_start = 0usize;
        let transfer_frame_end = transfer_frame_length;

        let tc_transfer_frame = match TcTransferFrame::new(&self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end], self.all_frames_generation.physical_channel.presence_of_frame_error_control) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(tc_transfer_frame_error) => return Err(VirtualChannelGenerationFunctionError::TcTransferFrameError(tc_transfer_frame_error)),
        };

        if let Err(tc_transfer_frame_error) = tc_transfer_frame.validate() {
            return Err(VirtualChannelGenerationFunctionError::TcTransferFrameError(tc_transfer_frame_error));
        }

        let frame_sequence_number = match self.frame_operation_procedure.frame_operation_procedure(&tc_transfer_frame, service_data_unit_identifier) {
            Ok(Some(frame_sequence_number)) => frame_sequence_number,
            Ok(None) => return Ok(None),
            Err(frame_operation_procedure_error) => return Err(VirtualChannelGenerationFunctionError::FrameOperationProcedureError(frame_operation_procedure_error)),
        };

        match self.frame_finalization_procedure(transfer_frame_length, frame_sequence_number) {
            Ok(repetitions) => Ok(Some(repetitions)),
            Err(virtual_channel_generation_function_error) => Err(virtual_channel_generation_function_error),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.5.4 The Frame Finalization Procedure
    fn retained_frame_finalization<SenderError>(&mut self, transfer_frame: &[u8], frame_sequence_number: u8) -> Result<Option<u32>, GenerationError<FrameOperation, Parameters, Security, SenderError>> {
        if transfer_frame.len() > self.transfer_frame_buffer.len() {
            return Err(VirtualChannelGenerationFunctionError::TransferFrameBufferTooSmall);
        }

        let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, self.all_frames_generation.physical_channel.presence_of_frame_error_control) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(tc_transfer_frame_error) => return Err(VirtualChannelGenerationFunctionError::TcTransferFrameError(tc_transfer_frame_error)),
        };

        if let Err(tc_transfer_frame_error) = tc_transfer_frame.validate() {
            return Err(VirtualChannelGenerationFunctionError::TcTransferFrameError(tc_transfer_frame_error));
        }

        let transfer_frame_start = 0usize;
        let transfer_frame_end = transfer_frame.len();

        self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end].copy_from_slice(transfer_frame);

        self.frame_finalization_procedure(transfer_frame_end, frame_sequence_number)
    }

    /// CCSDS 232.0-B-4 - 4.3.5.4 The Frame Finalization Procedure
    fn frame_finalization_procedure<SenderError>(&mut self, transfer_frame_length: usize, frame_sequence_number: u8) -> Result<Option<u32>, GenerationError<FrameOperation, Parameters, Security, SenderError>> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        if transfer_frame_length < transfer_frame_primary_header_end {
            return Err(VirtualChannelGenerationFunctionError::TransferFrameBufferTooSmall);
        }

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut self.transfer_frame_buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        transfer_frame_primary_header.set_frame_sequence_number(frame_sequence_number);

        let global_virtual_channel_identifier = GlobalVirtualChannelIdentifier {
            master_channel_identifier: MasterChannelIdentifier {
                transfer_frame_version_number: transfer_frame_primary_header.transfer_frame_version_number(),
                spacecraft_identifier: transfer_frame_primary_header.spacecraft_identifier(),
            },
            virtual_channel_identifier: transfer_frame_primary_header.virtual_channel_identifier(),
        };
        let transfer_frame_type = match transfer_frame_primary_header.transfer_frame_type() {
            Ok(transfer_frame_type) => transfer_frame_type,
            Err(transfer_frame_primary_header_error) => return Err(VirtualChannelGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        let virtual_channel = match self.virtual_channel(&global_virtual_channel_identifier) {
            Some(virtual_channel) => virtual_channel,
            None => return Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint),
        };

        match transfer_frame_type {
            TransferFrameType::TypeAD => Ok(Some(virtual_channel.repetitions_for_type_a_service)),
            TransferFrameType::TypeBD => Ok(None),
            TransferFrameType::TypeBC => Ok(Some(virtual_channel.repetitions_for_control_commands)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.4 Frame Error Control Field
    fn frame_error_control_field_length(&self) -> usize {
        if self.all_frames_generation.physical_channel.presence_of_frame_error_control { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 }
    }
}

/// CCSDS 232.0-B-4 - 5 Managed Parameters without SDLS Option
fn validate_channels<FrameOperationProcedureError, ApplySecurityError, SenderError>(all_frames_generation: &AllFramesGenerationFunction<'_>, master_channels: &[MasterChannelManagedParameters<'_>], virtual_channels: &[VirtualChannelManagedParameters<'_>], multiplexer_access_point_channels: &[MultiplexerAccessPointChannelManagedParameters<'_>]) -> Result<(), VirtualChannelGenerationFunctionError<FrameOperationProcedureError, ApplySecurityError, SenderError>> {
    let physical_channel = &all_frames_generation.physical_channel;

    if let Err(managed_parameters_error) = physical_channel.validate() {
        return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
    }

    for master_channel in master_channels {
        if let Err(managed_parameters_error) = master_channel.validate() {
            return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }
    }

    for virtual_channel in virtual_channels {
        if let Err(managed_parameters_error) = virtual_channel.validate(physical_channel) {
            return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let managed = master_channels.iter().any(|master_channel| master_channel.spacecraft_identifier == virtual_channel.spacecraft_identifier && master_channel.valid_virtual_channel_identifiers.contains(&virtual_channel.virtual_channel_identifier));

        if !managed {
            return Err(VirtualChannelGenerationFunctionError::UnmanagedVirtualChannel);
        }
    }

    for multiplexer_access_point_channel in multiplexer_access_point_channels {
        if let Err(managed_parameters_error) = multiplexer_access_point_channel.validate() {
            return Err(VirtualChannelGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let managed = virtual_channels.iter().any(|virtual_channel| {
            virtual_channel.spacecraft_identifier == multiplexer_access_point_channel.spacecraft_identifier
                && virtual_channel.virtual_channel_identifier == multiplexer_access_point_channel.virtual_channel_identifier
                && matches!(virtual_channel.presence_of_segment_header, PresenceOfSegmentHeader::Present { valid_multiplexer_access_point_identifiers } if valid_multiplexer_access_point_identifiers.contains(&multiplexer_access_point_channel.multiplexer_access_point_identifier))
        });

        if !managed {
            return Err(VirtualChannelGenerationFunctionError::UnmanagedMultiplexerAccessPointChannel);
        }
    }

    Ok(())
}

#[cfg(test)]
mod test {
    use core::convert::Infallible;

    use crate::function::ApplySecurity;
    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::NoSpaceDataLinkSecurityError;
    use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::test::Loopback;
    use crate::function::test::ToyFrameOperationProcedure;
    use crate::function::test::ToySecurity;
    use crate::function::test::block_on;
    use crate::function::test::multiplexer_access_point_channels;
    use crate::function::test::transfer_frames;
    use crate::function::test::virtual_channel_generation;
    use crate::function::test::virtual_channels;
    use crate::function::virtual_channel_generation_function::FrameDataUnitRequest;
    use crate::function::virtual_channel_generation_function::SegmentHeaderParameters;
    use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
    use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommand;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;
    use crate::service::GlobalMultiplexerAccessPointIdentifier;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::ServiceType;
    use crate::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

    fn frame_error_control_field_decoding_procedure(transfer_frame: &[u8]) -> u16 {
        match TcTransferFrame::new(transfer_frame, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame.frame_error_control_field_decoding_procedure(),
            Err(_) => panic!("invalid tc transfer frame"),
        }
    }

    struct TruncatingSecurity;

    impl ApplySecurity for TruncatingSecurity {
        type Error = Infallible;

        fn apply_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, _transfer_frame_data_field_end: usize, _global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, _global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error> {
            let secured_start = security_header_start;
            let secured_end = security_header_start;

            Ok(&mut transfer_frame[secured_start..secured_end])
        }
    }

    fn frame_data_unit_request(virtual_channel_identifier: u8, segment_header: Option<SegmentHeaderParameters>, user_data: &[u8], service_type: ServiceType) -> FrameDataUnitRequest<'_, TestParameters> {
        FrameDataUnitRequest { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, virtual_channel_identifier), segment_header, user_data, service_type, service_data_unit_identifier: None }
    }

    fn directive_request(virtual_channel_identifier: u8) -> DirectiveRequest<TestParameters> {
        DirectiveRequest { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, virtual_channel_identifier), directive_identifier: 1, directive_type: 0, directive_qualifier: 0 }
    }

    fn all_frames_generation() -> AllFramesGenerationFunction<'static> {
        match AllFramesGenerationFunction::new::<Infallible>(physical_channel(true)) {
            Ok(all_frames_generation) => all_frames_generation,
            Err(all_frames_generation_function_error) => panic!("{:?}", all_frames_generation_function_error),
        }
    }

    #[test]
    fn validates_channels() {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut short_buffer = [0u8; 16];
        let mut transfer_frame_buffer = [0u8; 1024];

        assert_eq!(VirtualChannelGenerationFunction::<TestParameters, ToyFrameOperationProcedure, ToySecurity>::new::<Infallible>(all_frames_generation(), &master_channels, &virtual_channels, &multiplexer_access_point_channels, ToyFrameOperationProcedure::default(), ToySecurity, &mut short_buffer).err(), Some(VirtualChannelGenerationFunctionError::TransferFrameBufferTooSmall));

        let mut unmanaged_virtual_channels = virtual_channels;

        unmanaged_virtual_channels[0].virtual_channel_identifier = 9;

        assert_eq!(VirtualChannelGenerationFunction::<TestParameters, ToyFrameOperationProcedure, ToySecurity>::new::<Infallible>(all_frames_generation(), &master_channels, &unmanaged_virtual_channels, &[], ToyFrameOperationProcedure::default(), ToySecurity, &mut transfer_frame_buffer).err(), Some(VirtualChannelGenerationFunctionError::UnmanagedVirtualChannel));

        let mut unmanaged_multiplexer_access_point_channels = multiplexer_access_point_channels;

        unmanaged_multiplexer_access_point_channels[0].multiplexer_access_point_identifier = 7;

        assert_eq!(VirtualChannelGenerationFunction::<TestParameters, ToyFrameOperationProcedure, ToySecurity>::new::<Infallible>(all_frames_generation(), &master_channels, &virtual_channels, &unmanaged_multiplexer_access_point_channels, ToyFrameOperationProcedure::default(), ToySecurity, &mut transfer_frame_buffer).err(), Some(VirtualChannelGenerationFunctionError::UnmanagedMultiplexerAccessPointChannel));

        let mut invalid_virtual_channels = virtual_channels;

        invalid_virtual_channels[0].repetitions_for_type_a_service = 4;

        assert_eq!(VirtualChannelGenerationFunction::<TestParameters, ToyFrameOperationProcedure, ToySecurity>::new::<Infallible>(all_frames_generation(), &master_channels, &invalid_virtual_channels, &[], ToyFrameOperationProcedure::default(), ToySecurity, &mut transfer_frame_buffer).err(), Some(VirtualChannelGenerationFunctionError::ManagedParametersError(ManagedParametersError::InvalidRepetitions)));
    }

    #[test]
    fn computes_maximum_user_data_length() {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut transfer_frame_buffer = [0u8; 1024];
        let virtual_channel_generation = virtual_channel_generation(&master_channels, &virtual_channels, &multiplexer_access_point_channels, &mut transfer_frame_buffer);

        assert_eq!(virtual_channel_generation.maximum_user_data_length::<Infallible>(&global_virtual_channel_identifier(0x2A, 2), None), Ok(1017));
        assert_eq!(virtual_channel_generation.maximum_user_data_length::<Infallible>(&global_virtual_channel_identifier(0x2A, 3), None), Ok(1015));
        assert_eq!(virtual_channel_generation.maximum_user_data_length::<Infallible>(&global_virtual_channel_identifier(0x2A, 1), Some(5)), Ok(31));
        assert_eq!(virtual_channel_generation.maximum_user_data_length::<Infallible>(&global_virtual_channel_identifier(0x2A, 1), Some(6)), Ok(15));
        assert_eq!(virtual_channel_generation.maximum_user_data_length::<Infallible>(&global_virtual_channel_identifier(0x2A, 1), Some(7)), Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(virtual_channel_generation.maximum_user_data_length::<Infallible>(&global_virtual_channel_identifier(0x2A, 1), None), Err(VirtualChannelGenerationFunctionError::InvalidFrameDataUnit));
        assert_eq!(virtual_channel_generation.maximum_user_data_length::<Infallible>(&global_virtual_channel_identifier(0x2A, 9), None), Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint));
    }

    #[test]
    fn generates_frame_data_units() {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut virtual_channel_generation = virtual_channel_generation(&master_channels, &virtual_channels, &multiplexer_access_point_channels, &mut transfer_frame_buffer);
        let mut loopback = Loopback::new();
        let segment_header = SegmentHeaderParameters { sequence_flags: SequenceFlags::NoSegmentation, multiplexer_access_point_identifier: 5 };

        assert_eq!(virtual_channel_generation.frame_data_unit_sync(&frame_data_unit_request(2, None, &[1, 2, 3], ServiceType::SequenceControlled), &mut loopback), Ok(()));
        assert_eq!(block_on(virtual_channel_generation.frame_data_unit_async(&frame_data_unit_request(2, None, &[4, 5, 6], ServiceType::Expedited), &mut loopback)), Ok(()));
        assert_eq!(virtual_channel_generation.frame_data_unit_sync(&frame_data_unit_request(1, Some(segment_header), &[7], ServiceType::SequenceControlled), &mut loopback), Ok(()));
        assert_eq!(virtual_channel_generation.frame_data_unit_sync(&frame_data_unit_request(1, Some(segment_header), &[0; 32], ServiceType::SequenceControlled), &mut loopback), Err(VirtualChannelGenerationFunctionError::FrameDataUnitTooLong));
        assert_eq!(virtual_channel_generation.frame_data_unit_sync(&frame_data_unit_request(9, None, &[0], ServiceType::SequenceControlled), &mut loopback), Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint));

        let repetitions_start = 0usize;
        let repetitions_end = loopback.count;

        assert_eq!(&loopback.repetitions[repetitions_start..repetitions_end], &[Some(2), None, Some(2)]);

        let expected: [(TransferFrameType, u8, u8, &[u8]); 3] = [(TransferFrameType::TypeAD, 2, 0, &[0x00, 0x2A, 0x08, 0x09, 0x00, 0x01, 0x02, 0x03]), (TransferFrameType::TypeBD, 2, 0, &[0x20, 0x2A, 0x08, 0x09, 0x00, 0x04, 0x05, 0x06]), (TransferFrameType::TypeAD, 1, 1, &[0x00, 0x2A, 0x04, 0x08, 0x01, 0xC5, 0x07])];

        for (transfer_frame, (transfer_frame_type, virtual_channel_identifier, frame_sequence_number, prefix)) in transfer_frames(&mut loopback).zip(expected) {
            let prefix_start = 0usize;
            let prefix_end = prefix.len();

            assert_eq!(frame_error_control_field_decoding_procedure(transfer_frame), 0);

            let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, true) {
                Ok(tc_transfer_frame) => tc_transfer_frame,
                Err(tc_transfer_frame_error) => panic!("{:?}", tc_transfer_frame_error),
            };

            assert_eq!(tc_transfer_frame.transfer_frame_primary_header.transfer_frame_type(), Ok(transfer_frame_type));
            assert_eq!(tc_transfer_frame.transfer_frame_primary_header.virtual_channel_identifier(), virtual_channel_identifier);
            assert_eq!(tc_transfer_frame.transfer_frame_primary_header.frame_sequence_number(), frame_sequence_number);
            assert_eq!(&transfer_frame[prefix_start..prefix_end], &prefix[prefix_start..prefix_end]);
        }
    }

    #[test]
    fn generates_virtual_channel_access_frames() {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut virtual_channel_generation = virtual_channel_generation(&master_channels, &virtual_channels, &multiplexer_access_point_channels, &mut transfer_frame_buffer);
        let mut loopback = Loopback::new();
        let virtual_channel_access_service_data_unit = [0x11u8; 4];

        let virtual_channel_access_request = |virtual_channel_identifier| VirtualChannelAccessRequest::<TestParameters> { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&virtual_channel_access_service_data_unit), global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, virtual_channel_identifier), service_data_unit_identifier: 1, service_type: ServiceType::Expedited };

        assert_eq!(virtual_channel_generation.virtual_channel_access_request_sync(&virtual_channel_access_request(4), &mut loopback), Ok(()));
        assert_eq!(block_on(virtual_channel_generation.virtual_channel_access_request_async(&virtual_channel_access_request(3), &mut loopback)), Ok(()));
        assert_eq!(virtual_channel_generation.virtual_channel_access_request_sync(&virtual_channel_access_request(2), &mut loopback), Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(virtual_channel_generation.virtual_channel_access_request_sync(&virtual_channel_access_request(9), &mut loopback), Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint));

        let mut transfer_frames = transfer_frames(&mut loopback);
        let user_data_start = 5usize;
        let user_data_end = user_data_start + virtual_channel_access_service_data_unit.len();
        let security_header_start = 5usize;
        let security_header_end = 7usize;

        match transfer_frames.next() {
            Some(transfer_frame) => assert_eq!(&transfer_frame[user_data_start..user_data_end], &virtual_channel_access_service_data_unit),
            None => panic!("missing transfer frame"),
        }

        match transfer_frames.next() {
            Some(transfer_frame) => {
                assert_eq!(transfer_frame.len(), 13);
                assert_eq!(&transfer_frame[security_header_start..security_header_end], &[0x00, 0x01]);
            },
            None => panic!("missing secured transfer frame"),
        }
    }

    #[test]
    fn rejects_space_data_link_security_failures() {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut loopback = Loopback::new();

        let mut unsupported = match VirtualChannelGenerationFunction::<TestParameters, ToyFrameOperationProcedure, NoSpaceDataLinkSecurity>::new::<Infallible>(all_frames_generation(), &master_channels, &virtual_channels, &[], ToyFrameOperationProcedure::default(), NoSpaceDataLinkSecurity, &mut transfer_frame_buffer) {
            Ok(virtual_channel_generation) => virtual_channel_generation,
            Err(virtual_channel_generation_function_error) => panic!("{:?}", virtual_channel_generation_function_error),
        };

        assert_eq!(unsupported.frame_data_unit_sync(&frame_data_unit_request(3, None, &[1], ServiceType::Expedited), &mut loopback), Err(VirtualChannelGenerationFunctionError::ApplySecurityError(NoSpaceDataLinkSecurityError::SpaceDataLinkSecurityNotSupported)));

        let mut truncating = match VirtualChannelGenerationFunction::<TestParameters, ToyFrameOperationProcedure, TruncatingSecurity>::new::<Infallible>(all_frames_generation(), &master_channels, &virtual_channels, &[], ToyFrameOperationProcedure::default(), TruncatingSecurity, &mut transfer_frame_buffer) {
            Ok(virtual_channel_generation) => virtual_channel_generation,
            Err(virtual_channel_generation_function_error) => panic!("{:?}", virtual_channel_generation_function_error),
        };

        assert_eq!(truncating.frame_data_unit_sync(&frame_data_unit_request(3, None, &[1], ServiceType::Expedited), &mut loopback), Err(VirtualChannelGenerationFunctionError::SpaceDataLinkSecurityLengthMismatch));
        assert_eq!(loopback.count, 0);
    }

    #[test]
    fn generates_control_commands() {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut virtual_channel_generation = virtual_channel_generation(&master_channels, &virtual_channels, &multiplexer_access_point_channels, &mut transfer_frame_buffer);
        let mut loopback = Loopback::new();

        assert_eq!(virtual_channel_generation.directive_request_sync(&directive_request(1), &mut loopback), Ok(()));
        assert_eq!(block_on(virtual_channel_generation.directive_request_async(&directive_request(2), &mut loopback)), Ok(()));
        assert_eq!(virtual_channel_generation.directive_request_sync(&directive_request(9), &mut loopback), Err(VirtualChannelGenerationFunctionError::UnmanagedServiceAccessPoint));

        let repetitions_start = 0usize;
        let repetitions_end = loopback.count;

        assert_eq!(&loopback.repetitions[repetitions_start..repetitions_end], &[Some(3), Some(3)]);

        for transfer_frame in transfer_frames(&mut loopback) {
            let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, true) {
                Ok(tc_transfer_frame) => tc_transfer_frame,
                Err(tc_transfer_frame_error) => panic!("{:?}", tc_transfer_frame_error),
            };

            assert_eq!(tc_transfer_frame.transfer_frame_primary_header.transfer_frame_type(), Ok(TransferFrameType::TypeBC));
            assert_eq!(tc_transfer_frame.transfer_frame_data_field.control_command(), Ok(ControlCommand::Unlock));
        }
    }

    #[test]
    fn finalizes_retained_frames() {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut virtual_channel_generation = virtual_channel_generation(&master_channels, &virtual_channels, &multiplexer_access_point_channels, &mut transfer_frame_buffer);
        let mut loopback = Loopback::new();
        let retained_transfer_frame = [0x00, 0x2A, 0x08, 0x07, 0x00, 0xAA, 0x00, 0x00];

        assert_eq!(virtual_channel_generation.frame_finalization_procedure_sync(&retained_transfer_frame, 7, &mut loopback), Ok(()));
        assert_eq!(block_on(virtual_channel_generation.frame_finalization_procedure_async(&retained_transfer_frame, 8, &mut loopback)), Ok(()));
        assert!(matches!(virtual_channel_generation.frame_finalization_procedure_sync(&[0x00, 0x2A], 7, &mut loopback), Err(VirtualChannelGenerationFunctionError::TcTransferFrameError(_))));

        let repetitions_start = 0usize;
        let repetitions_end = loopback.count;

        assert_eq!(&loopback.repetitions[repetitions_start..repetitions_end], &[Some(2), Some(2)]);

        for (transfer_frame, frame_sequence_number) in transfer_frames(&mut loopback).zip([7u8, 8]) {
            assert_eq!(frame_error_control_field_decoding_procedure(transfer_frame), 0);

            match TcTransferFrame::new(transfer_frame, true) {
                Ok(tc_transfer_frame) => assert_eq!(tc_transfer_frame.transfer_frame_primary_header.frame_sequence_number(), frame_sequence_number),
                Err(tc_transfer_frame_error) => panic!("{:?}", tc_transfer_frame_error),
            }
        }
    }
}
