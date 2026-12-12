use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame::UslpTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 732.1-B-3 - 3.9.3.2 VCF.request
pub struct VirtualChannelFrameRequest<'a> {
    pub frame: UslpTransferFrame<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame::UslpTransferFrame;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;

    const FRAME: [u8; 9] = [0xC0, 0x01, 0x00, 0x40, 0x00, 0x08, 0x80, 0xE0, 0xAA];

    #[test]
    fn holds_parameters() {
        let frame = match UslpTransferFrame::new(&FRAME, None, false) {
            Ok(uslp_transfer_frame) => uslp_transfer_frame,
            Err(error) => panic!("{error:?}"),
        };

        let virtual_channel_frame_request = VirtualChannelFrameRequest { frame, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) };

        assert_eq!(virtual_channel_frame_request.frame.transfer_frame_primary_header.virtual_channel_identifier(), 2);
        assert_eq!(virtual_channel_frame_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
