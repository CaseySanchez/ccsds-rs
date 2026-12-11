use crate::function::FrameDataUnitIndication;
use crate::function::PacketLengthField;
use crate::function::Packets;
use crate::function::managed_parameters::Blocking;
use crate::function::managed_parameters::PacketTransferManagedParameters;
use crate::function::managed_parameters::PresenceOfSegmentHeader;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::PacketQualityIndicator;
use crate::service::ServiceType;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;
use crate::service_data_unit::packet::packet::Packet;

pub use crate::function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunctionError;

/// CCSDS 232.0-B-4 - 4.4.4 VC Packet Extraction Function
pub struct VirtualChannelPacketExtractionFunction<'c, Length> {
    virtual_channel: VirtualChannelManagedParameters<'c>,
    blocking: Blocking,
    packet_transfer: PacketTransferManagedParameters<'c>,
    packet_length_field: Length,
}

impl<'c, Length: PacketLengthField> VirtualChannelPacketExtractionFunction<'c, Length> {
    /// CCSDS 232.0-B-4 - 4.4.4 VC Packet Extraction Function
    pub fn new(virtual_channel: VirtualChannelManagedParameters<'c>, packet_length_field: Length) -> Result<Self, VirtualChannelPacketExtractionFunctionError> {
        match virtual_channel.presence_of_segment_header {
            PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::Packets { blocking, packet_transfer }, .. } => Ok(Self { virtual_channel, blocking, packet_transfer, packet_length_field }),
            _ => Err(VirtualChannelPacketExtractionFunctionError::InvalidDataFieldContent),
        }
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.virtual_channel.matches(global_virtual_channel_identifier)
    }

    /// CCSDS 232.0-B-4 - 4.4.4 VC Packet Extraction Function
    pub fn extract<'a>(&'a self, frame_data_unit_indication: &FrameDataUnitIndication<'a>) -> Result<VirtualChannelPackets<'a, Length>, VirtualChannelPacketExtractionFunctionError> {
        if !self.virtual_channel.matches(&frame_data_unit_indication.global_virtual_channel_identifier) {
            return Err(VirtualChannelPacketExtractionFunctionError::UnmanagedServiceAccessPoint);
        }

        Ok(VirtualChannelPackets {
            packets: Packets::new(frame_data_unit_indication.user_data, self.blocking, &self.packet_length_field),
            packet_transfer: &self.packet_transfer,
            packet_length_field: &self.packet_length_field,
            global_virtual_channel_identifier: frame_data_unit_indication.global_virtual_channel_identifier,
            service_type: frame_data_unit_indication.service_type,
        })
    }
}

/// CCSDS 232.0-B-4 - 4.4.4 VC Packet Extraction Function
pub struct VirtualChannelPackets<'a, Length> {
    packets: Packets<'a, 'a, Length>,
    packet_transfer: &'a PacketTransferManagedParameters<'a>,
    packet_length_field: &'a Length,
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    service_type: ServiceType,
}

impl<'a, Length: PacketLengthField> Iterator for VirtualChannelPackets<'a, Length> {
    type Item = VirtualChannelPacketIndication<'a>;

    /// CCSDS 232.0-B-4 - 3.4.3.4 VCP.indication
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let (packet, complete) = match self.packets.next() {
                Some(packet) => packet,
                None => return None,
            };

            if !complete && !self.packet_transfer.incomplete_packets_required {
                continue;
            }

            let packet_version_number = match self.packet_length_field.packet_version_number(packet) {
                Some(packet_version_number) if self.packet_transfer.valid_packet_version_numbers.contains(&packet_version_number) => packet_version_number,
                _ => continue,
            };

            let packet_quality_indicator = match (self.packet_transfer.incomplete_packets_required, complete) {
                (true, true) => Some(PacketQualityIndicator::Complete),
                (true, false) => Some(PacketQualityIndicator::Partial),
                (false, _) => None,
            };

            return Some(VirtualChannelPacketIndication {
                packet: Packet::new(packet),
                global_virtual_channel_identifier: self.global_virtual_channel_identifier,
                packet_version_number,
                service_type: Some(self.service_type),
                packet_quality_indicator,
                verification_status_code: None,
            });
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::FrameDataUnitIndication;
    use crate::function::managed_parameters::Blocking;
    use crate::function::managed_parameters::PacketTransferManagedParameters;
    use crate::function::managed_parameters::PresenceOfSegmentHeader;
    use crate::function::managed_parameters::VirtualChannelDataFieldContent;
    use crate::function::managed_parameters::test::PACKET_TRANSFER;
    use crate::function::managed_parameters::test::VALID_PACKET_VERSION_NUMBERS;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::test::SpacePacketLengthField;
    use crate::function::test::space_packet;
    use crate::function::test::versioned_space_packet;
    use crate::function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunctionError;
    use crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction;
    use crate::service::PacketQualityIndicator;
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;

    fn function(blocking: Blocking, packet_transfer: PacketTransferManagedParameters<'static>) -> VirtualChannelPacketExtractionFunction<'static, SpacePacketLengthField> {
        let presence_of_segment_header = PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::Packets { blocking, packet_transfer }, space_data_link_security: None };

        match VirtualChannelPacketExtractionFunction::new(virtual_channel(2, presence_of_segment_header), SpacePacketLengthField) {
            Ok(function) => function,
            Err(error) => panic!("{:?}", error),
        }
    }

    fn frame_data_unit_indication(virtual_channel_identifier: u8, user_data: &[u8]) -> FrameDataUnitIndication<'_> {
        FrameDataUnitIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, virtual_channel_identifier), segment_header: None, user_data, service_type: ServiceType::Expedited }
    }

    #[test]
    fn validates_managed_parameters() {
        let presence_of_segment_header = PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit, space_data_link_security: None };

        assert!(matches!(VirtualChannelPacketExtractionFunction::new(virtual_channel(2, presence_of_segment_header), SpacePacketLengthField), Err(VirtualChannelPacketExtractionFunctionError::InvalidDataFieldContent)));
    }

    #[test]
    fn extracts_blocked_packets() {
        let function = function(Blocking::Permitted, PACKET_TRANSFER);
        let first = space_packet::<8>(0x11);
        let second = versioned_space_packet::<9>(1, 0x22);
        let third = space_packet::<10>(0x33);
        let mut user_data = [0u8; 27];

        let first_start = 0usize;
        let first_end = first_start + first.len();
        let second_start = first_end;
        let second_end = second_start + second.len();
        let third_start = second_end;
        let third_end = third_start + third.len();

        user_data[first_start..first_end].copy_from_slice(&first);
        user_data[second_start..second_end].copy_from_slice(&second);
        user_data[third_start..third_end].copy_from_slice(&third);

        let frame_data_unit_indication = frame_data_unit_indication(2, &user_data);

        let mut packets = match function.extract(&frame_data_unit_indication) {
            Ok(packets) => packets,
            Err(error) => panic!("{:?}", error),
        };

        match packets.next() {
            Some(indication) => {
                assert_eq!(indication.packet.buffer, &first);
                assert_eq!(indication.global_virtual_channel_identifier, global_virtual_channel_identifier(0x2A, 2));
                assert_eq!(indication.packet_version_number, 0);
                assert_eq!(indication.service_type, Some(ServiceType::Expedited));
                assert_eq!(indication.packet_quality_indicator, None);
            },
            None => panic!("missing packet"),
        }

        match packets.next() {
            Some(indication) => assert_eq!(indication.packet.buffer, &third),
            None => panic!("missing packet"),
        }

        assert!(packets.next().is_none());
    }

    #[test]
    fn delivers_partial_packets_when_required() {
        let packet_transfer = PacketTransferManagedParameters { valid_packet_version_numbers: &VALID_PACKET_VERSION_NUMBERS, maximum_packet_length: 64, incomplete_packets_required: true };
        let function = function(Blocking::Permitted, packet_transfer);
        let packet = space_packet::<10>(0x44);
        let packet_start = 0usize;
        let packet_end = 7usize;
        let frame_data_unit_indication = frame_data_unit_indication(2, &packet[packet_start..packet_end]);

        let mut packets = match function.extract(&frame_data_unit_indication) {
            Ok(packets) => packets,
            Err(error) => panic!("{:?}", error),
        };

        match packets.next() {
            Some(indication) => assert_eq!(indication.packet_quality_indicator, Some(PacketQualityIndicator::Partial)),
            None => panic!("missing packet"),
        }

        assert!(packets.next().is_none());
    }

    #[test]
    fn rejects_unmanaged_virtual_channels() {
        let function = function(Blocking::Prohibited, PACKET_TRANSFER);
        let packet = space_packet::<10>(0x55);

        assert!(matches!(function.extract(&frame_data_unit_indication(3, &packet)), Err(VirtualChannelPacketExtractionFunctionError::UnmanagedServiceAccessPoint)));
    }
}
