pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_data_field::PacketDataField;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_primary_header::PacketPrimaryHeader;

pub use crate::protocol_data_unit::space_packet::SpacePacketError;

use crate::protocol_data_unit::space_packet::SPACE_PACKET_MAXIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::SPACE_PACKET_MINIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;

/// CCSDS 133.0-B-2 - 4.1.1 Space Packet Overview
pub struct SpacePacket<'a> {
    buffer: &'a [u8],
}

impl<'a> SpacePacket<'a> {
    /// CCSDS 133.0-B-2 - 4.1.2 Space Packet Requirements
    pub fn new(buffer: &'a [u8]) -> Result<Self, SpacePacketError> {
        if buffer.len() < SPACE_PACKET_MINIMUM_LENGTH || buffer.len() > SPACE_PACKET_MAXIMUM_LENGTH {
            return Err(SpacePacketError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.1 Space Packet Overview
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.2 Space Packet Requirements
    pub fn validate(&self) -> Result<(), SpacePacketError> {
        let packet_primary_header = self.packet_primary_header();

        if let Err(packet_primary_header_error) = packet_primary_header.validate() {
            return Err(SpacePacketError::PacketPrimaryHeaderError(packet_primary_header_error));
        }

        if usize::from(packet_primary_header.packet_data_length()) + 1 != self.packet_data_field().buffer().len() {
            return Err(SpacePacketError::PacketDataLengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 133.0-B-2 - 4.1.3 Packet Primary Header
    pub fn packet_primary_header(&self) -> PacketPrimaryHeader<'a> {
        let packet_primary_header_start = 0usize;
        let packet_primary_header_end = packet_primary_header_start + PACKET_PRIMARY_HEADER_LENGTH;

        match PacketPrimaryHeader::new(&self.buffer[packet_primary_header_start..packet_primary_header_end]) {
            Ok(packet_primary_header) => packet_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4 Packet Data Field
    pub fn packet_data_field(&self) -> PacketDataField<'a> {
        let packet_data_field_start = PACKET_PRIMARY_HEADER_LENGTH;
        let packet_data_field_end = self.buffer.len();

        match PacketDataField::new(&self.buffer[packet_data_field_start..packet_data_field_end]) {
            Ok(packet_data_field) => packet_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.3 Packet Primary Header
    pub fn into_packet_primary_header(self) -> PacketPrimaryHeader<'a> {
        let packet_primary_header_start = 0usize;
        let packet_primary_header_end = packet_primary_header_start + PACKET_PRIMARY_HEADER_LENGTH;

        match PacketPrimaryHeader::new(&self.buffer[packet_primary_header_start..packet_primary_header_end]) {
            Ok(packet_primary_header) => packet_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4 Packet Data Field
    pub fn into_packet_data_field(self) -> PacketDataField<'a> {
        let packet_data_field_start = PACKET_PRIMARY_HEADER_LENGTH;
        let packet_data_field_end = self.buffer.len();

        match PacketDataField::new(&self.buffer[packet_data_field_start..packet_data_field_end]) {
            Ok(packet_data_field) => packet_data_field,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::SpacePacketError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::PacketPrimaryHeaderError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketIdentificationError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::SequenceFlags;
    use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;

    fn space_packet(buffer: &[u8]) -> SpacePacket<'_> {
        match SpacePacket::new(buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        }
    }

    #[test]
    fn splits_packet_primary_header_and_packet_data_field() {
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x03, 0xDE, 0xAD, 0xBE, 0xEF];
        let space_packet = space_packet(&buffer);

        let packet_primary_header = space_packet.packet_primary_header();
        let packet_identification = packet_primary_header.packet_identification();
        let packet_sequence_control = packet_primary_header.packet_sequence_control();

        assert_eq!(packet_primary_header.buffer(), &[0x01, 0x23, 0xC0, 0x00, 0x00, 0x03]);
        assert_eq!(packet_identification.packet_type(), PacketType::Telemetry);
        assert_eq!(packet_identification.secondary_header_flag(), SecondaryHeaderFlag::Absent);
        assert_eq!(packet_identification.application_process_identifier(), 0x123);
        assert_eq!(packet_sequence_control.sequence_flags(), SequenceFlags::Unsegmented);
        assert_eq!(space_packet.buffer(), &buffer);
        assert_eq!(space_packet.packet_data_field().buffer(), &[0xDE, 0xAD, 0xBE, 0xEF]);
        assert_eq!(space_packet.validate(), Ok(()));
    }

    #[test]
    fn accepts_minimum_length() {
        let buffer = [0x07, 0xFF, 0xC0, 0x00, 0x00, 0x00, 0x55];
        let space_packet = space_packet(&buffer);

        assert_eq!(space_packet.packet_primary_header().packet_identification().application_process_identifier(), 0x7FF);
        assert_eq!(space_packet.packet_data_field().buffer(), &[0x55]);
        assert_eq!(space_packet.validate(), Ok(()));
    }

    #[test]
    fn rejects_invalid_lengths() {
        let packet_primary_header_only = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x00];
        let oversized = [0u8; 65543];

        assert_eq!(SpacePacket::new(&packet_primary_header_only).err(), Some(SpacePacketError::InvalidLength));
        assert_eq!(SpacePacket::new(&oversized).err(), Some(SpacePacketError::InvalidLength));
    }

    #[test]
    fn rejects_packet_data_length_mismatch() {
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x04, 0xDE, 0xAD, 0xBE, 0xEF];

        assert_eq!(space_packet(&buffer).validate(), Err(SpacePacketError::PacketDataLengthMismatch));
    }

    #[test]
    fn rejects_reserved_packet_version_number() {
        let buffer = [0x21, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        assert_eq!(space_packet(&buffer).validate(), Err(SpacePacketError::PacketPrimaryHeaderError(PacketPrimaryHeaderError::InvalidPacketVersionNumber)));
    }

    #[test]
    fn rejects_idle_packet_with_secondary_header_flag_present() {
        let buffer = [0x0F, 0xFF, 0xC0, 0x00, 0x00, 0x00, 0x55];

        assert_eq!(space_packet(&buffer).validate(), Err(SpacePacketError::PacketPrimaryHeaderError(PacketPrimaryHeaderError::PacketIdentificationError(PacketIdentificationError::IdlePacketSecondaryHeader))));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        let octets = match SpacePacket::new(&buffer) {
            Ok(space_packet) => space_packet.buffer(),
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        };

        assert_eq!(octets, &[0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD]);
    }

    #[test]
    fn into_subfields_outlive_space_packet() {
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        let packet_primary_header = space_packet(&buffer).into_packet_primary_header();
        let packet_data_field = space_packet(&buffer).into_packet_data_field();

        assert_eq!(packet_primary_header.buffer(), &[0x01, 0x23, 0xC0, 0x00, 0x00, 0x01]);
        assert_eq!(packet_data_field.buffer(), &[0xDE, 0xAD]);
    }
}
