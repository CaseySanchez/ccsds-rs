use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 132.0-B-3 - 3.7.3.2 VCF.request
pub struct VirtualChannelFrameRequest<'a> {
    pub frame: TmTransferFrame<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::tm_transfer_frame::TmTransferFrame;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;

    #[test]
    fn holds_parameters() {
        let buffer = [0x00, 0x12, 0x00, 0x00, 0b0001_1000, 0x00, 0xAA];
        let frame = match TmTransferFrame::new(&buffer, false) {
            Ok(frame) => frame,
            Err(_) => panic!("invalid tm transfer frame"),
        };

        let virtual_channel_frame_request = VirtualChannelFrameRequest { frame, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) };

        assert_eq!(virtual_channel_frame_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
