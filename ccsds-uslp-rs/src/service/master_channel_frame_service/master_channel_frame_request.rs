use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame::UslpTransferFrame;
use crate::service::MasterChannelIdentifier;
use crate::service::ServiceError;

/// CCSDS 732.1-B-3 - 3.10.3.2 MCF.request
pub struct MasterChannelFrameRequest<UslpTransferFrameBuffer> {
    pub frame: UslpTransferFrameBuffer,
    pub master_channel_identifier: MasterChannelIdentifier,
}

impl<UslpTransferFrameBuffer: AsRef<[u8]>> MasterChannelFrameRequest<UslpTransferFrameBuffer> {
    /// CCSDS 732.1-B-3 - 3.10.3.2 MCF.request
    pub fn new(frame: UslpTransferFrameBuffer, master_channel_identifier: MasterChannelIdentifier, insert_zone_length: Option<usize>, presence_of_frame_error_control: bool) -> Result<Self, ServiceError> {
        let uslp_transfer_frame = match UslpTransferFrame::new(frame.as_ref(), insert_zone_length, presence_of_frame_error_control) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame,
            Err(uslp_transfer_frame_error) => return Err(ServiceError::UslpTransferFrameError(uslp_transfer_frame_error)),
        };

        if let Err(uslp_transfer_frame_error) = uslp_transfer_frame.validate() {
            return Err(ServiceError::UslpTransferFrameError(uslp_transfer_frame_error));
        }

        Ok(Self { frame, master_channel_identifier })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::UslpTransferFrameError;
    use crate::service::ServiceError;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
    use crate::service::test::master_channel_identifier;

    const FRAME: [u8; 9] = [0xC0, 0x01, 0x00, 0x40, 0x00, 0x08, 0x80, 0xE0, 0xAA];

    #[test]
    fn validates_frame() {
        let buffer = FRAME;

        match MasterChannelFrameRequest::new(&buffer, master_channel_identifier(1), None, false) {
            Ok(master_channel_frame_request) => {
                assert_eq!(master_channel_frame_request.frame, &buffer);
                assert_eq!(master_channel_frame_request.master_channel_identifier, master_channel_identifier(1));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        let mut invalid_buffer = buffer;

        invalid_buffer[0] ^= 0b1000_0000;

        assert!(matches!(MasterChannelFrameRequest::new(&[], master_channel_identifier(1), None, false), Err(ServiceError::UslpTransferFrameError(UslpTransferFrameError::InvalidLength))));
        assert!(matches!(MasterChannelFrameRequest::new(&invalid_buffer, master_channel_identifier(1), None, false), Err(ServiceError::UslpTransferFrameError(UslpTransferFrameError::TransferFramePrimaryHeaderError(_)))));
    }
}
