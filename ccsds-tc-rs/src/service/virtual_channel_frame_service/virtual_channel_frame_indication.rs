use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 232.0-B-4 - 3.7.3.3 VCF.indication
pub struct VirtualChannelFrameIndication<'a> {
    pub frame: TcTransferFrame<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;

    #[test]
    fn holds_parameters() {
        let buffer = [0x00, 0x01, 0x08, 0x05, 0x00, 0xAB];

        let frame = match TcTransferFrame::new(&buffer, false) {
            Ok(frame) => frame,
            Err(_) => panic!("invalid tc transfer frame"),
        };

        let virtual_channel_frame_indication: VirtualChannelFrameIndication<'_> = VirtualChannelFrameIndication { frame, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) };

        assert_eq!(virtual_channel_frame_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
