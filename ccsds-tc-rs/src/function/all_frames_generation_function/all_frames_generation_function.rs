use crate::function::ChannelCodingRequest;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

pub use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;

/// CCSDS 232.0-B-4 - 4.3.8 All Frames Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllFramesGenerationFunction<'c> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
}

impl<'c> AllFramesGenerationFunction<'c> {
    /// CCSDS 232.0-B-4 - 4.3.8 All Frames Generation Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>) -> Result<Self, AllFramesGenerationFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(AllFramesGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        Ok(Self { physical_channel })
    }

    /// CCSDS 232.0-B-4 - 4.3.8 All Frames Generation Function
    pub fn generate<'a>(&self, transfer_frame: &'a mut [u8], repetitions: Option<u32>) -> Result<ChannelCodingRequest<'a>, AllFramesGenerationFunctionError> {
        let frame_error_control_field_length = if self.physical_channel.presence_of_frame_error_control { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 };

        if transfer_frame.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + frame_error_control_field_length || transfer_frame.len() > self.physical_channel.maximum_transfer_frame_length || transfer_frame.len() > self.physical_channel.maximum_length_of_data_unit_given_to_the_coding_sublayer {
            return Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength);
        }

        if let Some(repetitions) = repetitions
            && repetitions > self.physical_channel.maximum_value_for_the_repetitions_parameter_to_the_coding_sublayer
        {
            return Err(AllFramesGenerationFunctionError::InvalidRepetitions);
        }

        if self.physical_channel.presence_of_frame_error_control {
            let frame_error_control_field_start = transfer_frame.len() - FRAME_ERROR_CONTROL_FIELD_LENGTH;

            let (encoded, frame_error_control_field) = match transfer_frame.split_at_mut_checked(frame_error_control_field_start) {
                Some(buffers) => buffers,
                None => return Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength),
            };

            let mut frame_error_control_field = match FrameErrorControlFieldMut::new(frame_error_control_field) {
                Ok(frame_error_control_field) => frame_error_control_field,
                Err(_) => return Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength),
            };

            frame_error_control_field.frame_error_control_field_encoding_procedure(encoded);
        }

        Ok(ChannelCodingRequest { data_unit: transfer_frame, repetitions })
    }
}

#[cfg(test)]
mod test {
    use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
    use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunctionError;
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;

    fn frame_error_control_field_decoding_procedure(transfer_frame: &[u8]) -> u16 {
        match TcTransferFrame::new(transfer_frame, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame.frame_error_control_field_decoding_procedure(),
            Err(_) => panic!("invalid tc transfer frame"),
        }
    }

    fn all_frames_generation_function(presence_of_frame_error_control: bool) -> AllFramesGenerationFunction<'static> {
        match AllFramesGenerationFunction::new(physical_channel(presence_of_frame_error_control)) {
            Ok(all_frames_generation_function) => all_frames_generation_function,
            Err(_) => panic!("invalid physical channel"),
        }
    }

    #[test]
    fn encodes_frame_error_control_field() {
        let all_frames_generation_function = all_frames_generation_function(true);
        let mut transfer_frame = [0x00, 0x2A, 0x04, 0x07, 0x00, 0xAB, 0x00, 0x00];

        let channel_coding_request = match all_frames_generation_function.generate(&mut transfer_frame, Some(2)) {
            Ok(channel_coding_request) => channel_coding_request,
            Err(error) => panic!("{:?}", error),
        };

        assert_eq!(channel_coding_request.data_unit.len(), 8);
        assert_eq!(channel_coding_request.repetitions, Some(2));
        assert_eq!(frame_error_control_field_decoding_procedure(&transfer_frame), 0);
    }

    #[test]
    fn generates_without_frame_error_control_field() {
        let all_frames_generation_function = all_frames_generation_function(false);
        let mut transfer_frame = [0x00, 0x2A, 0x04, 0x05, 0x00, 0xAB];

        let channel_coding_request = match all_frames_generation_function.generate(&mut transfer_frame, None) {
            Ok(channel_coding_request) => channel_coding_request,
            Err(error) => panic!("{:?}", error),
        };

        assert_eq!(channel_coding_request.data_unit, &[0x00, 0x2A, 0x04, 0x05, 0x00, 0xAB]);
        assert_eq!(channel_coding_request.repetitions, None);
    }

    #[test]
    fn rejects_invalid_requests() {
        let all_frames_generation_function = all_frames_generation_function(true);
        let mut transfer_frame = [0x00, 0x2A, 0x04, 0x07, 0x00, 0xAB, 0x00, 0x00];
        let mut short_transfer_frame = [0u8; 6];

        assert_eq!(all_frames_generation_function.generate(&mut transfer_frame, Some(4)), Err(AllFramesGenerationFunctionError::InvalidRepetitions));
        assert_eq!(all_frames_generation_function.generate(&mut short_transfer_frame, None), Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength));

        let mut invalid_physical_channel = physical_channel(true);

        invalid_physical_channel.transfer_frame_version_number = 1;

        assert_eq!(AllFramesGenerationFunction::new(invalid_physical_channel), Err(AllFramesGenerationFunctionError::ManagedParametersError(ManagedParametersError::InvalidTransferFrameVersionNumber)));
    }
}
