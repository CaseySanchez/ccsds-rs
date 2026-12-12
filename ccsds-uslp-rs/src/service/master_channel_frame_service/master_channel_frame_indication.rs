use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame::UslpTransferFrame;
use crate::service::MasterChannelIdentifier;

/// CCSDS 732.1-B-3 - 3.10.3.3 MCF.indication
pub struct MasterChannelFrameIndication<'a> {
    pub frame: UslpTransferFrame<'a>,
    pub master_channel_identifier: MasterChannelIdentifier,
    pub frame_loss_flag: Option<bool>,
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame::UslpTransferFrame;
    use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
    use crate::service::test::master_channel_identifier;

    const FRAME: [u8; 9] = [0xC0, 0x01, 0x00, 0x40, 0x00, 0x08, 0x80, 0xE0, 0xAA];

    #[test]
    fn holds_parameters() {
        let frame = match UslpTransferFrame::new(&FRAME, None, false) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame,
            Err(error) => panic!("{error:?}"),
        };

        let master_channel_frame_indication = MasterChannelFrameIndication { frame, master_channel_identifier: master_channel_identifier(1), frame_loss_flag: Some(false) };

        assert_eq!(master_channel_frame_indication.frame.transfer_frame_primary_header.virtual_channel_identifier(), 2);
        assert_eq!(master_channel_frame_indication.master_channel_identifier, master_channel_identifier(1));
        assert_eq!(master_channel_frame_indication.frame_loss_flag, Some(false));
    }
}
