use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame::UslpTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 732.1-B-3 - 3.9.3.3 VCF.indication
pub struct VirtualChannelFrameIndication<'a> {
    pub frame: UslpTransferFrame<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub frame_loss_flag: Option<bool>,
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame::UslpTransferFrame;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;

    const FRAME: [u8; 9] = [0xC0, 0x01, 0x00, 0x40, 0x00, 0x08, 0x80, 0xE0, 0xAA];

    #[test]
    fn holds_parameters() {
        let frame = match UslpTransferFrame::new(&FRAME, None, false) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame,
            Err(error) => panic!("{error:?}"),
        };

        let virtual_channel_frame_indication = VirtualChannelFrameIndication { frame, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), frame_loss_flag: Some(false) };

        assert_eq!(virtual_channel_frame_indication.frame.transfer_frame_primary_header.virtual_channel_identifier(), 2);
        assert_eq!(virtual_channel_frame_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(virtual_channel_frame_indication.frame_loss_flag, Some(false));
    }
}
