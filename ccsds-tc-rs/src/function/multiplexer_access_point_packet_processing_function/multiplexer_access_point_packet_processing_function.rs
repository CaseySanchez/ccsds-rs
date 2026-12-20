use crate::function::FrameDataUnitRequests;
use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::PacketTransferManagedParameters;
use crate::function::managed_parameters::Segmentation;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SEGMENT_HEADER_LENGTH;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::TcSpaceDataLinkProtocolParameters;
use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;

pub use crate::function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunctionError;

/// CCSDS 232.0-B-4 - 4.3.1 MAP Packet Processing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MultiplexerAccessPointPacketProcessingFunction<'c> {
    multiplexer_access_point_channel: MultiplexerAccessPointChannelManagedParameters<'c>,
    packet_transfer: PacketTransferManagedParameters<'c>,
}

impl<'c> MultiplexerAccessPointPacketProcessingFunction<'c> {
    /// CCSDS 232.0-B-4 - 4.3.1 MAP Packet Processing Function
    pub fn new(multiplexer_access_point_channel: MultiplexerAccessPointChannelManagedParameters<'c>) -> Result<Self, MultiplexerAccessPointPacketProcessingFunctionError> {
        if let Err(managed_parameters_error) = multiplexer_access_point_channel.validate() {
            return Err(MultiplexerAccessPointPacketProcessingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        match multiplexer_access_point_channel.data_field_content {
            MultiplexerAccessPointDataFieldContent::Packets { packet_transfer, .. } => Ok(Self { multiplexer_access_point_channel, packet_transfer }),
            MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit => Err(MultiplexerAccessPointPacketProcessingFunctionError::InvalidDataFieldContent),
        }
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn matches(&self, global_multiplexer_access_point_identifier: &GlobalMultiplexerAccessPointIdentifier) -> bool {
        self.multiplexer_access_point_channel.matches(global_multiplexer_access_point_identifier)
    }

    /// CCSDS 232.0-B-4 - 4.3.1 MAP Packet Processing Function
    pub fn process<'a, PacketBuffer: AsRef<[u8]>, Parameters: TcSpaceDataLinkProtocolParameters>(&self, multiplexer_access_point_packet_request: &'a MultiplexerAccessPointPacketRequest<PacketBuffer, Parameters>) -> Result<FrameDataUnitRequests<'a, Parameters>, MultiplexerAccessPointPacketProcessingFunctionError> {
        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier {
            global_virtual_channel_identifier: multiplexer_access_point_packet_request.global_virtual_channel_identifier,
            multiplexer_access_point_identifier: multiplexer_access_point_packet_request.multiplexer_access_point_identifier,
        };

        if !self.multiplexer_access_point_channel.matches(&global_multiplexer_access_point_identifier) {
            return Err(MultiplexerAccessPointPacketProcessingFunctionError::UnmanagedServiceAccessPoint);
        }

        if !self.packet_transfer.valid_packet_version_numbers.contains(&multiplexer_access_point_packet_request.packet_version_number) {
            return Err(MultiplexerAccessPointPacketProcessingFunctionError::InvalidPacketVersionNumber);
        }

        let packet_length = multiplexer_access_point_packet_request.packet.as_ref().len();

        if packet_length > self.packet_transfer.maximum_packet_length {
            return Err(MultiplexerAccessPointPacketProcessingFunctionError::InvalidPacketLength);
        }

        let maximum_user_data_length = self.multiplexer_access_point_channel.maximum_frame_data_unit_length.saturating_sub(SEGMENT_HEADER_LENGTH);

        if packet_length > maximum_user_data_length && (self.multiplexer_access_point_channel.segmentation == Segmentation::Prohibited || maximum_user_data_length == 0) {
            return Err(MultiplexerAccessPointPacketProcessingFunctionError::SegmentationProhibited);
        }

        Ok(FrameDataUnitRequests::new(multiplexer_access_point_packet_request.packet.as_ref(), maximum_user_data_length, global_multiplexer_access_point_identifier, multiplexer_access_point_packet_request.service_type, multiplexer_access_point_packet_request.service_data_unit_identifier))
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::Blocking;
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
    use crate::function::managed_parameters::Segmentation;
    use crate::function::managed_parameters::test::PACKET_TRANSFER;
    use crate::function::managed_parameters::test::multiplexer_access_point_channel;
    use crate::function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunctionError;
    use crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunction;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::service::GlobalMultiplexerAccessPointIdentifier;
    use crate::service::ServiceType;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;

    const PACKETS: MultiplexerAccessPointDataFieldContent<'static> = MultiplexerAccessPointDataFieldContent::Packets { blocking: Blocking::Prohibited, packet_transfer: PACKET_TRANSFER };

    fn request(packet: &[u8], multiplexer_access_point_identifier: u8, packet_version_number: u8) -> MultiplexerAccessPointPacketRequest<&'_ [u8], TestParameters> {
        match MultiplexerAccessPointPacketRequest::new(packet, global_virtual_channel_identifier(0x2A, 1), multiplexer_access_point_identifier, packet_version_number, 7, ServiceType::SequenceControlled) {
            Ok(request) => request,
            Err(service_error) => panic!("{:?}", service_error),
        }
    }

    fn function(segmentation: Segmentation) -> MultiplexerAccessPointPacketProcessingFunction<'static> {
        let mut channel = multiplexer_access_point_channel(5, PACKETS, 25, None);

        channel.segmentation = segmentation;

        match MultiplexerAccessPointPacketProcessingFunction::new(channel) {
            Ok(function) => function,
            Err(error) => panic!("{:?}", error),
        }
    }

    #[test]
    fn validates_managed_parameters() {
        assert_eq!(MultiplexerAccessPointPacketProcessingFunction::new(multiplexer_access_point_channel(5, MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 25, None)), Err(MultiplexerAccessPointPacketProcessingFunctionError::InvalidDataFieldContent));
        assert_eq!(MultiplexerAccessPointPacketProcessingFunction::new(multiplexer_access_point_channel(64, PACKETS, 25, None)), Err(MultiplexerAccessPointPacketProcessingFunctionError::ManagedParametersError(ManagedParametersError::InvalidMultiplexerAccessPointIdentifier)));
    }

    #[test]
    fn matches_global_multiplexer_access_point_identifier() {
        let function = function(Segmentation::Prohibited);

        assert!(function.matches(&GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 1), multiplexer_access_point_identifier: 5 }));
        assert!(!function.matches(&GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 1), multiplexer_access_point_identifier: 6 }));
    }

    #[test]
    fn processes_unsegmented_packet() {
        let function = function(Segmentation::Prohibited);
        let packet = [0x11; 24];

        let multiplexer_access_point_packet_request = request(&packet, 5, 0);

        let mut frame_data_unit_requests = match function.process(&multiplexer_access_point_packet_request) {
            Ok(frame_data_unit_requests) => frame_data_unit_requests,
            Err(error) => panic!("{:?}", error),
        };

        let frame_data_unit_request = match frame_data_unit_requests.next() {
            Some(frame_data_unit_request) => frame_data_unit_request,
            None => panic!("missing frame data unit"),
        };

        assert_eq!(frame_data_unit_request.global_virtual_channel_identifier, global_virtual_channel_identifier(0x2A, 1));
        assert_eq!(frame_data_unit_request.segment_header.map(|segment_header| (segment_header.sequence_flags, segment_header.multiplexer_access_point_identifier)), Some((SequenceFlags::NoSegmentation, 5)));
        assert_eq!(frame_data_unit_request.user_data, &packet[..]);
        assert_eq!(frame_data_unit_request.service_type, ServiceType::SequenceControlled);
        assert_eq!(frame_data_unit_request.service_data_unit_identifier, Some(7));
        assert!(frame_data_unit_requests.next().is_none());
    }

    #[test]
    fn segments_packet() {
        let function = function(Segmentation::Permitted { maximum_multiplexer_access_point_service_data_unit_length: 64 });
        let packet = [0x22; 60];

        let multiplexer_access_point_packet_request = request(&packet, 5, 0);

        let frame_data_unit_requests = match function.process(&multiplexer_access_point_packet_request) {
            Ok(frame_data_unit_requests) => frame_data_unit_requests,
            Err(error) => panic!("{:?}", error),
        };

        let expected = [(SequenceFlags::FirstPortion, 24), (SequenceFlags::ContinuingPortion, 24), (SequenceFlags::LastPortion, 12)];
        let mut count = 0;

        for (frame_data_unit_request, (sequence_flags, length)) in frame_data_unit_requests.zip(expected) {
            assert_eq!(frame_data_unit_request.segment_header.map(|segment_header| segment_header.sequence_flags), Some(sequence_flags));
            assert_eq!(frame_data_unit_request.user_data.len(), length);

            count += 1;
        }

        assert_eq!(count, expected.len());
    }

    #[test]
    fn rejects_invalid_requests() {
        let function = function(Segmentation::Prohibited);
        let packet = [0x33; 24];
        let oversized_packet = [0x33; 65];
        let segmented_packet = [0x33; 25];

        assert_eq!(function.process(&request(&packet, 6, 0)).err(), Some(MultiplexerAccessPointPacketProcessingFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(function.process(&request(&packet, 5, 1)).err(), Some(MultiplexerAccessPointPacketProcessingFunctionError::InvalidPacketVersionNumber));
        assert_eq!(function.process(&request(&oversized_packet, 5, 0)).err(), Some(MultiplexerAccessPointPacketProcessingFunctionError::InvalidPacketLength));
        assert_eq!(function.process(&request(&segmented_packet, 5, 0)).err(), Some(MultiplexerAccessPointPacketProcessingFunctionError::SegmentationProhibited));
    }
}
