use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceError;

/// CCSDS 132.0-B-3 - 3.7.3.2 VCF.request
pub struct VirtualChannelFrameRequest<TmTransferFrameBuffer> {
    pub frame: TmTransferFrameBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

impl<TmTransferFrameBuffer: AsRef<[u8]>> VirtualChannelFrameRequest<TmTransferFrameBuffer> {
    /// CCSDS 132.0-B-3 - 3.7.3.2 VCF.request
    pub fn new(frame: TmTransferFrameBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, presence_of_frame_error_control_field: bool) -> Result<Self, ServiceError> {
        let tm_transfer_frame = match TmTransferFrame::new(frame.as_ref(), presence_of_frame_error_control_field) {
            Ok(tm_transfer_frame) => tm_transfer_frame,
            Err(tm_transfer_frame_error) => return Err(ServiceError::TmTransferFrameError(tm_transfer_frame_error)),
        };

        if let Err(tm_transfer_frame_error) = tm_transfer_frame.validate() {
            return Err(ServiceError::TmTransferFrameError(tm_transfer_frame_error));
        }

        Ok(Self { frame, global_virtual_channel_identifier })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::TmTransferFrameError;
    use crate::service::ServiceError;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;

    #[test]
    fn validates_frame() {
        let buffer = [0x00, 0x12, 0x00, 0x00, 0b0001_1000, 0x00, 0xAA];

        match VirtualChannelFrameRequest::new(&buffer, global_virtual_channel_identifier(1, 2), false) {
            Ok(virtual_channel_frame_request) => {
                assert_eq!(virtual_channel_frame_request.frame, &buffer);
                assert_eq!(virtual_channel_frame_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        let mut invalid_buffer = buffer;

        invalid_buffer[0] ^= 0b1000_0000;

        assert!(matches!(VirtualChannelFrameRequest::new(&[], global_virtual_channel_identifier(1, 2), false), Err(ServiceError::TmTransferFrameError(TmTransferFrameError::InvalidLength))));
        assert!(matches!(VirtualChannelFrameRequest::new(&invalid_buffer, global_virtual_channel_identifier(1, 2), false), Err(ServiceError::TmTransferFrameError(TmTransferFrameError::TransferFramePrimaryHeaderError(_)))));
    }
}
