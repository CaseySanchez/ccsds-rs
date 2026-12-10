use core::mem::take;

use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;
use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;

pub use crate::function::all_frames_reception_function::AllFramesReceptionFunctionError;

/// CCSDS 232.0-B-4 - 4.4.9 All Frames Reception Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllFramesReceptionFunction<'c> {
    pub physical_channel: PhysicalChannelManagedParameters<'c>,
}

impl<'c> AllFramesReceptionFunction<'c> {
    /// CCSDS 232.0-B-4 - 4.4.9 All Frames Reception Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>) -> Result<Self, AllFramesReceptionFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(AllFramesReceptionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        Ok(Self { physical_channel })
    }

    /// CCSDS 232.0-B-4 - 4.4.9.2 Frame Delimiting and Fill Removal Procedure
    pub fn frame_delimiting_and_fill_removal_procedure<'a>(&self, data: &'a mut [u8]) -> DelimitedTransferFrames<'a> {
        DelimitedTransferFrames { data }
    }

    /// CCSDS 232.0-B-4 - 4.4.9.3 Frame Validation Check Procedure
    pub fn frame_validation_check_procedure<'a>(&self, transfer_frame: &'a [u8]) -> Result<TcTransferFrame<'a>, AllFramesReceptionFunctionError> {
        if transfer_frame.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH {
            return Err(AllFramesReceptionFunctionError::TcTransferFrameError(TcTransferFrameError::InvalidLength));
        }

        let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&transfer_frame[..TRANSFER_FRAME_PRIMARY_HEADER_LENGTH]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(AllFramesReceptionFunctionError::TcTransferFrameError(TcTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error))),
        };

        if transfer_frame_primary_header.transfer_frame_version_number() != self.physical_channel.transfer_frame_version_number {
            return Err(AllFramesReceptionFunctionError::UnexpectedTransferFrameVersionNumber);
        }

        if !self.physical_channel.valid_spacecraft_identifiers.contains(&transfer_frame_primary_header.spacecraft_identifier()) {
            return Err(AllFramesReceptionFunctionError::UnexpectedMasterChannelIdentifier);
        }

        if transfer_frame.len() > self.physical_channel.maximum_transfer_frame_length {
            return Err(AllFramesReceptionFunctionError::InconsistentTransferFramePrimaryHeader);
        }

        let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, self.physical_channel.presence_of_frame_error_control) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(tc_transfer_frame_error) => return Err(AllFramesReceptionFunctionError::TcTransferFrameError(tc_transfer_frame_error)),
        };

        if let Err(tc_transfer_frame_error) = tc_transfer_frame.validate() {
            return Err(AllFramesReceptionFunctionError::TcTransferFrameError(tc_transfer_frame_error));
        }

        if self.physical_channel.presence_of_frame_error_control && tc_transfer_frame.frame_error_control_field_decoding_procedure() != 0 {
            return Err(AllFramesReceptionFunctionError::FrameErrorControlFieldMismatch);
        }

        Ok(tc_transfer_frame)
    }
}

/// CCSDS 232.0-B-4 - 4.4.9.2 Frame Delimiting and Fill Removal Procedure
pub struct DelimitedTransferFrames<'a> {
    data: &'a mut [u8],
}

impl<'a> Iterator for DelimitedTransferFrames<'a> {
    type Item = &'a mut [u8];

    /// CCSDS 232.0-B-4 - 4.4.9.2 Frame Delimiting and Fill Removal Procedure
    fn next(&mut self) -> Option<Self::Item> {
        let data = take(&mut self.data);

        if data.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH {
            return None;
        }

        let transfer_frame_length = match TransferFramePrimaryHeader::new(&data[..TRANSFER_FRAME_PRIMARY_HEADER_LENGTH]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.frame_length() as usize + 1,
            Err(_) => return None,
        };

        if transfer_frame_length < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH {
            return None;
        }

        match data.split_at_mut_checked(transfer_frame_length) {
            Some((transfer_frame, remainder)) => {
                self.data = remainder;

                Some(transfer_frame)
            },
            None => None,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunctionError;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;
    use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

    fn all_frames_reception_function(presence_of_frame_error_control: bool) -> AllFramesReceptionFunction<'static> {
        match AllFramesReceptionFunction::new(physical_channel(presence_of_frame_error_control)) {
            Ok(all_frames_reception_function) => all_frames_reception_function,
            Err(_) => panic!("invalid physical channel"),
        }
    }

    #[test]
    fn delimits_frames_and_removes_fill() {
        let all_frames_reception_function = all_frames_reception_function(false);
        let mut data = [0x00, 0x2A, 0x04, 0x05, 0x00, 0xAA, 0x00, 0x2A, 0x08, 0x06, 0x01, 0xBB, 0xCC, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55];
        let mut transfer_frames = all_frames_reception_function.frame_delimiting_and_fill_removal_procedure(&mut data);

        assert_eq!(transfer_frames.next().map(|transfer_frame| transfer_frame.len()), Some(6));
        assert_eq!(transfer_frames.next().map(|transfer_frame| transfer_frame.len()), Some(7));
        assert_eq!(transfer_frames.next(), None);
    }

    #[test]
    fn discards_truncated_frames() {
        let all_frames_reception_function = all_frames_reception_function(false);
        let mut data = [0x00, 0x2A, 0x04, 0x09, 0x00, 0xAA];
        let mut transfer_frames = all_frames_reception_function.frame_delimiting_and_fill_removal_procedure(&mut data);

        assert_eq!(transfer_frames.next(), None);
    }

    #[test]
    fn performs_frame_validation_checks() {
        let all_frames_reception_function = all_frames_reception_function(true);
        let mut transfer_frame = [0x00, 0x2A, 0x04, 0x07, 0x00, 0xAA, 0x00, 0x00];
        let frame_error_control_field_start = 6usize;
        let (encoded, frame_error_control_field) = transfer_frame.split_at_mut(frame_error_control_field_start);

        match FrameErrorControlFieldMut::new(frame_error_control_field) {
            Ok(mut frame_error_control_field) => frame_error_control_field.frame_error_control_field_encoding_procedure(encoded),
            Err(_) => panic!("invalid frame error control field"),
        }

        assert!(all_frames_reception_function.frame_validation_check_procedure(&transfer_frame).is_ok());

        let mut corrupted = transfer_frame;

        corrupted[5] ^= 0x01;

        assert!(matches!(all_frames_reception_function.frame_validation_check_procedure(&corrupted), Err(AllFramesReceptionFunctionError::FrameErrorControlFieldMismatch)));

        let mut unexpected_version = transfer_frame;

        unexpected_version[0] |= 0b0100_0000;

        assert!(matches!(all_frames_reception_function.frame_validation_check_procedure(&unexpected_version), Err(AllFramesReceptionFunctionError::UnexpectedTransferFrameVersionNumber)));

        let mut unexpected_spacecraft = transfer_frame;

        unexpected_spacecraft[1] = 0x2B;

        assert!(matches!(all_frames_reception_function.frame_validation_check_procedure(&unexpected_spacecraft), Err(AllFramesReceptionFunctionError::UnexpectedMasterChannelIdentifier)));

        let mut reserved_flags = transfer_frame;

        reserved_flags[0] |= 0b0001_0000;

        assert!(matches!(all_frames_reception_function.frame_validation_check_procedure(&reserved_flags), Err(AllFramesReceptionFunctionError::TcTransferFrameError(TcTransferFrameError::TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError::ReservedBypassFlagAndControlCommandFlag)))));

        let mut inconsistent_length = transfer_frame;

        inconsistent_length[3] = 0x06;

        assert!(matches!(all_frames_reception_function.frame_validation_check_procedure(&inconsistent_length), Err(AllFramesReceptionFunctionError::TcTransferFrameError(TcTransferFrameError::InvalidFrameLength))));
    }
}
