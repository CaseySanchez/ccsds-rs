pub use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;
pub use crate::function::all_frames_generation_function::AllFramesGenerationFunctionInput;

use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;

/// CCSDS 732.0-B-5 - 4.2.7 All Frames Generation Function
pub struct AllFramesGenerationFunction<'c, 'b> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
    transfer_frame_layout: TransferFrameLayout,
    insert_service_data_unit_supplied: bool,
    buffer: &'b mut [u8],
}

impl<'c, 'b> AllFramesGenerationFunction<'c, 'b> {
    /// CCSDS 732.0-B-5 - 4.2.7 All Frames Generation Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, buffer: &'b mut [u8]) -> Result<Self, AllFramesGenerationFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(AllFramesGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let transfer_frame_layout = match TransferFrameLayout::new(&physical_channel, None) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => return Err(AllFramesGenerationFunctionError::ManagedParametersError(managed_parameters_error)),
        };

        if buffer.len() != physical_channel.transfer_frame_length {
            return Err(AllFramesGenerationFunctionError::InvalidTransferFrameBufferLength);
        }

        Ok(Self { physical_channel, transfer_frame_layout, insert_service_data_unit_supplied: false, buffer })
    }

    /// CCSDS 732.0-B-5 - 5.2 Managed Parameters for a Physical Channel
    pub fn physical_channel(&self) -> PhysicalChannelManagedParameters<'c> {
        self.physical_channel
    }

    /// CCSDS 732.0-B-5 - 4.2.7.1 All Frames Generation Function
    pub fn generate(&mut self, all_frames_generation_function_input: AllFramesGenerationFunctionInput<'_>) -> Result<Option<&[u8]>, AllFramesGenerationFunctionError> {
        match all_frames_generation_function_input {
            AllFramesGenerationFunctionInput::InsertServiceDataUnit(insert_service_data_unit) => self.insert_service_data_unit(insert_service_data_unit),
            AllFramesGenerationFunctionInput::TransferFrame(transfer_frame) => self.transfer_frame(transfer_frame),
            AllFramesGenerationFunctionInput::ExternallyGeneratedTransferFrame(transfer_frame) => {
                if transfer_frame.len() != self.physical_channel.transfer_frame_length {
                    return Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength);
                }

                self.buffer.copy_from_slice(transfer_frame);

                Ok(Some(self.buffer))
            },
        }
    }

    /// CCSDS 732.0-B-5 - 4.2.7.2 All Frames Generation Function
    fn insert_service_data_unit(&mut self, insert_service_data_unit: &[u8]) -> Result<Option<&[u8]>, AllFramesGenerationFunctionError> {
        if self.physical_channel.insert_zone_length() != Some(insert_service_data_unit.len()) {
            return Err(AllFramesGenerationFunctionError::InvalidInsertServiceDataUnitLength);
        }

        let transfer_frame_insert_zone_start = self.transfer_frame_layout.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + self.transfer_frame_layout.transfer_frame_insert_zone_length;

        self.buffer[transfer_frame_insert_zone_start..transfer_frame_insert_zone_end].copy_from_slice(insert_service_data_unit);
        self.insert_service_data_unit_supplied = true;

        Ok(None)
    }

    /// CCSDS 732.0-B-5 - 4.2.7.1 All Frames Generation Function
    fn transfer_frame(&mut self, transfer_frame: &[u8]) -> Result<Option<&[u8]>, AllFramesGenerationFunctionError> {
        if transfer_frame.len() != self.physical_channel.transfer_frame_length {
            return Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength);
        }

        if self.physical_channel.presence_of_insert_zone && !self.insert_service_data_unit_supplied {
            return Err(AllFramesGenerationFunctionError::MissingInsertServiceDataUnit);
        }

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_layout.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_start = transfer_frame_primary_header_end;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + self.transfer_frame_layout.transfer_frame_insert_zone_length;
        let transfer_frame_remainder_start = transfer_frame_insert_zone_end;
        let transfer_frame_remainder_end = transfer_frame.len();

        self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end].copy_from_slice(&transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end]);
        self.buffer[transfer_frame_remainder_start..transfer_frame_remainder_end].copy_from_slice(&transfer_frame[transfer_frame_remainder_start..transfer_frame_remainder_end]);

        if self.physical_channel.presence_of_frame_header_error_control {
            let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut self.buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
                Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
                Err(transfer_frame_primary_header_error) => return Err(AllFramesGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
            };

            if let Err(transfer_frame_primary_header_error) = transfer_frame_primary_header.frame_header_error_control_encoding_procedure() {
                return Err(AllFramesGenerationFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
            }
        }

        if self.physical_channel.presence_of_frame_error_control {
            let frame_error_control_field_start = self.transfer_frame_layout.transfer_frame_length - self.transfer_frame_layout.frame_error_control_field_length;

            let (encoded_transfer_frame, frame_error_control_field) = self.buffer.split_at_mut(frame_error_control_field_start);

            let mut frame_error_control_field = match FrameErrorControlFieldMut::new(frame_error_control_field) {
                Ok(frame_error_control_field) => frame_error_control_field,
                Err(frame_error_control_field_error) => return Err(AllFramesGenerationFunctionError::FrameErrorControlFieldError(frame_error_control_field_error)),
            };

            frame_error_control_field.frame_error_control_field_encoding_procedure(encoded_transfer_frame);
        }

        Ok(Some(self.buffer))
    }
}

#[cfg(test)]
mod test {
    use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;
    use crate::function::all_frames_generation_function::AllFramesGenerationFunctionInput;
    use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
    use crate::function::managed_parameters::PhysicalChannelManagedParameters;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;

    fn all_frames_generation_function<'b>(physical_channel: PhysicalChannelManagedParameters<'static>, buffer: &'b mut [u8]) -> AllFramesGenerationFunction<'static, 'b> {
        match AllFramesGenerationFunction::new(physical_channel, buffer) {
            Ok(all_frames_generation_function) => all_frames_generation_function,
            Err(all_frames_generation_function_error) => panic!("invalid all frames generation function: {:?}", all_frames_generation_function_error),
        }
    }

    #[test]
    fn rejects_invalid_managed_parameters() {
        let mut buffer = [0u8; 16];

        assert!(AllFramesGenerationFunction::new(physical_channel(16), &mut buffer).is_ok());
        assert!(matches!(AllFramesGenerationFunction::new(physical_channel(16), &mut buffer[..15]), Err(AllFramesGenerationFunctionError::InvalidTransferFrameBufferLength)));
        assert!(matches!(AllFramesGenerationFunction::new(physical_channel(7), &mut buffer[..7]), Err(AllFramesGenerationFunctionError::ManagedParametersError(_))));
    }

    #[test]
    fn encodes_frame_error_control_field() {
        let mut buffer = [0u8; 8];
        let mut all_frames_generation_function = all_frames_generation_function(physical_channel(8), &mut buffer);

        assert_eq!(all_frames_generation_function.physical_channel(), physical_channel(8));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::TransferFrame(&[0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00])), Ok(Some(&[0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x83, 0xF1][..])));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::TransferFrame(&[0x00; 7])), Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength));
    }

    #[test]
    fn omits_frame_error_control_field() {
        let mut buffer = [0u8; 8];
        let mut all_frames_generation_function = all_frames_generation_function(PhysicalChannelManagedParameters { presence_of_frame_error_control: false, ..physical_channel(8) }, &mut buffer);

        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::TransferFrame(&[0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01])), Ok(Some(&[0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01][..])));
    }

    #[test]
    fn encodes_frame_header_error_control() {
        let mut buffer = [0u8; 10];
        let mut all_frames_generation_function = all_frames_generation_function(PhysicalChannelManagedParameters { presence_of_frame_header_error_control: true, presence_of_frame_error_control: false, ..physical_channel(10) }, &mut buffer);
        let mut expected = [0b0110_1010, 0b1001_0101, 0x12, 0x34, 0x56, 0b1110_1001, 0x00, 0x00];

        match TransferFramePrimaryHeaderMut::new(&mut expected) {
            Ok(mut transfer_frame_primary_header) => assert_eq!(transfer_frame_primary_header.frame_header_error_control_encoding_procedure(), Ok(())),
            Err(_) => panic!("invalid transfer frame primary header"),
        }

        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::TransferFrame(&[0b0110_1010, 0b1001_0101, 0x12, 0x34, 0x56, 0b1110_1001, 0x00, 0x00, 0xA0, 0xA1])), Ok(Some(&[0b0110_1010, 0b1001_0101, 0x12, 0x34, 0x56, 0b1110_1001, expected[6], expected[7], 0xA0, 0xA1][..])));
    }

    #[test]
    fn inserts_insert_service_data_units() {
        let mut buffer = [0u8; 10];
        let mut all_frames_generation_function = all_frames_generation_function(PhysicalChannelManagedParameters { presence_of_insert_zone: true, insert_zone_length: 2, presence_of_frame_error_control: false, ..physical_channel(10) }, &mut buffer);
        let transfer_frame = [0x40, 0x41, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xA0, 0xA1];

        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::TransferFrame(&transfer_frame)), Err(AllFramesGenerationFunctionError::MissingInsertServiceDataUnit));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::InsertServiceDataUnit(&[0x11; 3])), Err(AllFramesGenerationFunctionError::InvalidInsertServiceDataUnitLength));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::InsertServiceDataUnit(&[0x11, 0x22])), Ok(None));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::TransferFrame(&transfer_frame)), Ok(Some(&[0x40, 0x41, 0x00, 0x00, 0x00, 0x00, 0x11, 0x22, 0xA0, 0xA1][..])));
    }

    #[test]
    fn rejects_insert_service_data_units_without_insert_zone() {
        let mut buffer = [0u8; 8];
        let mut all_frames_generation_function = all_frames_generation_function(physical_channel(8), &mut buffer);

        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::InsertServiceDataUnit(&[0x11])), Err(AllFramesGenerationFunctionError::InvalidInsertServiceDataUnitLength));
    }

    #[test]
    fn bypasses_error_control_encoding_for_externally_generated_transfer_frames() {
        let mut buffer = [0u8; 10];
        let mut all_frames_generation_function = all_frames_generation_function(PhysicalChannelManagedParameters { presence_of_frame_header_error_control: true, ..physical_channel(10) }, &mut buffer);

        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::ExternallyGeneratedTransferFrame(&[0x40, 0x41, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00])), Ok(Some(&[0x40, 0x41, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00][..])));
        assert_eq!(all_frames_generation_function.generate(AllFramesGenerationFunctionInput::ExternallyGeneratedTransferFrame(&[0x00; 9])), Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength));
    }
}
