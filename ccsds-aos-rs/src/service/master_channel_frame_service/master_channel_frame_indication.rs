use crate::protocol_data_unit::aos_transfer_frame::aos_transfer_frame::AosTransferFrame;
use crate::service::MasterChannelIdentifier;
use crate::service::ServiceError;

/// CCSDS 732.0-B-5 - 3.8.3.3 MCF.indication
pub struct MasterChannelFrameIndication<AosTransferFrameBuffer> {
    pub frame: AosTransferFrameBuffer,
    pub master_channel_identifier: MasterChannelIdentifier,
    pub frame_loss_flag: Option<bool>,
}

impl<AosTransferFrameBuffer: AsRef<[u8]>> MasterChannelFrameIndication<AosTransferFrameBuffer> {
    /// CCSDS 732.0-B-5 - 3.8.3.3 MCF.indication
    pub fn new(frame: AosTransferFrameBuffer, master_channel_identifier: MasterChannelIdentifier, frame_loss_flag: Option<bool>, presence_of_frame_header_error_control: bool, insert_zone_length: Option<usize>, presence_of_operational_control_field: bool, presence_of_frame_error_control: bool) -> Result<Self, ServiceError> {
        let aos_transfer_frame = match AosTransferFrame::new(frame.as_ref(), presence_of_frame_header_error_control, insert_zone_length, presence_of_operational_control_field, presence_of_frame_error_control) {
            Ok(aos_transfer_frame) => aos_transfer_frame,
            Err(aos_transfer_frame_error) => return Err(ServiceError::AosTransferFrameError(aos_transfer_frame_error)),
        };

        if let Err(aos_transfer_frame_error) = aos_transfer_frame.validate() {
            return Err(ServiceError::AosTransferFrameError(aos_transfer_frame_error));
        }

        Ok(Self { frame, master_channel_identifier, frame_loss_flag })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::AosTransferFrameError;
    use crate::service::ServiceError;
    use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
    use crate::service::test::master_channel_identifier;

    #[test]
    fn validates_frame() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        match MasterChannelFrameIndication::new(&buffer, master_channel_identifier(1), None, false, None, false, false) {
            Ok(master_channel_frame_indication) => {
                assert_eq!(master_channel_frame_indication.frame, &buffer);
                assert_eq!(master_channel_frame_indication.master_channel_identifier, master_channel_identifier(1));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        let mut invalid_buffer = buffer;

        invalid_buffer[0] ^= 0b1000_0000;

        assert!(matches!(MasterChannelFrameIndication::new(&[], master_channel_identifier(1), None, false, None, false, false), Err(ServiceError::AosTransferFrameError(AosTransferFrameError::InvalidLength))));
        assert!(matches!(MasterChannelFrameIndication::new(&invalid_buffer, master_channel_identifier(1), None, false, None, false, false), Err(ServiceError::AosTransferFrameError(AosTransferFrameError::TransferFramePrimaryHeaderError(_)))));
    }
}
