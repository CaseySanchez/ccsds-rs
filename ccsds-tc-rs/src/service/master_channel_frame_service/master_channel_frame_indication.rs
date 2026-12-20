use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::service::MasterChannelIdentifier;
use crate::service::ServiceError;

/// CCSDS 232.0-B-4 - 3.8.3.3 MCF.indication
pub struct MasterChannelFrameIndication<TcTransferFrameBuffer> {
    pub frame: TcTransferFrameBuffer,
    pub master_channel_identifier: MasterChannelIdentifier,
}

impl<TcTransferFrameBuffer: AsRef<[u8]>> MasterChannelFrameIndication<TcTransferFrameBuffer> {
    /// CCSDS 232.0-B-4 - 3.8.3.3 MCF.indication
    pub fn new(frame: TcTransferFrameBuffer, master_channel_identifier: MasterChannelIdentifier, presence_of_frame_error_control_field: bool) -> Result<Self, ServiceError> {
        let tc_transfer_frame = match TcTransferFrame::new(frame.as_ref(), presence_of_frame_error_control_field) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(tc_transfer_frame_error) => return Err(ServiceError::TcTransferFrameError(tc_transfer_frame_error)),
        };

        if let Err(tc_transfer_frame_error) = tc_transfer_frame.validate() {
            return Err(ServiceError::TcTransferFrameError(tc_transfer_frame_error));
        }

        Ok(Self { frame, master_channel_identifier })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;
    use crate::service::MasterChannelIdentifier;
    use crate::service::ServiceError;
    use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;

    #[test]
    fn validates_frame() {
        let buffer = [0x00, 0x01, 0x08, 0x05, 0x00, 0xAB];

        match MasterChannelFrameIndication::new(&buffer, MasterChannelIdentifier { transfer_frame_version_number: 0, spacecraft_identifier: 1 }, false) {
            Ok(master_channel_frame_indication) => {
                assert_eq!(master_channel_frame_indication.frame, &buffer);
                assert_eq!(master_channel_frame_indication.master_channel_identifier, MasterChannelIdentifier { transfer_frame_version_number: 0, spacecraft_identifier: 1 });
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        let mut invalid_buffer = buffer;

        invalid_buffer[0] ^= 0b1000_0000;

        assert!(matches!(MasterChannelFrameIndication::new(&[], MasterChannelIdentifier { transfer_frame_version_number: 0, spacecraft_identifier: 1 }, false), Err(ServiceError::TcTransferFrameError(TcTransferFrameError::InvalidLength))));
        assert!(matches!(MasterChannelFrameIndication::new(&invalid_buffer, MasterChannelIdentifier { transfer_frame_version_number: 0, spacecraft_identifier: 1 }, false), Err(ServiceError::TcTransferFrameError(TcTransferFrameError::TransferFramePrimaryHeaderError(_)))));
    }
}
