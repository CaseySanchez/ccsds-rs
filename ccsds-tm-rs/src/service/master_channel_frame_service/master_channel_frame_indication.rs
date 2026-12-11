use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;
use crate::service::MasterChannelIdentifier;

/// CCSDS 132.0-B-3 - 3.10.3.3 MCF.indication
pub struct MasterChannelFrameIndication<'a> {
    pub frame: TmTransferFrame<'a>,
    pub master_channel_identifier: MasterChannelIdentifier,
    pub frame_loss_flag: Option<bool>,
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;
    use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
    use crate::service::test::master_channel_identifier;

    #[test]
    fn holds_parameters() {
        let buffer = [0x00, 0x12, 0x00, 0x00, 0b0001_1000, 0x00, 0xAA];
        let frame = match TmTransferFrame::new(&buffer, false) {
            Ok(frame) => frame,
            Err(_) => panic!("invalid tm transfer frame"),
        };

        let master_channel_frame_indication = MasterChannelFrameIndication { frame, master_channel_identifier: master_channel_identifier(1), frame_loss_flag: None };

        assert_eq!(master_channel_frame_indication.master_channel_identifier, master_channel_identifier(1));
    }
}
