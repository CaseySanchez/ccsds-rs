use core::unreachable;

use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::APPLICATION_PROCESS_IDENTIFIER_IDLE;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PACKET_IDENTIFICATION_LENGTH;

pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketIdentificationError;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;

/// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
pub struct PacketIdentification<'a> {
    buffer: &'a [u8],
}

impl<'a> PacketIdentification<'a> {
    /// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
    pub fn new(buffer: &'a [u8]) -> Result<Self, PacketIdentificationError> {
        if buffer.len() != PACKET_IDENTIFICATION_LENGTH {
            return Err(PacketIdentificationError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
    pub fn validate(&self) -> Result<(), PacketIdentificationError> {
        if self.application_process_identifier() == APPLICATION_PROCESS_IDENTIFIER_IDLE && self.secondary_header_flag() == SecondaryHeaderFlag::Present {
            return Err(PacketIdentificationError::IdlePacketSecondaryHeader);
        }

        Ok(())
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3.2 Packet Type
    pub fn packet_type(&self) -> PacketType {
        let mut packet_type = 0u8;

        packet_type |= (self.buffer[0] & 0b00010000) >> 4;

        match PacketType::try_from(packet_type) {
            Ok(packet_type) => packet_type,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3.3 Secondary Header Flag
    pub fn secondary_header_flag(&self) -> SecondaryHeaderFlag {
        let mut secondary_header_flag = 0u8;

        secondary_header_flag |= (self.buffer[0] & 0b00001000) >> 3;

        match SecondaryHeaderFlag::try_from(secondary_header_flag) {
            Ok(secondary_header_flag) => secondary_header_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3.4 Application Process Identifier
    pub fn application_process_identifier(&self) -> u16 {
        let mut application_process_identifier = 0u16;

        application_process_identifier |= ((self.buffer[0] & 0b00000111) as u16) << 8;
        application_process_identifier |= self.buffer[1] as u16;

        application_process_identifier
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketIdentificationError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::packet_identification::PacketIdentification;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::packet_identification::PacketType;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::packet_identification::SecondaryHeaderFlag;

    fn packet_identification(buffer: &[u8]) -> PacketIdentification<'_> {
        match PacketIdentification::new(buffer) {
            Ok(packet_identification) => packet_identification,
            Err(_) => panic!("invalid packet identification length"),
        }
    }

    #[test]
    fn decodes_telecommand_without_secondary_header() {
        let buffer = [0b0001_0101, 0b1010_0101];
        let packet_identification = packet_identification(&buffer);

        assert_eq!(packet_identification.packet_type(), PacketType::Telecommand);
        assert_eq!(packet_identification.secondary_header_flag(), SecondaryHeaderFlag::Absent);
        assert_eq!(packet_identification.application_process_identifier(), 0x5A5);
    }

    #[test]
    fn decodes_telemetry_with_secondary_header() {
        let buffer = [0b0000_1111, 0b1111_1111];
        let packet_identification = packet_identification(&buffer);

        assert_eq!(packet_identification.packet_type(), PacketType::Telemetry);
        assert_eq!(packet_identification.secondary_header_flag(), SecondaryHeaderFlag::Present);
        assert_eq!(packet_identification.application_process_identifier(), 0x7FF);
    }

    #[test]
    fn ignores_packet_version_number_bits() {
        let buffer = [0b1110_0000, 0b0000_0000];
        let packet_identification = packet_identification(&buffer);

        assert_eq!(packet_identification.packet_type(), PacketType::Telemetry);
        assert_eq!(packet_identification.secondary_header_flag(), SecondaryHeaderFlag::Absent);
        assert_eq!(packet_identification.application_process_identifier(), 0x000);
    }

    #[test]
    fn rejects_invalid_length() {
        let buffer = [0u8; 3];

        assert!(PacketIdentification::new(&buffer).is_err());
    }

    #[test]
    fn validates_idle_packet_secondary_header_flag() {
        let cases = [
            ([0b0000_0111, 0b1111_1111], Ok(())),
            ([0b0000_1111, 0b1111_1111], Err(PacketIdentificationError::IdlePacketSecondaryHeader)),
            ([0b0000_1111, 0b1111_1110], Ok(())),
        ];

        for (buffer, expected) in cases {
            match PacketIdentification::new(&buffer) {
                Ok(packet_identification) => assert_eq!(packet_identification.validate(), expected),
                Err(_) => panic!("invalid packet identification length"),
            }
        }
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0x15, 0xA5];

        let octets = match PacketIdentification::new(&buffer) {
            Ok(packet_identification) => packet_identification.buffer(),
            Err(packet_identification_error) => panic!("invalid packet identification: {:?}", packet_identification_error),
        };

        assert_eq!(octets, &[0x15, 0xA5]);
    }

    #[test]
    fn into_buffer_outlives_packet_identification() {
        let buffer = [0x01, 0x23];

        let octets = packet_identification(&buffer).into_buffer();

        assert_eq!(octets, &[0x01, 0x23]);
    }
}
