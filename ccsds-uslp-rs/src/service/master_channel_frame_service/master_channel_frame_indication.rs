use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame::UslpTransferFrame;
use crate::service::MasterChannelIdentifier;
use crate::service::ServiceError;

/// CCSDS 732.1-B-3 - 3.10.3.3 MCF.indication
pub struct MasterChannelFrameIndication<UslpTransferFrameBuffer> {
    pub frame: UslpTransferFrameBuffer,
    pub master_channel_identifier: MasterChannelIdentifier,
    pub frame_loss_flag: Option<bool>,
}

impl<UslpTransferFrameBuffer: AsRef<[u8]>> MasterChannelFrameIndication<UslpTransferFrameBuffer> {
    /// CCSDS 732.1-B-3 - 3.10.3.3 MCF.indication
    pub fn new(frame: UslpTransferFrameBuffer, master_channel_identifier: MasterChannelIdentifier, frame_loss_flag: Option<bool>, insert_zone_length: Option<usize>, presence_of_frame_error_control: bool) -> Result<Self, ServiceError> {
        let uslp_transfer_frame = match UslpTransferFrame::new(frame.as_ref(), insert_zone_length, presence_of_frame_error_control) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame,
            Err(uslp_transfer_frame_error) => return Err(ServiceError::UslpTransferFrameError(uslp_transfer_frame_error)),
        };

        if let Err(uslp_transfer_frame_error) = uslp_transfer_frame.validate() {
            return Err(ServiceError::UslpTransferFrameError(uslp_transfer_frame_error));
        }

        Ok(Self { frame, master_channel_identifier, frame_loss_flag })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::UslpTransferFrameError;
    use crate::service::ServiceError;
    use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
    use crate::service::test::master_channel_identifier;

    const FRAME: [u8; 9] = [0xC0, 0x01, 0x00, 0x40, 0x00, 0x08, 0x80, 0xE0, 0xAA];

    #[test]
    fn validates_frame() {
        let buffer = FRAME;

        match MasterChannelFrameIndication::new(&buffer, master_channel_identifier(1), Some(false), None, false) {
            Ok(master_channel_frame_indication) => {
                assert_eq!(master_channel_frame_indication.frame, &buffer);
                assert_eq!(master_channel_frame_indication.master_channel_identifier, master_channel_identifier(1));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        let mut invalid_buffer = buffer;

        invalid_buffer[0] ^= 0b1000_0000;

        assert!(matches!(MasterChannelFrameIndication::new(&[], master_channel_identifier(1), Some(false), None, false), Err(ServiceError::UslpTransferFrameError(UslpTransferFrameError::InvalidLength))));
        assert!(matches!(MasterChannelFrameIndication::new(&invalid_buffer, master_channel_identifier(1), Some(false), None, false), Err(ServiceError::UslpTransferFrameError(UslpTransferFrameError::TransferFramePrimaryHeaderError(_)))));
    }
}
