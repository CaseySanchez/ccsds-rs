pub use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;
pub use crate::function::all_frames_generation_function::AllFramesGenerationFunctionInput;

use crate::function::ChannelCodingRequest;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::transfer_frame_address;
use crate::function::valid_transfer_frame_length;
use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;

/// CCSDS 732.1-B-3 - 4.2.11 All Frames Generation Function
pub struct AllFramesGenerationFunction<'c, 'b> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
    insert_service_data_unit_supplied: bool,
    insert_service_data_unit_buffer: &'b mut [u8],
    buffer: &'b mut [u8],
}

impl<'c, 'b> AllFramesGenerationFunction<'c, 'b> {
    /// CCSDS 732.1-B-3 - 4.2.11 All Frames Generation Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, buffer: &'b mut [u8]) -> Result<Self, AllFramesGenerationFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(AllFramesGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let (insert_service_data_unit_buffer, buffer) = match buffer.split_at_mut_checked(physical_channel.transfer_frame_insert_zone_length()) {
            Some(buffers) => buffers,
            None => return Err(AllFramesGenerationFunctionError::InvalidTransferFrameBufferLength),
        };

        if buffer.len() < physical_channel.transfer_frame_length {
            return Err(AllFramesGenerationFunctionError::InvalidTransferFrameBufferLength);
        }

        Ok(Self { physical_channel, insert_service_data_unit_supplied: false, insert_service_data_unit_buffer, buffer })
    }

    /// CCSDS 732.1-B-3 - 5.2 Managed Parameters for a Physical Channel
    pub fn physical_channel(&self) -> PhysicalChannelManagedParameters<'c> {
        self.physical_channel
    }

    /// CCSDS 732.1-B-3 - 4.2.11.1 All Frames Generation Function
    pub fn generate(&mut self, all_frames_generation_function_input: AllFramesGenerationFunctionInput<'_>) -> Result<Option<ChannelCodingRequest<'_>>, AllFramesGenerationFunctionError> {
        match all_frames_generation_function_input {
            AllFramesGenerationFunctionInput::InsertServiceDataUnit(insert_service_data_unit) => self.insert_service_data_unit(insert_service_data_unit),
            AllFramesGenerationFunctionInput::TransferFrame { transfer_frame, repetitions } => self.transfer_frame(transfer_frame, repetitions),
            AllFramesGenerationFunctionInput::ExternallyGeneratedTransferFrame { transfer_frame, repetitions } => {
                if let Err(all_frames_generation_function_error) = self.validate_transfer_frame_length(transfer_frame) {
                    return Err(all_frames_generation_function_error);
                }

                let transfer_frame_start = 0usize;
                let transfer_frame_end = transfer_frame_start + transfer_frame.len();

                self.buffer[transfer_frame_start..transfer_frame_end].copy_from_slice(transfer_frame);

                Ok(Some(ChannelCodingRequest { data_unit: &self.buffer[transfer_frame_start..transfer_frame_end], repetitions }))
            },
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.11.2 All Frames Generation Function
    fn insert_service_data_unit(&mut self, insert_service_data_unit: &[u8]) -> Result<Option<ChannelCodingRequest<'_>>, AllFramesGenerationFunctionError> {
        if self.physical_channel.insert_zone_length() != Some(insert_service_data_unit.len()) {
            return Err(AllFramesGenerationFunctionError::InvalidInsertServiceDataUnitLength);
        }

        self.insert_service_data_unit_buffer.copy_from_slice(insert_service_data_unit);
        self.insert_service_data_unit_supplied = true;

        Ok(None)
    }

    /// CCSDS 732.1-B-3 - 4.1.2.7 Frame Length
    fn validate_transfer_frame_length(&self, transfer_frame: &[u8]) -> Result<EndOfFramePrimaryHeaderFlag, AllFramesGenerationFunctionError> {
        let transfer_frame_address = match transfer_frame_address(transfer_frame) {
            Some(transfer_frame_address) => transfer_frame_address,
            None => return Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength),
        };

        if !valid_transfer_frame_length(self.physical_channel.physical_channel_transfer_frame_type, self.physical_channel.transfer_frame_length, transfer_frame_address.end_of_frame_primary_header_flag, transfer_frame) {
            return Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength);
        }

        Ok(transfer_frame_address.end_of_frame_primary_header_flag)
    }

    /// CCSDS 732.1-B-3 - 4.2.11.1 All Frames Generation Function
    fn transfer_frame(&mut self, transfer_frame: &[u8], repetitions: Option<u32>) -> Result<Option<ChannelCodingRequest<'_>>, AllFramesGenerationFunctionError> {
        let end_of_frame_primary_header_flag = match self.validate_transfer_frame_length(transfer_frame) {
            Ok(end_of_frame_primary_header_flag) => end_of_frame_primary_header_flag,
            Err(all_frames_generation_function_error) => return Err(all_frames_generation_function_error),
        };

        let transfer_frame_start = 0usize;
        let transfer_frame_end = transfer_frame_start + transfer_frame.len();

        if end_of_frame_primary_header_flag == EndOfFramePrimaryHeaderFlag::Truncated {
            self.buffer[transfer_frame_start..transfer_frame_end].copy_from_slice(transfer_frame);

            return Ok(Some(ChannelCodingRequest { data_unit: &self.buffer[transfer_frame_start..transfer_frame_end], repetitions }));
        }

        if self.physical_channel.presence_of_insert_zone && !self.insert_service_data_unit_supplied {
            return Err(AllFramesGenerationFunctionError::MissingInsertServiceDataUnit);
        }

        let minimum_transfer_frame_primary_header_start = transfer_frame_start;
        let minimum_transfer_frame_primary_header_end = minimum_transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM;

        let virtual_channel_frame_count_length = match TransferFramePrimaryHeader::new(&transfer_frame[minimum_transfer_frame_primary_header_start..minimum_transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.virtual_channel_frame_count_length(),
            Err(transfer_frame_primary_header_error) => return Err(AllFramesGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        let transfer_frame_primary_header_start = transfer_frame_start;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM + usize::from(virtual_channel_frame_count_length);
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + self.physical_channel.transfer_frame_insert_zone_length();
        let frame_error_control_field_length = self.physical_channel.frame_error_control_field_length();

        if transfer_frame_insert_zone_end + frame_error_control_field_length >= transfer_frame_end {
            return Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength);
        }

        let transfer_frame_remainder_start = transfer_frame_insert_zone_end;
        let transfer_frame_remainder_end = transfer_frame_end;
        let frame_error_control_field_start = transfer_frame_end - frame_error_control_field_length;
        let frame_error_control_field_end = transfer_frame_end;

        self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end].copy_from_slice(&transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end]);
        self.buffer[transfer_frame_insert_zone_start..transfer_frame_insert_zone_end].copy_from_slice(self.insert_service_data_unit_buffer);
        self.buffer[transfer_frame_remainder_start..transfer_frame_remainder_end].copy_from_slice(&transfer_frame[transfer_frame_remainder_start..transfer_frame_remainder_end]);

        if self.physical_channel.presence_of_frame_error_control {
            let (encoded_transfer_frame, frame_error_control_field) = self.buffer[transfer_frame_start..frame_error_control_field_end].split_at_mut(frame_error_control_field_start);

            let mut frame_error_control_field = match FrameErrorControlFieldMut::new(frame_error_control_field) {
                Ok(frame_error_control_field) => frame_error_control_field,
                Err(frame_error_control_field_error) => return Err(AllFramesGenerationFunctionError::FrameErrorControlFieldError(frame_error_control_field_error)),
            };

            frame_error_control_field.frame_error_control_field_encoding_procedure(encoded_transfer_frame);
        }

        Ok(Some(ChannelCodingRequest { data_unit: &self.buffer[transfer_frame_start..transfer_frame_end], repetitions }))
    }
}

#[cfg(test)]
mod test {
    use crate::function::ChannelCodingRequest;
    use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;
    use crate::function::all_frames_generation_function::AllFramesGenerationFunctionInput;
    use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
    use crate::function::managed_parameters::PhysicalChannelManagedParameters;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::physical_channel;

    fn all_frames_generation_function<'b>(physical_channel: PhysicalChannelManagedParameters<'static>, buffer: &'b mut [u8]) -> AllFramesGenerationFunction<'static, 'b> {
        match AllFramesGenerationFunction::new(physical_channel, buffer) {
            Ok(all_frames_generation_function) => all_frames_generation_function,
            Err(all_frames_generation_function_error) => panic!("invalid all frames generation function: {:?}", all_frames_generation_function_error),
        }
    }

    #[test]
    fn rejects_invalid_buffers() {
        let mut buffer = [0u8; 18];

        assert!(AllFramesGenerationFunction::new(physical_channel(TransferFrameType::FixedLength, 16, true), &mut buffer).is_ok());
        assert!(matches!(AllFramesGenerationFunction::new(physical_channel(TransferFrameType::FixedLength, 16, true), &mut buffer[..17]), Err(AllFramesGenerationFunctionError::InvalidTransferFrameBufferLength)));
        assert!(matches!(AllFramesGenerationFunction::new(physical_channel(TransferFrameType::FixedLength, 16, true), &mut buffer[..1]), Err(AllFramesGenerationFunctionError::InvalidTransferFrameBufferLength)));
    }

    #[test]
    fn generates_fixed_length_transfer_frames() {
        let mut buffer = [0u8; 18];
        let mut all_frames_generation_function = all_frames_generation_function(physical_channel(TransferFrameType::FixedLength, 16, true), &mut buffer);
        let transfer_frame = [0xC1, 0x23, 0x40, 0x20, 0x00, 0x0F, 0x81, 0x05, 0x00, 0x00, 0xE5, 0x01, 0x02, 0x03, 0x00, 0x00];

        assert_eq!(all_frames_generation_function.physical_channel(), physical_channel(TransferFrameType::FixedLength, 16, true));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::TransferFrame { transfer_frame: &transfer_frame, repetitions: None }), Err(AllFramesGenerationFunctionError::MissingInsertServiceDataUnit));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::InsertServiceDataUnit(&[0xAB])), Err(AllFramesGenerationFunctionError::InvalidInsertServiceDataUnitLength));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::InsertServiceDataUnit(&[0xAB, 0xCD])), Ok(None));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::TransferFrame { transfer_frame: &transfer_frame, repetitions: Some(2) }), Ok(Some(ChannelCodingRequest { data_unit: &[0xC1, 0x23, 0x40, 0x20, 0x00, 0x0F, 0x81, 0x05, 0xAB, 0xCD, 0xE5, 0x01, 0x02, 0x03, 0x09, 0x4A], repetitions: Some(2) })));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::TransferFrame { transfer_frame: &transfer_frame[..15], repetitions: None }), Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::ExternallyGeneratedTransferFrame { transfer_frame: &transfer_frame, repetitions: Some(1) }), Ok(Some(ChannelCodingRequest { data_unit: &transfer_frame, repetitions: Some(1) })));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::ExternallyGeneratedTransferFrame { transfer_frame: &transfer_frame[..15], repetitions: None }), Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength));
    }

    #[test]
    fn generates_variable_length_transfer_frames() {
        let mut buffer = [0u8; 16];
        let mut all_frames_generation_function = all_frames_generation_function(physical_channel(TransferFrameType::VariableLength, 16, false), &mut buffer);
        let transfer_frame = [0xC1, 0x23, 0x40, 0x20, 0x00, 0x0B, 0x81, 0x05, 0xE5, 0x01, 0x00, 0x00];
        let truncated_transfer_frame = [0xC1, 0x23, 0x40, 0x21, 0xE5, 0x01];

        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::InsertServiceDataUnit(&[0xAB, 0xCD])), Err(AllFramesGenerationFunctionError::InvalidInsertServiceDataUnitLength));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::TransferFrame { transfer_frame: &transfer_frame, repetitions: None }), Ok(Some(ChannelCodingRequest { data_unit: &[0xC1, 0x23, 0x40, 0x20, 0x00, 0x0B, 0x81, 0x05, 0xE5, 0x01, 0x59, 0x29], repetitions: None })));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::TransferFrame { transfer_frame: &truncated_transfer_frame, repetitions: None }), Ok(Some(ChannelCodingRequest { data_unit: &truncated_transfer_frame, repetitions: None })));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::TransferFrame { transfer_frame: &[0u8; 17], repetitions: None }), Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength));
    }
}
