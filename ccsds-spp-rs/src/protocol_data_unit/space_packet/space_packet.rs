pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_primary_header::PacketPrimaryHeader;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_data_field::PacketDataField;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_data_field::PacketSecondaryHeader;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_data_field::UserDataField;

pub use crate::protocol_data_unit::space_packet::SpacePacketError;

use crate::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;

use crate::protocol_data_unit::space_packet::SPACE_PACKET_MAXIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::SPACE_PACKET_MINIMUM_LENGTH;

/// CCSDS 133.0-B-2 - 4.1.1 Space Packet Overview
pub struct SpacePacket<'a> {
    pub buffer: &'a [u8],
    pub packet_primary_header: PacketPrimaryHeader<'a>,
    pub packet_data_field: PacketDataField<'a>,
}

impl<'a> SpacePacket<'a> {
    /// CCSDS 133.0-B-2 - 4.1.2 Space Packet Requirements
    pub fn new(buffer: &'a [u8]) -> Result<Self, SpacePacketError> {
        if buffer.len() < SPACE_PACKET_MINIMUM_LENGTH || buffer.len() > SPACE_PACKET_MAXIMUM_LENGTH {
            return Err(SpacePacketError::InvalidLength);
        }

        let packet_primary_header_start = 0usize;
        let packet_primary_header_end = packet_primary_header_start + PACKET_PRIMARY_HEADER_LENGTH;

        let packet_primary_header = match PacketPrimaryHeader::new(&buffer[packet_primary_header_start..packet_primary_header_end]) {
            Ok(packet_primary_header) => packet_primary_header,
            Err(packet_primary_header_error) => return Err(SpacePacketError::PacketPrimaryHeaderError(packet_primary_header_error)),
        };

        let packet_data_field_start = packet_primary_header_end;
        let packet_data_field_end = buffer.len();

        let packet_data_field = match PacketDataField::new(&buffer[packet_data_field_start..packet_data_field_end]) {
            Ok(packet_data_field) => packet_data_field,
            Err(packet_data_field_error) => return Err(SpacePacketError::PacketDataFieldError(packet_data_field_error)),
        };

        Ok(Self {
            buffer,
            packet_primary_header,
            packet_data_field,
        })
    }

    /// CCSDS 133.0-B-2 - 4.1.2 Space Packet Requirements
    pub fn validate(&self) -> Result<(), SpacePacketError> {
        if let Err(packet_primary_header_error) = self.packet_primary_header.validate() {
            return Err(SpacePacketError::PacketPrimaryHeaderError(packet_primary_header_error));
        }

        if usize::from(self.packet_primary_header.packet_data_length()) + 1 != self.packet_data_field.buffer.len() {
            return Err(SpacePacketError::PacketDataLengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2 Packet Secondary Header
    pub fn packet_secondary_header(&self, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Option<PacketSecondaryHeader<'a>>, SpacePacketError> {
        let secondary_header_flag = self.packet_primary_header.packet_identification().secondary_header_flag();

        match self.packet_data_field.packet_secondary_header(secondary_header_flag, time_code_field_length, ancillary_data_field_length) {
            Ok(packet_secondary_header) => Ok(packet_secondary_header),
            Err(packet_data_field_error) => Err(SpacePacketError::PacketDataFieldError(packet_data_field_error)),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn user_data_field(&self, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Option<UserDataField<'a>>, SpacePacketError> {
        let secondary_header_flag = self.packet_primary_header.packet_identification().secondary_header_flag();

        match self.packet_data_field.user_data_field(secondary_header_flag, time_code_field_length, ancillary_data_field_length) {
            Ok(user_data_field) => Ok(user_data_field),
            Err(packet_data_field_error) => Err(SpacePacketError::PacketDataFieldError(packet_data_field_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::SpacePacketError;
    use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;
    use crate::protocol_data_unit::space_packet::packet_data_field::PacketDataFieldError;
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::PacketSecondaryHeaderError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::PacketPrimaryHeaderError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketIdentificationError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::SequenceFlags;

    fn space_packet(buffer: &[u8]) -> SpacePacket<'_> {
        match SpacePacket::new(buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        }
    }

    #[test]
    fn decodes_packet_without_packet_secondary_header() {
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x03, 0xDE, 0xAD, 0xBE, 0xEF];
        let space_packet = space_packet(&buffer);

        let packet_identification = space_packet.packet_primary_header.packet_identification();
        let packet_sequence_control = space_packet.packet_primary_header.packet_sequence_control();

        assert_eq!(packet_identification.packet_type(), PacketType::Telemetry);
        assert_eq!(packet_identification.secondary_header_flag(), SecondaryHeaderFlag::Absent);
        assert_eq!(packet_identification.application_process_identifier(), 0x123);
        assert_eq!(packet_sequence_control.sequence_flags(), SequenceFlags::Unsegmented);
        assert_eq!(space_packet.buffer, &buffer);
        assert_eq!(space_packet.packet_data_field.buffer, &[0xDE, 0xAD, 0xBE, 0xEF]);
        assert_eq!(space_packet.validate(), Ok(()));
        assert!(matches!(space_packet.packet_secondary_header(0, 0), Ok(None)));

        match space_packet.user_data_field(0, 0) {
            Ok(Some(user_data_field)) => assert_eq!(user_data_field.buffer, &[0xDE, 0xAD, 0xBE, 0xEF]),
            Ok(None) => panic!("missing user data field"),
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        }
    }

    #[test]
    fn splits_packet_data_field_using_secondary_header_flag() {
        let buffer = [0x19, 0x23, 0xC0, 0x00, 0x00, 0x05, 0x11, 0x22, 0x33, 0xAA, 0xBB, 0xCC];
        let space_packet = space_packet(&buffer);

        assert_eq!(space_packet.packet_primary_header.packet_identification().packet_type(), PacketType::Telecommand);
        assert!(matches!(space_packet.packet_secondary_header(2, 1), Ok(Some(_))));

        match space_packet.user_data_field(2, 1) {
            Ok(Some(user_data_field)) => assert_eq!(user_data_field.buffer, &[0xAA, 0xBB, 0xCC]),
            Ok(None) => panic!("missing user data field"),
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        }
    }

    #[test]
    fn decodes_idle_packet() {
        let buffer = [0x07, 0xFF, 0xC0, 0x00, 0x00, 0x00, 0x55];
        let space_packet = space_packet(&buffer);

        assert_eq!(space_packet.packet_primary_header.packet_identification().application_process_identifier(), 0x7FF);
        assert_eq!(space_packet.validate(), Ok(()));
        assert!(matches!(space_packet.packet_secondary_header(0, 0), Ok(None)));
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
    fn rejects_present_packet_secondary_header_without_length() {
        let buffer = [0x09, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE];
        let space_packet = space_packet(&buffer);

        assert_eq!(space_packet.packet_secondary_header(0, 0).err(), Some(SpacePacketError::PacketDataFieldError(PacketDataFieldError::PacketSecondaryHeaderError(PacketSecondaryHeaderError::InvalidLength))));
    }

    #[test]
    fn rejects_packet_secondary_header_longer_than_packet_data_field() {
        let buffer = [0x09, 0x23, 0xC0, 0x00, 0x00, 0x01, 0x11, 0x22];
        let space_packet = space_packet(&buffer);

        assert_eq!(space_packet.user_data_field(2, 1).err(), Some(SpacePacketError::PacketDataFieldError(PacketDataFieldError::InvalidLength)));
    }
}
