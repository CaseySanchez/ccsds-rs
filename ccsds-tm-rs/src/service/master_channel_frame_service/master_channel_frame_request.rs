use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;
use crate::service::MasterChannelIdentifier;
use crate::service::ServiceError;

/// CCSDS 132.0-B-3 - 3.10.3.2 MCF.request
pub struct MasterChannelFrameRequest<TmTransferFrameBuffer> {
    pub frame: TmTransferFrameBuffer,
    pub master_channel_identifier: MasterChannelIdentifier,
}

impl<TmTransferFrameBuffer: AsRef<[u8]>> MasterChannelFrameRequest<TmTransferFrameBuffer> {
    /// CCSDS 132.0-B-3 - 3.10.3.2 MCF.request
    pub fn new(frame: TmTransferFrameBuffer, master_channel_identifier: MasterChannelIdentifier, presence_of_frame_error_control_field: bool) -> Result<Self, ServiceError> {
        let tm_transfer_frame = match TmTransferFrame::new(frame.as_ref(), presence_of_frame_error_control_field) {
            Ok(tm_transfer_frame) => tm_transfer_frame,
            Err(tm_transfer_frame_error) => return Err(ServiceError::TmTransferFrameError(tm_transfer_frame_error)),
        };

        if let Err(tm_transfer_frame_error) = tm_transfer_frame.validate() {
            return Err(ServiceError::TmTransferFrameError(tm_transfer_frame_error));
        }

        Ok(Self { frame, master_channel_identifier })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::TmTransferFrameError;
    use crate::service::ServiceError;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
    use crate::service::test::master_channel_identifier;

    #[test]
    fn validates_frame() {
        let buffer = [0x00, 0x12, 0x00, 0x00, 0b0001_1000, 0x00, 0xAA];

        match MasterChannelFrameRequest::new(&buffer, master_channel_identifier(1), false) {
            Ok(master_channel_frame_request) => {
                assert_eq!(master_channel_frame_request.frame, &buffer);
                assert_eq!(master_channel_frame_request.master_channel_identifier, master_channel_identifier(1));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        let mut invalid_buffer = buffer;

        invalid_buffer[0] ^= 0b1000_0000;

        assert!(matches!(MasterChannelFrameRequest::new(&[], master_channel_identifier(1), false), Err(ServiceError::TmTransferFrameError(TmTransferFrameError::InvalidLength))));
        assert!(matches!(MasterChannelFrameRequest::new(&invalid_buffer, master_channel_identifier(1), false), Err(ServiceError::TmTransferFrameError(TmTransferFrameError::TransferFramePrimaryHeaderError(_)))));
    }
}
