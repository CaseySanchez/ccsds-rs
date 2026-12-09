use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
use crate::function::virtual_channel_reception_function::FrameDataUnitIndication;
use crate::service::GlobalMultiplexerAccessPointIdentifier;

/// CCSDS 232.0-B-4 - 4.4.3 MAP Demultiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MultiplexerAccessPointDemultiplexingFunction<'c> {
    pub multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>],
}

impl<'c> MultiplexerAccessPointDemultiplexingFunction<'c> {
    /// CCSDS 232.0-B-4 - 4.4.3 MAP Demultiplexing Function
    pub fn new(multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>]) -> Self {
        Self { multiplexer_access_point_channels }
    }

    /// CCSDS 232.0-B-4 - 4.4.3.2 MAP Demultiplexing Function
    pub fn multiplexer_access_point_demultiplexing(&self, frame_data_unit_indication: &FrameDataUnitIndication<'_>) -> Option<&'c MultiplexerAccessPointChannelManagedParameters<'c>> {
        let multiplexer_access_point_channels = self.multiplexer_access_point_channels;

        let segment_header = match frame_data_unit_indication.segment_header {
            Some(segment_header) => segment_header,
            None => return None,
        };

        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: frame_data_unit_indication.global_virtual_channel_identifier, multiplexer_access_point_identifier: segment_header.multiplexer_access_point_identifier };

        multiplexer_access_point_channels.iter().find(|multiplexer_access_point_channel| multiplexer_access_point_channel.matches(&global_multiplexer_access_point_identifier))
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
    use crate::function::managed_parameters::test::multiplexer_access_point_channel;
    use crate::function::multiplexer_access_point_demultiplexing_function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunction;
    use crate::function::virtual_channel_generation_function::SegmentHeaderParameters;
    use crate::function::virtual_channel_reception_function::FrameDataUnitIndication;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;

    fn frame_data_unit_indication(multiplexer_access_point_identifier: Option<u8>) -> FrameDataUnitIndication<'static> {
        FrameDataUnitIndication {
            global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 1),
            segment_header: multiplexer_access_point_identifier.map(|multiplexer_access_point_identifier| SegmentHeaderParameters { sequence_flags: SequenceFlags::NoSegmentation, multiplexer_access_point_identifier }),
            user_data: &[],
            service_type: ServiceType::Expedited,
        }
    }

    #[test]
    fn routes_by_multiplexer_access_point_identifier() {
        let multiplexer_access_point_channels = [multiplexer_access_point_channel(5, MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 1019, None)];
        let multiplexer_access_point_demultiplexing_function = MultiplexerAccessPointDemultiplexingFunction::new(&multiplexer_access_point_channels);

        assert_eq!(multiplexer_access_point_demultiplexing_function.multiplexer_access_point_demultiplexing(&frame_data_unit_indication(Some(5))), Some(&multiplexer_access_point_channels[0]));
        assert_eq!(multiplexer_access_point_demultiplexing_function.multiplexer_access_point_demultiplexing(&frame_data_unit_indication(Some(6))), None);
        assert_eq!(multiplexer_access_point_demultiplexing_function.multiplexer_access_point_demultiplexing(&frame_data_unit_indication(None)), None);
    }
}
