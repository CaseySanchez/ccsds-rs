use crate::protocol_data_unit::aos_transfer_frame::aos_transfer_frame::AosTransferFrame;
use crate::service::MasterChannelIdentifier;

/// CCSDS 732.0-B-5 - 3.8.3.2 MCF.request
pub struct MasterChannelFrameRequest<'a> {
    pub frame: AosTransferFrame<'a>,
    pub master_channel_identifier: MasterChannelIdentifier,
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::aos_transfer_frame::AosTransferFrame;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
    use crate::service::test::master_channel_identifier;

    #[test]
    fn holds_parameters() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        let aos_transfer_frame = match AosTransferFrame::new(&buffer, false, None, false, false) {
            Ok(aos_transfer_frame) => aos_transfer_frame,
            Err(_) => panic!("invalid aos transfer frame"),
        };

        let master_channel_frame_request = MasterChannelFrameRequest { frame: aos_transfer_frame, master_channel_identifier: master_channel_identifier(1) };

        assert_eq!(master_channel_frame_request.master_channel_identifier, master_channel_identifier(1));
    }
}
