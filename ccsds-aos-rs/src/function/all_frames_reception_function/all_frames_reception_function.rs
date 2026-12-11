pub use crate::function::all_frames_reception_function::AllFramesReceptionFunctionError;

use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::protocol_data_unit::aos_transfer_frame::aos_transfer_frame::AosTransferFrame;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;

/// CCSDS 732.0-B-5 - 4.3.7 All Frames Reception Function
pub struct AllFramesReceptionFunction<'c> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
    transfer_frame_layout: TransferFrameLayout,
    insert_service_data_unit_loss_flag: bool,
}

impl<'c> AllFramesReceptionFunction<'c> {
    /// CCSDS 732.0-B-5 - 4.3.7 All Frames Reception Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>) -> Result<Self, AllFramesReceptionFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(AllFramesReceptionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let transfer_frame_layout = match TransferFrameLayout::new(&physical_channel, None) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => return Err(AllFramesReceptionFunctionError::ManagedParametersError(managed_parameters_error)),
        };

        Ok(Self { physical_channel, transfer_frame_layout, insert_service_data_unit_loss_flag: false })
    }

    /// CCSDS 732.0-B-5 - 5.2 Managed Parameters for a Physical Channel
    pub fn physical_channel(&self) -> PhysicalChannelManagedParameters<'c> {
        self.physical_channel
    }

    /// CCSDS 732.0-B-5 - 5.2 Managed Parameters for a Physical Channel
    pub fn transfer_frame_length(&self) -> usize {
        self.physical_channel.transfer_frame_length
    }

    /// CCSDS 732.0-B-5 - 4.3.7.1 All Frames Reception Function
    pub fn receive<'a>(&self, transfer_frame: &'a mut [u8]) -> Result<&'a mut [u8], AllFramesReceptionFunctionError> {
        if transfer_frame.len() != self.physical_channel.transfer_frame_length {
            return Err(AllFramesReceptionFunctionError::InvalidTransferFrameLength);
        }

        if self.physical_channel.presence_of_frame_header_error_control {
            let transfer_frame_primary_header_start = 0usize;
            let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_layout.transfer_frame_primary_header_length;

            let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
                Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
                Err(transfer_frame_primary_header_error) => return Err(AllFramesReceptionFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
            };

            if let Err(transfer_frame_primary_header_error) = transfer_frame_primary_header.frame_header_error_control_decoding_procedure() {
                return Err(AllFramesReceptionFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
            }
        }

        if self.physical_channel.presence_of_frame_error_control {
            let aos_transfer_frame = match AosTransferFrame::new(transfer_frame, self.physical_channel.presence_of_frame_header_error_control, self.physical_channel.insert_zone_length(), false, true) {
                Ok(aos_transfer_frame) => aos_transfer_frame,
                Err(aos_transfer_frame_error) => return Err(AllFramesReceptionFunctionError::AosTransferFrameError(aos_transfer_frame_error)),
            };

            if aos_transfer_frame.frame_error_control_field_decoding_procedure() != 0 {
                return Err(AllFramesReceptionFunctionError::DetectedError);
            }
        }

        Ok(transfer_frame)
    }

    /// CCSDS 732.0-B-5 - 4.3.7.4 All Frames Reception Function
    pub fn insert_service_data_unit<'a>(&mut self, transfer_frame: &'a [u8]) -> Result<(&'a [u8], bool), AllFramesReceptionFunctionError> {
        if transfer_frame.len() != self.physical_channel.transfer_frame_length {
            return Err(AllFramesReceptionFunctionError::InvalidTransferFrameLength);
        }

        if !self.physical_channel.presence_of_insert_zone {
            return Err(AllFramesReceptionFunctionError::MissingInsertZone);
        }

        let transfer_frame_insert_zone_start = self.transfer_frame_layout.transfer_frame_primary_header_length;
        let transfer_frame_insert_zone_end = transfer_frame_insert_zone_start + self.transfer_frame_layout.transfer_frame_insert_zone_length;
        let insert_service_data_unit_loss_flag = self.insert_service_data_unit_loss_flag;

        self.insert_service_data_unit_loss_flag = false;

        Ok((&transfer_frame[transfer_frame_insert_zone_start..transfer_frame_insert_zone_end], insert_service_data_unit_loss_flag))
    }

    /// CCSDS 732.0-B-5 - 3.9.2.4 IN_SDU Loss Flag
    pub fn frame_loss_signal(&mut self) {
        self.insert_service_data_unit_loss_flag = true;
    }
}

#[cfg(test)]
mod test {
    use crate::function::all_frames_reception_function::AllFramesReceptionFunctionError;
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
    use crate::function::managed_parameters::PhysicalChannelManagedParameters;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FrameHeaderErrorControlError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;

    fn all_frames_reception_function(physical_channel: PhysicalChannelManagedParameters<'static>) -> AllFramesReceptionFunction<'static> {
        match AllFramesReceptionFunction::new(physical_channel) {
            Ok(all_frames_reception_function) => all_frames_reception_function,
            Err(all_frames_reception_function_error) => panic!("invalid all frames reception function: {:?}", all_frames_reception_function_error),
        }
    }

    #[test]
    fn rejects_invalid_managed_parameters() {
        assert!(AllFramesReceptionFunction::new(physical_channel(8)).is_ok());
        assert!(matches!(AllFramesReceptionFunction::new(physical_channel(7)), Err(AllFramesReceptionFunctionError::ManagedParametersError(_))));
    }

    #[test]
    fn detects_errors() {
        let all_frames_reception_function = all_frames_reception_function(physical_channel(8));
        let mut transfer_frame = [0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x83, 0xF1];

        assert_eq!(all_frames_reception_function.transfer_frame_length(), 8);
        assert_eq!(all_frames_reception_function.physical_channel(), physical_channel(8));
        assert_eq!(all_frames_reception_function.receive(&mut transfer_frame).map(|transfer_frame| transfer_frame.len()), Ok(8));
        assert_eq!(all_frames_reception_function.receive(&mut transfer_frame[..7]).map(|transfer_frame| transfer_frame.len()), Err(AllFramesReceptionFunctionError::InvalidTransferFrameLength));

        transfer_frame[3] = 0x01;

        assert_eq!(all_frames_reception_function.receive(&mut transfer_frame).map(|transfer_frame| transfer_frame.len()), Err(AllFramesReceptionFunctionError::DetectedError));
    }

    #[test]
    fn delivers_without_frame_error_control_field() {
        let all_frames_reception_function = all_frames_reception_function(PhysicalChannelManagedParameters { presence_of_frame_error_control: false, ..physical_channel(8) });
        let mut transfer_frame = [0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

        assert_eq!(all_frames_reception_function.receive(&mut transfer_frame).map(|transfer_frame| transfer_frame.len()), Ok(8));
    }

    #[test]
    fn corrects_frame_header_error_control() {
        let all_frames_reception_function = all_frames_reception_function(PhysicalChannelManagedParameters { presence_of_frame_header_error_control: true, presence_of_frame_error_control: false, ..physical_channel(10) });
        let mut encoded = [0b0110_1010, 0b1001_0101, 0x12, 0x34, 0x56, 0b1110_1001, 0x00, 0x00, 0xA0, 0xA1];

        match TransferFramePrimaryHeaderMut::new(&mut encoded[..8]) {
            Ok(mut transfer_frame_primary_header) => assert_eq!(transfer_frame_primary_header.frame_header_error_control_encoding_procedure(), Ok(())),
            Err(_) => panic!("invalid transfer frame primary header"),
        }

        let mut transfer_frame = encoded;

        transfer_frame[0] ^= 0x0F;
        transfer_frame[5] ^= 0xF0;

        assert_eq!(all_frames_reception_function.receive(&mut transfer_frame).map(|transfer_frame| &*transfer_frame), Ok(&encoded[..]));

        transfer_frame[0] ^= 0xFF;
        transfer_frame[1] ^= 0xFF;

        assert_eq!(all_frames_reception_function.receive(&mut transfer_frame).map(|transfer_frame| transfer_frame.len()), Err(AllFramesReceptionFunctionError::TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError::FrameHeaderErrorControlError(FrameHeaderErrorControlError::UncorrectableErrors))));
    }

    #[test]
    fn extracts_insert_service_data_units() {
        let mut all_frames_reception_function = all_frames_reception_function(PhysicalChannelManagedParameters { presence_of_insert_zone: true, insert_zone_length: 2, ..physical_channel(12) });
        let transfer_frame = [0x40, 0x41, 0x00, 0x00, 0x00, 0x00, 0x11, 0x22, 0xA0, 0xA1, 0x00, 0x00];

        assert_eq!(all_frames_reception_function.insert_service_data_unit(&transfer_frame), Ok((&[0x11, 0x22][..], false)));

        all_frames_reception_function.frame_loss_signal();

        assert_eq!(all_frames_reception_function.insert_service_data_unit(&transfer_frame), Ok((&[0x11, 0x22][..], true)));
        assert_eq!(all_frames_reception_function.insert_service_data_unit(&transfer_frame), Ok((&[0x11, 0x22][..], false)));
        assert_eq!(all_frames_reception_function.insert_service_data_unit(&transfer_frame[..11]), Err(AllFramesReceptionFunctionError::InvalidTransferFrameLength));
    }

    #[test]
    fn rejects_insert_service_data_units_without_insert_zone() {
        let mut all_frames_reception_function = all_frames_reception_function(physical_channel(8));

        assert_eq!(all_frames_reception_function.insert_service_data_unit(&[0x00; 8]), Err(AllFramesReceptionFunctionError::MissingInsertZone));
    }
}
