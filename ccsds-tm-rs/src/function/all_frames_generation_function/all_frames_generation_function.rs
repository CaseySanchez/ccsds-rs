pub use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;

use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;

/// CCSDS 132.0-B-3 - 4.2.7 All Frames Generation Function
pub struct AllFramesGenerationFunction<'c, 'b> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
    buffer: &'b mut [u8],
}

impl<'c, 'b> AllFramesGenerationFunction<'c, 'b> {
    /// CCSDS 132.0-B-3 - 4.2.7 All Frames Generation Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, buffer: &'b mut [u8]) -> Result<Self, AllFramesGenerationFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(AllFramesGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if buffer.len() != physical_channel.transfer_frame_length {
            return Err(AllFramesGenerationFunctionError::InvalidTransferFrameBufferLength);
        }

        Ok(Self { physical_channel, buffer })
    }

    /// CCSDS 132.0-B-3 - 4.2.7.2 All Frames Generation Function
    pub fn generate(&mut self, transfer_frame: &[u8]) -> Result<&[u8], AllFramesGenerationFunctionError> {
        if transfer_frame.len() != self.physical_channel.transfer_frame_length {
            return Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength);
        }

        self.buffer.copy_from_slice(transfer_frame);

        if self.physical_channel.presence_of_frame_error_control {
            let transfer_frame_length = self.buffer.len();
            let frame_error_control_field_start = transfer_frame_length - self.physical_channel.frame_error_control_field_length();

            let (encoded_transfer_frame, frame_error_control_field) = self.buffer.split_at_mut(frame_error_control_field_start);

            let mut frame_error_control_field = match FrameErrorControlFieldMut::new(frame_error_control_field) {
                Ok(frame_error_control_field) => frame_error_control_field,
                Err(frame_error_control_field_error) => return Err(AllFramesGenerationFunctionError::FrameErrorControlFieldError(frame_error_control_field_error)),
            };

            frame_error_control_field.frame_error_control_field_encoding_procedure(encoded_transfer_frame);
        }

        Ok(self.buffer)
    }
}

#[cfg(test)]
mod test {
    use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;
    use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
    use crate::function::managed_parameters::PhysicalChannelManagedParameters;
    use crate::function::managed_parameters::test::physical_channel;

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

        let mut all_frames_generation_function = match AllFramesGenerationFunction::new(physical_channel(8), &mut buffer) {
            Ok(all_frames_generation_function) => all_frames_generation_function,
            Err(all_frames_generation_function_error) => panic!("invalid all frames generation function: {:?}", all_frames_generation_function_error),
        };

        assert_eq!(all_frames_generation_function.generate(&[0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]), Ok(&[0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x83, 0xF1][..]));
        assert_eq!(all_frames_generation_function.generate(&[0x00; 7]), Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength));
    }

    #[test]
    fn omits_frame_error_control_field() {
        let mut buffer = [0u8; 8];

        let mut all_frames_generation_function = match AllFramesGenerationFunction::new(PhysicalChannelManagedParameters { presence_of_frame_error_control: false, ..physical_channel(8) }, &mut buffer) {
            Ok(all_frames_generation_function) => all_frames_generation_function,
            Err(all_frames_generation_function_error) => panic!("invalid all frames generation function: {:?}", all_frames_generation_function_error),
        };

        assert_eq!(all_frames_generation_function.generate(&[0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01]), Ok(&[0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01][..]));
    }
}
