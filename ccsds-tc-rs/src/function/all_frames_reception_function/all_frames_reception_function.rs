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
    physical_channel: PhysicalChannelManagedParameters<'c>,
}

impl<'c> AllFramesReceptionFunction<'c> {
    /// CCSDS 232.0-B-4 - 4.4.9 All Frames Reception Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>) -> Result<Self, AllFramesReceptionFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(AllFramesReceptionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        Ok(Self { physical_channel })
    }

    /// CCSDS 232.0-B-4 - 5.1 Managed Parameters for a Physical Channel
    pub fn presence_of_frame_error_control(&self) -> bool {
        self.physical_channel.presence_of_frame_error_control
    }

    /// CCSDS 232.0-B-4 - 4.4.9 All Frames Reception Function
    pub fn receive<'a>(&self, data: &'a mut [u8]) -> ReceivedTransferFrames<'c, 'a> {
        ReceivedTransferFrames { physical_channel: self.physical_channel, data }
    }
}

/// CCSDS 232.0-B-4 - 4.4.9 All Frames Reception Function
pub struct ReceivedTransferFrames<'c, 'a> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
    data: &'a mut [u8],
}

impl<'c, 'a> ReceivedTransferFrames<'c, 'a> {
    /// CCSDS 232.0-B-4 - 4.4.9.2 Frame Delimiting and Fill Removal Procedure
    fn frame_delimiting_and_fill_removal_procedure(&mut self) -> Option<&'a mut [u8]> {
        let data = take(&mut self.data);

        if data.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH {
            return None;
        }

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        let frame_length = match TransferFramePrimaryHeader::new(&data[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.frame_length(),
            Err(_) => return None,
        };

        let transfer_frame_length = usize::from(frame_length) + 1;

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

    /// CCSDS 232.0-B-4 - 4.4.9.3 Frame Validation Check Procedure
    fn frame_validation_check_procedure(&self, transfer_frame: &[u8]) -> Result<(), AllFramesReceptionFunctionError> {
        if transfer_frame.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH {
            return Err(AllFramesReceptionFunctionError::TcTransferFrameError(TcTransferFrameError::InvalidLength));
        }

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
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

        Ok(())
    }
}

impl<'c, 'a> Iterator for ReceivedTransferFrames<'c, 'a> {
    type Item = Result<&'a mut [u8], AllFramesReceptionFunctionError>;

    /// CCSDS 232.0-B-4 - 4.4.9 All Frames Reception Function
    fn next(&mut self) -> Option<Self::Item> {
        let transfer_frame = match self.frame_delimiting_and_fill_removal_procedure() {
            Some(transfer_frame) => transfer_frame,
            None => return None,
        };

        match self.frame_validation_check_procedure(transfer_frame) {
            Ok(()) => Some(Ok(transfer_frame)),
            Err(all_frames_reception_function_error) => Some(Err(all_frames_reception_function_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::all_frames_reception_function::AllFramesReceptionFunctionError;
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::test::transfer_frame;

    fn function() -> AllFramesReceptionFunction<'static> {
        match AllFramesReceptionFunction::new(physical_channel(true)) {
            Ok(function) => function,
            Err(error) => panic!("{:?}", error),
        }
    }

    #[test]
    fn validates_managed_parameters() {
        let mut invalid_physical_channel = physical_channel(true);

        invalid_physical_channel.transfer_frame_version_number = 1;

        assert_eq!(AllFramesReceptionFunction::new(invalid_physical_channel), Err(AllFramesReceptionFunctionError::ManagedParametersError(ManagedParametersError::InvalidTransferFrameVersionNumber)));
    }

    #[test]
    fn delimits_and_validates_transfer_frames() {
        let function = function();
        let first = transfer_frame::<8>(0x2A, 1, true);
        let second = transfer_frame::<9>(0x2A, 2, true);
        let mut corrupted = transfer_frame::<8>(0x2A, 3, true);
        let unmanaged = transfer_frame::<8>(0x2B, 1, true);
        let mut data = [0u8; 40];

        corrupted[5] ^= 0xFF;

        let first_start = 0usize;
        let first_end = first_start + first.len();
        let second_start = first_end;
        let second_end = second_start + second.len();
        let corrupted_start = second_end;
        let corrupted_end = corrupted_start + corrupted.len();
        let unmanaged_start = corrupted_end;
        let unmanaged_end = unmanaged_start + unmanaged.len();

        data[first_start..first_end].copy_from_slice(&first);
        data[second_start..second_end].copy_from_slice(&second);
        data[corrupted_start..corrupted_end].copy_from_slice(&corrupted);
        data[unmanaged_start..unmanaged_end].copy_from_slice(&unmanaged);

        let mut transfer_frames = function.receive(&mut data);

        match transfer_frames.next() {
            Some(Ok(transfer_frame)) => assert_eq!(transfer_frame, &first[..]),
            other => panic!("{:?}", other.map(|result| result.map(|_| ()))),
        }

        match transfer_frames.next() {
            Some(Ok(transfer_frame)) => assert_eq!(transfer_frame, &second[..]),
            other => panic!("{:?}", other.map(|result| result.map(|_| ()))),
        }

        assert_eq!(transfer_frames.next().map(|result| result.map(|_| ())), Some(Err(AllFramesReceptionFunctionError::FrameErrorControlFieldMismatch)));
        assert_eq!(transfer_frames.next().map(|result| result.map(|_| ())), Some(Err(AllFramesReceptionFunctionError::UnexpectedMasterChannelIdentifier)));
        assert!(transfer_frames.next().is_none());
    }
}
