pub use crate::function::all_frames_reception_function::AllFramesReceptionFunctionError;

use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;

/// CCSDS 132.0-B-3 - 4.3.7 All Frames Reception Function
pub struct AllFramesReceptionFunction<'c> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
}

impl<'c> AllFramesReceptionFunction<'c> {
    /// CCSDS 132.0-B-3 - 4.3.7 All Frames Reception Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>) -> Result<Self, AllFramesReceptionFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(AllFramesReceptionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        Ok(Self { physical_channel })
    }

    /// CCSDS 132.0-B-3 - 5.1 Managed Parameters for a Physical Channel
    pub fn transfer_frame_length(&self) -> usize {
        self.physical_channel.transfer_frame_length
    }

    /// CCSDS 132.0-B-3 - 5.1 Managed Parameters for a Physical Channel
    pub fn presence_of_frame_error_control(&self) -> bool {
        self.physical_channel.presence_of_frame_error_control
    }

    /// CCSDS 132.0-B-3 - 4.3.7.2 All Frames Reception Function
    pub fn receive<'a>(&self, transfer_frame: &'a mut [u8]) -> Result<&'a mut [u8], AllFramesReceptionFunctionError> {
        if transfer_frame.len() != self.physical_channel.transfer_frame_length {
            return Err(AllFramesReceptionFunctionError::InvalidTransferFrameLength);
        }

        if self.physical_channel.presence_of_frame_error_control {
            let tm_transfer_frame = match TmTransferFrame::new(transfer_frame, true) {
                Ok(tm_transfer_frame) => tm_transfer_frame,
                Err(tm_transfer_frame_error) => return Err(AllFramesReceptionFunctionError::TmTransferFrameError(tm_transfer_frame_error)),
            };

            if tm_transfer_frame.frame_error_control_field_decoding_procedure() != 0 {
                return Err(AllFramesReceptionFunctionError::DetectedError);
            }
        }

        Ok(transfer_frame)
    }
}

#[cfg(test)]
mod test {
    use crate::function::all_frames_reception_function::AllFramesReceptionFunctionError;
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
    use crate::function::managed_parameters::PhysicalChannelManagedParameters;
    use crate::function::managed_parameters::test::physical_channel;

    #[test]
    fn rejects_invalid_managed_parameters() {
        assert!(AllFramesReceptionFunction::new(physical_channel(8)).is_ok());
        assert!(matches!(AllFramesReceptionFunction::new(physical_channel(7)), Err(AllFramesReceptionFunctionError::ManagedParametersError(_))));
    }

    #[test]
    fn detects_errors() {
        let all_frames_reception_function = match AllFramesReceptionFunction::new(physical_channel(8)) {
            Ok(all_frames_reception_function) => all_frames_reception_function,
            Err(all_frames_reception_function_error) => panic!("invalid all frames reception function: {:?}", all_frames_reception_function_error),
        };

        let mut transfer_frame = [0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x83, 0xF1];

        assert!(all_frames_reception_function.presence_of_frame_error_control());
        assert_eq!(all_frames_reception_function.transfer_frame_length(), 8);
        assert_eq!(all_frames_reception_function.receive(&mut transfer_frame).map(|transfer_frame| transfer_frame.len()), Ok(8));
        assert_eq!(all_frames_reception_function.receive(&mut transfer_frame[..7]).map(|transfer_frame| transfer_frame.len()), Err(AllFramesReceptionFunctionError::InvalidTransferFrameLength));

        transfer_frame[3] = 0x01;

        assert_eq!(all_frames_reception_function.receive(&mut transfer_frame).map(|transfer_frame| transfer_frame.len()), Err(AllFramesReceptionFunctionError::DetectedError));
    }

    #[test]
    fn delivers_without_frame_error_control_field() {
        let all_frames_reception_function = match AllFramesReceptionFunction::new(PhysicalChannelManagedParameters { presence_of_frame_error_control: false, ..physical_channel(8) }) {
            Ok(all_frames_reception_function) => all_frames_reception_function,
            Err(all_frames_reception_function_error) => panic!("invalid all frames reception function: {:?}", all_frames_reception_function_error),
        };

        let mut transfer_frame = [0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

        assert!(!all_frames_reception_function.presence_of_frame_error_control());
        assert_eq!(all_frames_reception_function.receive(&mut transfer_frame).map(|transfer_frame| transfer_frame.len()), Ok(8));
    }
}
