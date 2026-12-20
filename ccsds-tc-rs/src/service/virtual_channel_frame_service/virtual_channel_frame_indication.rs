use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceError;

/// CCSDS 232.0-B-4 - 3.7.3.3 VCF.indication
pub struct VirtualChannelFrameIndication<TcTransferFrameBuffer> {
    pub frame: TcTransferFrameBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

impl<TcTransferFrameBuffer: AsRef<[u8]>> VirtualChannelFrameIndication<TcTransferFrameBuffer> {
    /// CCSDS 232.0-B-4 - 3.7.3.3 VCF.indication
    pub fn new(frame: TcTransferFrameBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, presence_of_frame_error_control_field: bool) -> Result<Self, ServiceError> {
        let tc_transfer_frame = match TcTransferFrame::new(frame.as_ref(), presence_of_frame_error_control_field) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(tc_transfer_frame_error) => return Err(ServiceError::TcTransferFrameError(tc_transfer_frame_error)),
        };

        if let Err(tc_transfer_frame_error) = tc_transfer_frame.validate() {
            return Err(ServiceError::TcTransferFrameError(tc_transfer_frame_error));
        }

        Ok(Self { frame, global_virtual_channel_identifier })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;
    use crate::service::ServiceError;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;

    #[test]
    fn validates_frame() {
        let buffer = [0x00, 0x01, 0x08, 0x05, 0x00, 0xAB];

        match VirtualChannelFrameIndication::new(&buffer, global_virtual_channel_identifier(1, 2), false) {
            Ok(virtual_channel_frame_indication) => {
                assert_eq!(virtual_channel_frame_indication.frame, &buffer);
                assert_eq!(virtual_channel_frame_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        let mut invalid_buffer = buffer;

        invalid_buffer[0] ^= 0b1000_0000;

        assert!(matches!(VirtualChannelFrameIndication::new(&[], global_virtual_channel_identifier(1, 2), false), Err(ServiceError::TcTransferFrameError(TcTransferFrameError::InvalidLength))));
        assert!(matches!(VirtualChannelFrameIndication::new(&invalid_buffer, global_virtual_channel_identifier(1, 2), false), Err(ServiceError::TcTransferFrameError(TcTransferFrameError::TransferFramePrimaryHeaderError(_)))));
    }
}
