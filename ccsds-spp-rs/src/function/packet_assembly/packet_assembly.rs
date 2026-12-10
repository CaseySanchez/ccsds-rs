pub use crate::function::packet_assembly::PacketAssemblyError;
pub use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;
pub use crate::service::octet_string_service::octet_string_request::OctetStringRequest;

use crate::protocol_data_unit::space_packet::SPACE_PACKET_MAXIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::SPACE_PACKET_MINIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::space_packet::packet_primary_header::PacketVersionNumber;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_primary_header_mut::PacketPrimaryHeaderMut;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::APPLICATION_PROCESS_IDENTIFIER_IDLE;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::PACKET_SEQUENCE_COUNT_OR_PACKET_NAME_MAXIMUM;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::SequenceFlags;
use crate::service::octet_string_service::PacketSequenceCountOrPacketName;

/// CCSDS 133.0-B-2 - 4.2.2 Packet Assembly Function
pub struct PacketAssembly {
    pub maximum_packet_length: usize,
    pub packet_sequence_count: u16,
}

impl PacketAssembly {
    /// CCSDS 133.0-B-2 - 4.2.2 Packet Assembly Function
    pub fn new(maximum_packet_length: usize, packet_sequence_count: u16) -> Result<Self, PacketAssemblyError> {
        if !(SPACE_PACKET_MINIMUM_LENGTH..=SPACE_PACKET_MAXIMUM_LENGTH).contains(&maximum_packet_length) {
            return Err(PacketAssemblyError::InvalidMaximumPacketLength);
        }

        if packet_sequence_count > PACKET_SEQUENCE_COUNT_OR_PACKET_NAME_MAXIMUM {
            return Err(PacketAssemblyError::InvalidPacketSequenceCount);
        }

        Ok(Self {
            maximum_packet_length,
            packet_sequence_count,
        })
    }

    /// CCSDS 133.0-B-2 - 4.2.2 Packet Assembly Function
    pub fn assemble<'b>(&mut self, octet_string_request: &OctetStringRequest<'_>, buffer: &'b mut [u8]) -> Result<SpacePacket<'b>, PacketAssemblyError> {
        let secondary_header_flag = SecondaryHeaderFlag::from(octet_string_request.secondary_header_indicator);

        if octet_string_request.application_process_identifier == APPLICATION_PROCESS_IDENTIFIER_IDLE && secondary_header_flag == SecondaryHeaderFlag::Present {
            return Err(PacketAssemblyError::IdlePacketSecondaryHeader);
        }

        let packet_name = match (octet_string_request.packet_type, octet_string_request.packet_sequence_count_or_packet_name) {
            (PacketType::Telecommand, None) => return Err(PacketAssemblyError::MissingPacketSequenceCountOrPacketName),
            (PacketType::Telecommand, Some(PacketSequenceCountOrPacketName::PacketName(packet_name))) => Some(packet_name),
            (PacketType::Telemetry, Some(PacketSequenceCountOrPacketName::PacketName(_))) => return Err(PacketAssemblyError::TelemetryPacketName),
            (_, Some(PacketSequenceCountOrPacketName::PacketSequenceCount(_))) => None,
            (PacketType::Telemetry, None) => None,
        };

        let octet_string = octet_string_request.octet_string.buffer;

        let packet_data_length = match octet_string.len().checked_sub(1) {
            Some(packet_data_length) => packet_data_length,
            None => return Err(PacketAssemblyError::InvalidOctetStringLength),
        };

        let packet_data_length = match u16::try_from(packet_data_length) {
            Ok(packet_data_length) => packet_data_length,
            Err(_) => return Err(PacketAssemblyError::InvalidOctetStringLength),
        };

        let packet_primary_header_start = 0usize;
        let packet_primary_header_end = packet_primary_header_start + PACKET_PRIMARY_HEADER_LENGTH;

        let packet_data_field_start = packet_primary_header_end;
        let packet_data_field_end = packet_data_field_start + octet_string.len();

        if packet_data_field_end > self.maximum_packet_length {
            return Err(PacketAssemblyError::PacketLengthExceedsMaximum);
        }

        if packet_data_field_end > buffer.len() {
            return Err(PacketAssemblyError::BufferTooSmall);
        }

        let packet_primary_header_buffer = &mut buffer[packet_primary_header_start..packet_primary_header_end];

        packet_primary_header_buffer.fill(0);

        let mut packet_primary_header = match PacketPrimaryHeaderMut::new(packet_primary_header_buffer) {
            Ok(packet_primary_header) => packet_primary_header,
            Err(packet_primary_header_error) => return Err(PacketAssemblyError::PacketPrimaryHeaderError(packet_primary_header_error)),
        };

        if let Err(packet_primary_header_error) = packet_primary_header.set_packet_version_number(PacketVersionNumber::Version1) {
            return Err(PacketAssemblyError::PacketPrimaryHeaderError(packet_primary_header_error));
        }

        let mut packet_identification = packet_primary_header.packet_identification_mut();

        packet_identification.set_packet_type(octet_string_request.packet_type);
        packet_identification.set_secondary_header_flag(secondary_header_flag);

        if let Err(packet_identification_error) = packet_identification.set_application_process_identifier(octet_string_request.application_process_identifier) {
            return Err(PacketAssemblyError::PacketIdentificationError(packet_identification_error));
        }

        let packet_sequence_count_or_packet_name = match packet_name {
            Some(packet_name) => packet_name,
            None => self.packet_sequence_count,
        };

        let mut packet_sequence_control = packet_primary_header.packet_sequence_control_mut();

        packet_sequence_control.set_sequence_flags(SequenceFlags::Unsegmented);

        if let Err(packet_sequence_control_error) = packet_sequence_control.set_packet_sequence_count_or_packet_name(packet_sequence_count_or_packet_name) {
            return Err(PacketAssemblyError::PacketSequenceControlError(packet_sequence_control_error));
        }

        packet_primary_header.set_packet_data_length(packet_data_length);

        buffer[packet_data_field_start..packet_data_field_end].copy_from_slice(octet_string);

        let buffer: &'b [u8] = buffer;

        let space_packet = match SpacePacket::new(&buffer[packet_primary_header_start..packet_data_field_end]) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => return Err(PacketAssemblyError::SpacePacketError(space_packet_error)),
        };

        if let Err(space_packet_error) = space_packet.validate() {
            return Err(PacketAssemblyError::SpacePacketError(space_packet_error));
        }

        if packet_name.is_none() {
            self.packet_sequence_count = (self.packet_sequence_count + 1) & PACKET_SEQUENCE_COUNT_OR_PACKET_NAME_MAXIMUM;
        }

        Ok(space_packet)
    }
}

#[cfg(test)]
mod test {
    use crate::function::packet_assembly::PacketAssemblyError;
    use crate::function::packet_assembly::packet_assembly::PacketAssembly;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
    use crate::service::octet_string_service::PacketSequenceCountOrPacketName;
    use crate::service::octet_string_service::SecondaryHeaderIndicator;
    use crate::service::octet_string_service::octet_string_request::OctetStringRequest;
    use crate::service_data_unit::octet_string::octet_string::OctetString;

    fn packet_assembly(maximum_packet_length: usize, packet_sequence_count: u16) -> PacketAssembly {
        match PacketAssembly::new(maximum_packet_length, packet_sequence_count) {
            Ok(packet_assembly) => packet_assembly,
            Err(packet_assembly_error) => panic!("invalid packet assembly: {:?}", packet_assembly_error),
        }
    }

    fn octet_string_request(buffer: &[u8], application_process_identifier: u16, secondary_header_indicator: SecondaryHeaderIndicator, packet_type: PacketType, packet_sequence_count_or_packet_name: Option<PacketSequenceCountOrPacketName>) -> OctetStringRequest<'_> {
        let octet_string = match OctetString::new(buffer) {
            Ok(octet_string) => octet_string,
            Err(octet_string_error) => panic!("invalid octet string: {:?}", octet_string_error),
        };

        match OctetStringRequest::new(octet_string, application_process_identifier, secondary_header_indicator, packet_type, packet_sequence_count_or_packet_name) {
            Ok(octet_string_request) => octet_string_request,
            Err(octet_string_service_error) => panic!("invalid octet string request: {:?}", octet_string_service_error),
        }
    }

    fn assemble(packet_assembly: &mut PacketAssembly, octet_string_request: &OctetStringRequest<'_>, expected: &[u8]) {
        let mut buffer = [0xFFu8; 16];

        match packet_assembly.assemble(octet_string_request, &mut buffer) {
            Ok(space_packet) => assert_eq!(space_packet.buffer, expected),
            Err(packet_assembly_error) => panic!("packet assembly failed: {:?}", packet_assembly_error),
        }
    }

    #[test]
    fn assembles_telemetry_packets_with_continuous_packet_sequence_count() {
        let mut packet_assembly = packet_assembly(64, 0x0000);
        let octet_string_buffer = [0xDE, 0xAD];
        let octet_string_request = octet_string_request(&octet_string_buffer, 0x123, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, None);

        assemble(&mut packet_assembly, &octet_string_request, &[0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD]);
        assemble(&mut packet_assembly, &octet_string_request, &[0x01, 0x23, 0xC0, 0x01, 0x00, 0x01, 0xDE, 0xAD]);
    }

    #[test]
    fn starts_from_configured_packet_sequence_count_and_wraps_modulo_16384() {
        let mut packet_assembly = packet_assembly(64, 0x3FFF);
        let octet_string_buffer = [0xDE];
        let octet_string_request = octet_string_request(&octet_string_buffer, 0x123, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, None);

        assemble(&mut packet_assembly, &octet_string_request, &[0x01, 0x23, 0xFF, 0xFF, 0x00, 0x00, 0xDE]);
        assemble(&mut packet_assembly, &octet_string_request, &[0x01, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE]);
    }

    #[test]
    fn writes_packet_name_for_telecommand() {
        let mut packet_assembly = packet_assembly(64, 0x0000);
        let octet_string_buffer = [0x11, 0x22, 0xAA];
        let octet_string_request = octet_string_request(&octet_string_buffer, 0x123, SecondaryHeaderIndicator::Present, PacketType::Telecommand, Some(PacketSequenceCountOrPacketName::PacketName(0x2A5C)));

        assemble(&mut packet_assembly, &octet_string_request, &[0x19, 0x23, 0xEA, 0x5C, 0x00, 0x02, 0x11, 0x22, 0xAA]);

        assert_eq!(packet_assembly.packet_sequence_count, 0x0000);
    }

    #[test]
    fn generates_packet_sequence_count_from_sequence_counter() {
        let mut packet_assembly = packet_assembly(64, 0x0005);
        let octet_string_buffer = [0xDE];
        let octet_string_request = octet_string_request(&octet_string_buffer, 0x123, SecondaryHeaderIndicator::Absent, PacketType::Telecommand, Some(PacketSequenceCountOrPacketName::PacketSequenceCount(0x2A5C)));

        assemble(&mut packet_assembly, &octet_string_request, &[0x11, 0x23, 0xC0, 0x05, 0x00, 0x00, 0xDE]);

        assert_eq!(packet_assembly.packet_sequence_count, 0x0006);
    }

    #[test]
    fn rejects_packet_name_for_telemetry() {
        let mut packet_assembly = packet_assembly(64, 0x0000);
        let octet_string_buffer = [0xDE];
        let octet_string_request = octet_string_request(&octet_string_buffer, 0x123, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, Some(PacketSequenceCountOrPacketName::PacketName(0x0001)));
        let mut buffer = [0u8; 16];

        assert_eq!(packet_assembly.assemble(&octet_string_request, &mut buffer).err(), Some(PacketAssemblyError::TelemetryPacketName));
    }

    #[test]
    fn rejects_idle_packet_with_packet_secondary_header() {
        let mut packet_assembly = packet_assembly(64, 0x0000);
        let octet_string_buffer = [0xDE];
        let octet_string_request = octet_string_request(&octet_string_buffer, 0x7FF, SecondaryHeaderIndicator::Present, PacketType::Telemetry, None);
        let mut buffer = [0u8; 16];

        assert_eq!(packet_assembly.assemble(&octet_string_request, &mut buffer).err(), Some(PacketAssemblyError::IdlePacketSecondaryHeader));
    }

    #[test]
    fn rejects_packet_length_exceeding_maximum() {
        let mut packet_assembly = packet_assembly(8, 0x0000);
        let octet_string_buffer = [0xDE, 0xAD, 0xBE];
        let octet_string_request = octet_string_request(&octet_string_buffer, 0x123, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, None);
        let mut buffer = [0u8; 16];

        assert_eq!(packet_assembly.assemble(&octet_string_request, &mut buffer).err(), Some(PacketAssemblyError::PacketLengthExceedsMaximum));
        assert_eq!(packet_assembly.packet_sequence_count, 0x0000);
    }

    #[test]
    fn rejects_buffer_too_small() {
        let mut packet_assembly = packet_assembly(64, 0x0000);
        let octet_string_buffer = [0xDE, 0xAD, 0xBE];
        let octet_string_request = octet_string_request(&octet_string_buffer, 0x123, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, None);
        let mut buffer = [0u8; 8];

        assert_eq!(packet_assembly.assemble(&octet_string_request, &mut buffer).err(), Some(PacketAssemblyError::BufferTooSmall));
    }

    #[test]
    fn rejects_invalid_configuration() {
        assert_eq!(PacketAssembly::new(6, 0x0000).err(), Some(PacketAssemblyError::InvalidMaximumPacketLength));
        assert_eq!(PacketAssembly::new(65543, 0x0000).err(), Some(PacketAssemblyError::InvalidMaximumPacketLength));
        assert_eq!(PacketAssembly::new(64, 0x4000).err(), Some(PacketAssemblyError::InvalidPacketSequenceCount));
    }
}
