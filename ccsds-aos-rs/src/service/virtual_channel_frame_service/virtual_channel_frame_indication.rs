use crate::protocol_data_unit::aos_transfer_frame::aos_transfer_frame::AosTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceError;

/// CCSDS 732.0-B-5 - 3.7.3.3 VCF.indication
pub struct VirtualChannelFrameIndication<AosTransferFrameBuffer> {
    pub frame: AosTransferFrameBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub frame_loss_flag: Option<bool>,
}

impl<AosTransferFrameBuffer: AsRef<[u8]>> VirtualChannelFrameIndication<AosTransferFrameBuffer> {
    /// CCSDS 732.0-B-5 - 3.7.3.3 VCF.indication
    pub fn new(frame: AosTransferFrameBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, frame_loss_flag: Option<bool>, presence_of_frame_header_error_control: bool, insert_zone_length: Option<usize>, presence_of_operational_control_field: bool, presence_of_frame_error_control: bool) -> Result<Self, ServiceError> {
        let aos_transfer_frame = match AosTransferFrame::new(frame.as_ref(), presence_of_frame_header_error_control, insert_zone_length, presence_of_operational_control_field, presence_of_frame_error_control) {
            Ok(aos_transfer_frame) => aos_transfer_frame,
            Err(aos_transfer_frame_error) => return Err(ServiceError::AosTransferFrameError(aos_transfer_frame_error)),
        };

        if let Err(aos_transfer_frame_error) = aos_transfer_frame.validate() {
            return Err(ServiceError::AosTransferFrameError(aos_transfer_frame_error));
        }

        Ok(Self { frame, global_virtual_channel_identifier, frame_loss_flag })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::AosTransferFrameError;
    use crate::service::ServiceError;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;

    #[test]
    fn validates_frame() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        match VirtualChannelFrameIndication::new(&buffer, global_virtual_channel_identifier(1, 2), None, false, None, false, false) {
            Ok(virtual_channel_frame_indication) => {
                assert_eq!(virtual_channel_frame_indication.frame, &buffer);
                assert_eq!(virtual_channel_frame_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        let mut invalid_buffer = buffer;

        invalid_buffer[0] ^= 0b1000_0000;

        assert!(matches!(VirtualChannelFrameIndication::new(&[], global_virtual_channel_identifier(1, 2), None, false, None, false, false), Err(ServiceError::AosTransferFrameError(AosTransferFrameError::InvalidLength))));
        assert!(matches!(VirtualChannelFrameIndication::new(&invalid_buffer, global_virtual_channel_identifier(1, 2), None, false, None, false, false), Err(ServiceError::AosTransferFrameError(AosTransferFrameError::TransferFramePrimaryHeaderError(_)))));
    }
}
