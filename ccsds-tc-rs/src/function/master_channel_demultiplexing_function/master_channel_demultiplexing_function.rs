use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::service::MasterChannelIdentifier;

/// CCSDS 232.0-B-4 - 4.4.8 Master Channel Demultiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterChannelDemultiplexingRoute {
    MasterChannelFrameService(MasterChannelIdentifier),
    VirtualChannelDemultiplexing(MasterChannelIdentifier),
}

/// CCSDS 232.0-B-4 - 4.4.8 Master Channel Demultiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelDemultiplexingFunction<'c> {
    pub master_channel_frame_service_access_points: &'c [MasterChannelIdentifier],
}

impl<'c> MasterChannelDemultiplexingFunction<'c> {
    /// CCSDS 232.0-B-4 - 4.4.8 Master Channel Demultiplexing Function
    pub fn new(master_channel_frame_service_access_points: &'c [MasterChannelIdentifier]) -> Self {
        Self { master_channel_frame_service_access_points }
    }

    /// CCSDS 232.0-B-4 - 4.4.8.2 Master Channel Demultiplexing Function
    pub fn master_channel_demultiplexing(&self, tc_transfer_frame: &TcTransferFrame<'_>) -> MasterChannelDemultiplexingRoute {
        let master_channel_identifier = MasterChannelIdentifier {
            transfer_frame_version_number: tc_transfer_frame.transfer_frame_primary_header.transfer_frame_version_number(),
            spacecraft_identifier: tc_transfer_frame.transfer_frame_primary_header.spacecraft_identifier(),
        };

        if self.master_channel_frame_service_access_points.contains(&master_channel_identifier) {
            MasterChannelDemultiplexingRoute::MasterChannelFrameService(master_channel_identifier)
        } else {
            MasterChannelDemultiplexingRoute::VirtualChannelDemultiplexing(master_channel_identifier)
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
    use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
    use crate::service::MasterChannelIdentifier;

    #[test]
    fn routes_by_master_channel_identifier() {
        let master_channel_frame_service_access_points = [MasterChannelIdentifier { transfer_frame_version_number: 0, spacecraft_identifier: 0x2B }];
        let master_channel_demultiplexing_function = MasterChannelDemultiplexingFunction::new(&master_channel_frame_service_access_points);
        let first = [0x00, 0x2A, 0x04, 0x05, 0x00, 0xAA];
        let second = [0x00, 0x2B, 0x04, 0x05, 0x00, 0xAA];

        let first = match TcTransferFrame::new(&first, false) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(_) => panic!("invalid tc transfer frame"),
        };

        let second = match TcTransferFrame::new(&second, false) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(_) => panic!("invalid tc transfer frame"),
        };

        assert_eq!(master_channel_demultiplexing_function.master_channel_demultiplexing(&first), MasterChannelDemultiplexingRoute::VirtualChannelDemultiplexing(MasterChannelIdentifier { transfer_frame_version_number: 0, spacecraft_identifier: 0x2A }));
        assert_eq!(master_channel_demultiplexing_function.master_channel_demultiplexing(&second), MasterChannelDemultiplexingRoute::MasterChannelFrameService(master_channel_frame_service_access_points[0]));
    }
}
