use crate::protocol_data_unit::aos_transfer_frame::aos_transfer_frame::AosTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 732.0-B-5 - 3.7.3.3 VCF.indication
pub struct VirtualChannelFrameIndication<'a> {
    pub frame: AosTransferFrame<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub frame_loss_flag: Option<bool>,
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::aos_transfer_frame::AosTransferFrame;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;

    #[test]
    fn holds_parameters() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        let aos_transfer_frame = match AosTransferFrame::new(&buffer, false, None, false, false) {
            Ok(aos_transfer_frame) => aos_transfer_frame,
            Err(_) => panic!("invalid aos transfer frame"),
        };

        let virtual_channel_frame_indication = VirtualChannelFrameIndication { frame: aos_transfer_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), frame_loss_flag: None };

        assert_eq!(virtual_channel_frame_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
