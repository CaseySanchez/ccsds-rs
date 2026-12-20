use crate::function::FrameDataUnitRequest;
use crate::function::managed_parameters::PacketTransferManagedParameters;
use crate::function::managed_parameters::PresenceOfSegmentHeader;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::TcSpaceDataLinkProtocolParameters;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

pub use crate::function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunctionError;

/// CCSDS 232.0-B-4 - 4.3.4 VC Packet Processing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelPacketProcessingFunction<'c> {
    virtual_channel: VirtualChannelManagedParameters<'c>,
    packet_transfer: PacketTransferManagedParameters<'c>,
}

impl<'c> VirtualChannelPacketProcessingFunction<'c> {
    /// CCSDS 232.0-B-4 - 4.3.4 VC Packet Processing Function
    pub fn new(virtual_channel: VirtualChannelManagedParameters<'c>) -> Result<Self, VirtualChannelPacketProcessingFunctionError> {
        match virtual_channel.presence_of_segment_header {
            PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::Packets { packet_transfer, .. }, .. } => Ok(Self { virtual_channel, packet_transfer }),
            _ => Err(VirtualChannelPacketProcessingFunctionError::InvalidDataFieldContent),
        }
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.virtual_channel.matches(global_virtual_channel_identifier)
    }

    /// CCSDS 232.0-B-4 - 4.3.4 VC Packet Processing Function
    pub fn process<'a, PacketBuffer: AsRef<[u8]>, Parameters: TcSpaceDataLinkProtocolParameters>(&self, virtual_channel_packet_request: &'a VirtualChannelPacketRequest<PacketBuffer, Parameters>) -> Result<FrameDataUnitRequest<'a, Parameters>, VirtualChannelPacketProcessingFunctionError> {
        if !self.virtual_channel.matches(&virtual_channel_packet_request.global_virtual_channel_identifier) {
            return Err(VirtualChannelPacketProcessingFunctionError::UnmanagedServiceAccessPoint);
        }

        if !self.packet_transfer.valid_packet_version_numbers.contains(&virtual_channel_packet_request.packet_version_number) {
            return Err(VirtualChannelPacketProcessingFunctionError::InvalidPacketVersionNumber);
        }

        if virtual_channel_packet_request.packet.as_ref().len() > self.packet_transfer.maximum_packet_length {
            return Err(VirtualChannelPacketProcessingFunctionError::InvalidPacketLength);
        }

        Ok(FrameDataUnitRequest {
            global_virtual_channel_identifier: virtual_channel_packet_request.global_virtual_channel_identifier,
            segment_header: None,
            user_data: virtual_channel_packet_request.packet.as_ref(),
            service_type: virtual_channel_packet_request.service_type,
            service_data_unit_identifier: Some(virtual_channel_packet_request.service_data_unit_identifier),
        })
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::Blocking;
    use crate::function::managed_parameters::PresenceOfSegmentHeader;
    use crate::function::managed_parameters::VirtualChannelDataFieldContent;
    use crate::function::managed_parameters::test::PACKET_TRANSFER;
    use crate::function::managed_parameters::test::VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunctionError;
    use crate::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunction;
    use crate::service::ServiceType;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    fn request(packet: &[u8], virtual_channel_identifier: u8, packet_version_number: u8) -> VirtualChannelPacketRequest<&'_ [u8], TestParameters> {
        VirtualChannelPacketRequest { packet, global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, virtual_channel_identifier), packet_version_number, service_data_unit_identifier: 3, service_type: ServiceType::SequenceControlled }
    }

    fn function() -> VirtualChannelPacketProcessingFunction<'static> {
        let presence_of_segment_header = PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::Packets { blocking: Blocking::Prohibited, packet_transfer: PACKET_TRANSFER }, space_data_link_security: None };

        match VirtualChannelPacketProcessingFunction::new(virtual_channel(2, presence_of_segment_header)) {
            Ok(function) => function,
            Err(error) => panic!("{:?}", error),
        }
    }

    #[test]
    fn validates_managed_parameters() {
        let presence_of_segment_header = PresenceOfSegmentHeader::Present { valid_multiplexer_access_point_identifiers: &VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS };

        assert_eq!(VirtualChannelPacketProcessingFunction::new(virtual_channel(1, presence_of_segment_header)), Err(VirtualChannelPacketProcessingFunctionError::InvalidDataFieldContent));
    }

    #[test]
    fn processes_packet() {
        let function = function();
        let packet = [0x11; 10];

        assert!(function.matches(&global_virtual_channel_identifier(0x2A, 2)));

        let virtual_channel_packet_request = request(&packet, 2, 0);

        let frame_data_unit_request = match function.process(&virtual_channel_packet_request) {
            Ok(frame_data_unit_request) => frame_data_unit_request,
            Err(error) => panic!("{:?}", error),
        };

        assert_eq!(frame_data_unit_request.global_virtual_channel_identifier, global_virtual_channel_identifier(0x2A, 2));
        assert_eq!(frame_data_unit_request.segment_header, None);
        assert_eq!(frame_data_unit_request.user_data, &packet[..]);
        assert_eq!(frame_data_unit_request.service_type, ServiceType::SequenceControlled);
        assert_eq!(frame_data_unit_request.service_data_unit_identifier, Some(3));
    }

    #[test]
    fn rejects_invalid_requests() {
        let function = function();
        let packet = [0x11; 10];
        let oversized_packet = [0x11; 65];

        assert_eq!(function.process(&request(&packet, 1, 0)).err(), Some(VirtualChannelPacketProcessingFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(function.process(&request(&packet, 2, 1)).err(), Some(VirtualChannelPacketProcessingFunctionError::InvalidPacketVersionNumber));
        assert_eq!(function.process(&request(&oversized_packet, 2, 0)).err(), Some(VirtualChannelPacketProcessingFunctionError::InvalidPacketLength));
    }
}
