use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame::UslpTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceError;

/// CCSDS 732.1-B-3 - 3.9.3.3 VCF.indication
pub struct VirtualChannelFrameIndication<UslpTransferFrameBuffer> {
    pub frame: UslpTransferFrameBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub frame_loss_flag: Option<bool>,
}

impl<UslpTransferFrameBuffer: AsRef<[u8]>> VirtualChannelFrameIndication<UslpTransferFrameBuffer> {
    /// CCSDS 732.1-B-3 - 3.9.3.3 VCF.indication
    pub fn new(frame: UslpTransferFrameBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, frame_loss_flag: Option<bool>, insert_zone_length: Option<usize>, presence_of_frame_error_control: bool) -> Result<Self, ServiceError> {
        let uslp_transfer_frame = match UslpTransferFrame::new(frame.as_ref(), insert_zone_length, presence_of_frame_error_control) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame,
            Err(uslp_transfer_frame_error) => return Err(ServiceError::UslpTransferFrameError(uslp_transfer_frame_error)),
        };

        if let Err(uslp_transfer_frame_error) = uslp_transfer_frame.validate() {
            return Err(ServiceError::UslpTransferFrameError(uslp_transfer_frame_error));
        }

        Ok(Self { frame, global_virtual_channel_identifier, frame_loss_flag })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::UslpTransferFrameError;
    use crate::service::ServiceError;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;

    const FRAME: [u8; 9] = [0xC0, 0x01, 0x00, 0x40, 0x00, 0x08, 0x80, 0xE0, 0xAA];

    #[test]
    fn validates_frame() {
        let buffer = FRAME;

        match VirtualChannelFrameIndication::new(&buffer, global_virtual_channel_identifier(1, 2), Some(false), None, false) {
            Ok(virtual_channel_frame_indication) => {
                assert_eq!(virtual_channel_frame_indication.frame, &buffer);
                assert_eq!(virtual_channel_frame_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        let mut invalid_buffer = buffer;

        invalid_buffer[0] ^= 0b1000_0000;

        assert!(matches!(VirtualChannelFrameIndication::new(&[], global_virtual_channel_identifier(1, 2), Some(false), None, false), Err(ServiceError::UslpTransferFrameError(UslpTransferFrameError::InvalidLength))));
        assert!(matches!(VirtualChannelFrameIndication::new(&invalid_buffer, global_virtual_channel_identifier(1, 2), Some(false), None, false), Err(ServiceError::UslpTransferFrameError(UslpTransferFrameError::TransferFramePrimaryHeaderError(_)))));
    }
}
