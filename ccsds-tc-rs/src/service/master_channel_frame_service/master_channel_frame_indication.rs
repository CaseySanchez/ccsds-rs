use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::service::MasterChannelIdentifier;

/// CCSDS 232.0-B-4 - 3.8.3.3 MCF.indication
pub struct MasterChannelFrameIndication<'a> {
    pub frame: TcTransferFrame<'a>,
    pub master_channel_identifier: MasterChannelIdentifier,
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
    use crate::service::MasterChannelIdentifier;
    use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;

    #[test]
    fn holds_parameters() {
        let buffer = [0x00, 0x01, 0x08, 0x05, 0x00, 0xAB];

        let frame = match TcTransferFrame::new(&buffer, false) {
            Ok(frame) => frame,
            Err(_) => panic!("invalid tc transfer frame"),
        };

        let master_channel_frame_indication: MasterChannelFrameIndication<'_> = MasterChannelFrameIndication { frame, master_channel_identifier: MasterChannelIdentifier { transfer_frame_version_number: 0, spacecraft_identifier: 1 } };

        assert_eq!(master_channel_frame_indication.master_channel_identifier.spacecraft_identifier, 1);
    }
}
