use crate::function::FrameDataUnitIndication;
use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;

pub use crate::function::multiplexer_access_point_demultiplexing_function::ServiceAccessPoint;

/// CCSDS 232.0-B-4 - 4.4.3 MAP Demultiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MultiplexerAccessPointDemultiplexingFunction<'c> {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>],
}

impl<'c> MultiplexerAccessPointDemultiplexingFunction<'c> {
    /// CCSDS 232.0-B-4 - 4.4.3 MAP Demultiplexing Function
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>]) -> Self {
        Self { global_virtual_channel_identifier, multiplexer_access_point_channels }
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier == *global_virtual_channel_identifier
    }

    /// CCSDS 232.0-B-4 - 4.4.3.2 MAP Demultiplexing Function
    pub fn demultiplex(&self, frame_data_unit_indication: &FrameDataUnitIndication<'_>) -> Option<ServiceAccessPoint> {
        if frame_data_unit_indication.global_virtual_channel_identifier != self.global_virtual_channel_identifier {
            return None;
        }

        let segment_header = match frame_data_unit_indication.segment_header {
            Some(segment_header) => segment_header,
            None => return None,
        };

        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: self.global_virtual_channel_identifier, multiplexer_access_point_identifier: segment_header.multiplexer_access_point_identifier };

        let multiplexer_access_point_channel = match self.multiplexer_access_point_channels.iter().find(|multiplexer_access_point_channel| multiplexer_access_point_channel.matches(&global_multiplexer_access_point_identifier)) {
            Some(multiplexer_access_point_channel) => multiplexer_access_point_channel,
            None => return None,
        };

        match multiplexer_access_point_channel.data_field_content {
            MultiplexerAccessPointDataFieldContent::Packets { .. } => Some(ServiceAccessPoint::MultiplexerAccessPointPacketExtractionFunction(global_multiplexer_access_point_identifier)),
            MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit => Some(ServiceAccessPoint::MultiplexerAccessPointReceptionFunction(global_multiplexer_access_point_identifier)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::FrameDataUnitIndication;
    use crate::function::SegmentHeaderParameters;
    use crate::function::managed_parameters::Blocking;
    use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
    use crate::function::managed_parameters::test::PACKET_TRANSFER;
    use crate::function::managed_parameters::test::multiplexer_access_point_channel;
    use crate::function::multiplexer_access_point_demultiplexing_function::ServiceAccessPoint;
    use crate::function::multiplexer_access_point_demultiplexing_function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunction;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::service::GlobalMultiplexerAccessPointIdentifier;
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;

    fn frame_data_unit_indication(virtual_channel_identifier: u8, multiplexer_access_point_identifier: Option<u8>) -> FrameDataUnitIndication<'static> {
        FrameDataUnitIndication {
            global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, virtual_channel_identifier),
            segment_header: multiplexer_access_point_identifier.map(|multiplexer_access_point_identifier| SegmentHeaderParameters { sequence_flags: SequenceFlags::NoSegmentation, multiplexer_access_point_identifier }),
            user_data: &[],
            service_type: ServiceType::Expedited,
        }
    }

    fn global_multiplexer_access_point_identifier(multiplexer_access_point_identifier: u8) -> GlobalMultiplexerAccessPointIdentifier {
        GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 1), multiplexer_access_point_identifier }
    }

    #[test]
    fn routes_by_multiplexer_access_point_identifier() {
        let multiplexer_access_point_channels = [multiplexer_access_point_channel(5, MultiplexerAccessPointDataFieldContent::Packets { blocking: Blocking::Prohibited, packet_transfer: PACKET_TRANSFER }, 25, None), multiplexer_access_point_channel(6, MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 25, None)];
        let function = MultiplexerAccessPointDemultiplexingFunction::new(global_virtual_channel_identifier(0x2A, 1), &multiplexer_access_point_channels);

        assert!(function.matches(&global_virtual_channel_identifier(0x2A, 1)));
        assert_eq!(function.demultiplex(&frame_data_unit_indication(1, Some(5))), Some(ServiceAccessPoint::MultiplexerAccessPointPacketExtractionFunction(global_multiplexer_access_point_identifier(5))));
        assert_eq!(function.demultiplex(&frame_data_unit_indication(1, Some(6))), Some(ServiceAccessPoint::MultiplexerAccessPointReceptionFunction(global_multiplexer_access_point_identifier(6))));
    }

    #[test]
    fn discards_unmanaged_frame_data_units() {
        let multiplexer_access_point_channels = [multiplexer_access_point_channel(5, MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 25, None)];
        let function = MultiplexerAccessPointDemultiplexingFunction::new(global_virtual_channel_identifier(0x2A, 1), &multiplexer_access_point_channels);

        assert_eq!(function.demultiplex(&frame_data_unit_indication(1, Some(7))), None);
        assert_eq!(function.demultiplex(&frame_data_unit_indication(1, None)), None);
        assert_eq!(function.demultiplex(&frame_data_unit_indication(2, Some(5))), None);
    }
}
