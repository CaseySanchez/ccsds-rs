use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 232.0-B-4 - 4.4.7 Virtual Channel Demultiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelDemultiplexingRoute {
    VirtualChannelFrameService(GlobalVirtualChannelIdentifier),
    VirtualChannelReception(GlobalVirtualChannelIdentifier),
}

/// CCSDS 232.0-B-4 - 4.4.7 Virtual Channel Demultiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelDemultiplexingFunction<'c> {
    pub master_channels: &'c [MasterChannelManagedParameters<'c>],
    pub virtual_channel_frame_service_access_points: &'c [GlobalVirtualChannelIdentifier],
}

impl<'c> VirtualChannelDemultiplexingFunction<'c> {
    /// CCSDS 232.0-B-4 - 4.4.7 Virtual Channel Demultiplexing Function
    pub fn new(master_channels: &'c [MasterChannelManagedParameters<'c>], virtual_channel_frame_service_access_points: &'c [GlobalVirtualChannelIdentifier]) -> Self {
        Self { master_channels, virtual_channel_frame_service_access_points }
    }

    /// CCSDS 232.0-B-4 - 4.4.7.2 Virtual Channel Demultiplexing Function
    pub fn virtual_channel_demultiplexing(&self, tc_transfer_frame: &TcTransferFrame<'_>) -> Option<VirtualChannelDemultiplexingRoute> {
        let global_virtual_channel_identifier = GlobalVirtualChannelIdentifier::from_transfer_frame_primary_header(&tc_transfer_frame.transfer_frame_primary_header);

        let valid_virtual_channel_identifier = self.master_channels.iter().any(|master_channel| master_channel.matches(&global_virtual_channel_identifier.master_channel_identifier) && master_channel.valid_virtual_channel_identifiers.contains(&global_virtual_channel_identifier.virtual_channel_identifier));

        if !valid_virtual_channel_identifier {
            return None;
        }

        if self.virtual_channel_frame_service_access_points.contains(&global_virtual_channel_identifier) {
            Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService(global_virtual_channel_identifier))
        } else {
            Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(global_virtual_channel_identifier))
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
    use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
    use crate::service::test::global_virtual_channel_identifier;

    fn tc_transfer_frame(buffer: &[u8]) -> TcTransferFrame<'_> {
        match TcTransferFrame::new(buffer, false) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(_) => panic!("invalid tc transfer frame"),
        }
    }

    #[test]
    fn routes_by_virtual_channel_identifier() {
        let master_channels = [master_channel()];
        let virtual_channel_frame_service_access_points = [global_virtual_channel_identifier(0x2A, 4)];
        let virtual_channel_demultiplexing_function = VirtualChannelDemultiplexingFunction::new(&master_channels, &virtual_channel_frame_service_access_points);

        assert_eq!(virtual_channel_demultiplexing_function.virtual_channel_demultiplexing(&tc_transfer_frame(&[0x00, 0x2A, 0x04, 0x05, 0x00, 0xAA])), Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(global_virtual_channel_identifier(0x2A, 1))));
        assert_eq!(virtual_channel_demultiplexing_function.virtual_channel_demultiplexing(&tc_transfer_frame(&[0x00, 0x2A, 0x10, 0x05, 0x00, 0xAA])), Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService(global_virtual_channel_identifier(0x2A, 4))));
    }

    #[test]
    fn discards_invalid_virtual_channel_identifiers() {
        let master_channels = [master_channel()];
        let virtual_channel_demultiplexing_function = VirtualChannelDemultiplexingFunction::new(&master_channels, &[]);

        assert_eq!(virtual_channel_demultiplexing_function.virtual_channel_demultiplexing(&tc_transfer_frame(&[0x00, 0x2A, 0x14, 0x05, 0x00, 0xAA])), None);
        assert_eq!(virtual_channel_demultiplexing_function.virtual_channel_demultiplexing(&tc_transfer_frame(&[0x00, 0x2B, 0x04, 0x05, 0x00, 0xAA])), None);
    }
}
