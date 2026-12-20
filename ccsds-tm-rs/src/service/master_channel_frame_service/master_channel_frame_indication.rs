use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;
use crate::service::MasterChannelIdentifier;
use crate::service::ServiceError;

/// CCSDS 132.0-B-3 - 3.10.3.3 MCF.indication
pub struct MasterChannelFrameIndication<TmTransferFrameBuffer> {
    pub frame: TmTransferFrameBuffer,
    pub master_channel_identifier: MasterChannelIdentifier,
    pub frame_loss_flag: Option<bool>,
}

impl<TmTransferFrameBuffer: AsRef<[u8]>> MasterChannelFrameIndication<TmTransferFrameBuffer> {
    /// CCSDS 132.0-B-3 - 3.10.3.3 MCF.indication
    pub fn new(frame: TmTransferFrameBuffer, master_channel_identifier: MasterChannelIdentifier, frame_loss_flag: Option<bool>, presence_of_frame_error_control_field: bool) -> Result<Self, ServiceError> {
        let tm_transfer_frame = match TmTransferFrame::new(frame.as_ref(), presence_of_frame_error_control_field) {
            Ok(tm_transfer_frame) => tm_transfer_frame,
            Err(tm_transfer_frame_error) => return Err(ServiceError::TmTransferFrameError(tm_transfer_frame_error)),
        };

        if let Err(tm_transfer_frame_error) = tm_transfer_frame.validate() {
            return Err(ServiceError::TmTransferFrameError(tm_transfer_frame_error));
        }

        Ok(Self { frame, master_channel_identifier, frame_loss_flag })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::TmTransferFrameError;
    use crate::service::ServiceError;
    use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
    use crate::service::test::master_channel_identifier;

    #[test]
    fn validates_frame() {
        let buffer = [0x00, 0x12, 0x00, 0x00, 0b0001_1000, 0x00, 0xAA];

        match MasterChannelFrameIndication::new(&buffer, master_channel_identifier(1), None, false) {
            Ok(master_channel_frame_indication) => {
                assert_eq!(master_channel_frame_indication.frame, &buffer);
                assert_eq!(master_channel_frame_indication.master_channel_identifier, master_channel_identifier(1));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        let mut invalid_buffer = buffer;

        invalid_buffer[0] ^= 0b1000_0000;

        assert!(matches!(MasterChannelFrameIndication::new(&[], master_channel_identifier(1), None, false), Err(ServiceError::TmTransferFrameError(TmTransferFrameError::InvalidLength))));
        assert!(matches!(MasterChannelFrameIndication::new(&invalid_buffer, master_channel_identifier(1), None, false), Err(ServiceError::TmTransferFrameError(TmTransferFrameError::TransferFramePrimaryHeaderError(_)))));
    }
}
