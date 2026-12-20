use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceError;

/// CCSDS 132.0-B-3 - 3.7.3.3 VCF.indication
pub struct VirtualChannelFrameIndication<TmTransferFrameBuffer> {
    pub frame: TmTransferFrameBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub frame_loss_flag: Option<bool>,
}

impl<TmTransferFrameBuffer: AsRef<[u8]>> VirtualChannelFrameIndication<TmTransferFrameBuffer> {
    /// CCSDS 132.0-B-3 - 3.7.3.3 VCF.indication
    pub fn new(frame: TmTransferFrameBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, frame_loss_flag: Option<bool>, presence_of_frame_error_control_field: bool) -> Result<Self, ServiceError> {
        let tm_transfer_frame = match TmTransferFrame::new(frame.as_ref(), presence_of_frame_error_control_field) {
            Ok(tm_transfer_frame) => tm_transfer_frame,
            Err(tm_transfer_frame_error) => return Err(ServiceError::TmTransferFrameError(tm_transfer_frame_error)),
        };

        if let Err(tm_transfer_frame_error) = tm_transfer_frame.validate() {
            return Err(ServiceError::TmTransferFrameError(tm_transfer_frame_error));
        }

        Ok(Self { frame, global_virtual_channel_identifier, frame_loss_flag })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::TmTransferFrameError;
    use crate::service::ServiceError;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;

    #[test]
    fn validates_frame() {
        let buffer = [0x00, 0x12, 0x00, 0x00, 0b0001_1000, 0x00, 0xAA];

        match VirtualChannelFrameIndication::new(&buffer, global_virtual_channel_identifier(1, 2), None, false) {
            Ok(virtual_channel_frame_indication) => {
                assert_eq!(virtual_channel_frame_indication.frame, &buffer);
                assert_eq!(virtual_channel_frame_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        let mut invalid_buffer = buffer;

        invalid_buffer[0] ^= 0b1000_0000;

        assert!(matches!(VirtualChannelFrameIndication::new(&[], global_virtual_channel_identifier(1, 2), None, false), Err(ServiceError::TmTransferFrameError(TmTransferFrameError::InvalidLength))));
        assert!(matches!(VirtualChannelFrameIndication::new(&invalid_buffer, global_virtual_channel_identifier(1, 2), None, false), Err(ServiceError::TmTransferFrameError(TmTransferFrameError::TransferFramePrimaryHeaderError(_)))));
    }
}
