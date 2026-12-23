use core::unreachable;

use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::APPLICATION_PROCESS_IDENTIFIER_IDLE;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::APPLICATION_PROCESS_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PACKET_IDENTIFICATION_LENGTH;

pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketIdentificationError;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;

/// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
pub struct PacketIdentificationMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> PacketIdentificationMut<'a> {
    /// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, PacketIdentificationError> {
        if buffer.len() != PACKET_IDENTIFICATION_LENGTH {
            return Err(PacketIdentificationError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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

    /// CCSDS 133.0-B-2 - 4.1.3.3.2 Packet Type
    pub fn set_packet_type(&mut self, packet_type: PacketType) {
        let packet_type = u8::from(packet_type);

        self.buffer[0] &= !0b00010000;
        self.buffer[0] |= (packet_type << 4) & 0b00010000;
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

    /// CCSDS 133.0-B-2 - 4.1.3.3.3 Secondary Header Flag
    pub fn set_secondary_header_flag(&mut self, secondary_header_flag: SecondaryHeaderFlag) {
        let secondary_header_flag = u8::from(secondary_header_flag);

        self.buffer[0] &= !0b00001000;
        self.buffer[0] |= (secondary_header_flag << 3) & 0b00001000;
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3.4 Application Process Identifier
    pub fn application_process_identifier(&self) -> u16 {
        let mut application_process_identifier = 0u16;

        application_process_identifier |= ((self.buffer[0] & 0b00000111) as u16) << 8;
        application_process_identifier |= self.buffer[1] as u16;

        application_process_identifier
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3.4 Application Process Identifier
    pub fn set_application_process_identifier(&mut self, application_process_identifier: u16) -> Result<(), PacketIdentificationError> {
        if application_process_identifier > APPLICATION_PROCESS_IDENTIFIER_MAXIMUM {
            return Err(PacketIdentificationError::InvalidApplicationProcessIdentifier);
        }

        self.buffer[0] &= !0b00000111;
        self.buffer[0] |= ((application_process_identifier >> 8) as u8) & 0b00000111;
        self.buffer[1] = application_process_identifier as u8;

        Ok(())
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketIdentificationError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::packet_identification_mut::PacketIdentificationMut;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::packet_identification_mut::PacketType;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::packet_identification_mut::SecondaryHeaderFlag;

    fn packet_identification_mut(buffer: &mut [u8]) -> PacketIdentificationMut<'_> {
        match PacketIdentificationMut::new(buffer) {
            Ok(packet_identification) => packet_identification,
            Err(_) => panic!("invalid packet identification length"),
        }
    }

    #[test]
    fn encodes_fields_and_preserves_packet_version_number_bits() {
        let mut buffer = [0b1110_0000, 0b0000_0000];
        let mut packet_identification = packet_identification_mut(&mut buffer);

        packet_identification.set_packet_type(PacketType::Telecommand);
        packet_identification.set_secondary_header_flag(SecondaryHeaderFlag::Present);
        assert!(packet_identification.set_application_process_identifier(0x5A5).is_ok());

        assert_eq!(packet_identification.packet_type(), PacketType::Telecommand);
        assert_eq!(packet_identification.secondary_header_flag(), SecondaryHeaderFlag::Present);
        assert_eq!(packet_identification.application_process_identifier(), 0x5A5);
        assert_eq!(buffer, [0b1111_1101, 0b1010_0101]);
    }

    #[test]
    fn overwrites_previous_values() {
        let mut buffer = [0b1111_1111, 0b1111_1111];
        let mut packet_identification = packet_identification_mut(&mut buffer);

        packet_identification.set_packet_type(PacketType::Telemetry);
        packet_identification.set_secondary_header_flag(SecondaryHeaderFlag::Absent);
        assert!(packet_identification.set_application_process_identifier(0x000).is_ok());

        assert_eq!(buffer, [0b1110_0000, 0b0000_0000]);
    }

    #[test]
    fn rejects_application_process_identifier_exceeding_11_bits() {
        let mut buffer = [0b0000_0000, 0b0000_0000];
        let mut packet_identification = packet_identification_mut(&mut buffer);

        assert_eq!(packet_identification.set_application_process_identifier(0x800), Err(PacketIdentificationError::InvalidApplicationProcessIdentifier));
        assert_eq!(buffer, [0b0000_0000, 0b0000_0000]);
    }

    #[test]
    fn validates_idle_packet_secondary_header_flag() {
        let cases = [
            ([0b0000_0111, 0b1111_1111], Ok(())),
            ([0b0000_1111, 0b1111_1111], Err(PacketIdentificationError::IdlePacketSecondaryHeader)),
            ([0b0000_1111, 0b1111_1110], Ok(())),
        ];

        for (mut buffer, expected) in cases {
            match PacketIdentificationMut::new(&mut buffer) {
                Ok(packet_identification) => assert_eq!(packet_identification.validate(), expected),
                Err(_) => panic!("invalid packet identification length"),
            }
        }
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0x15, 0xA5];

        let mut packet_identification = match PacketIdentificationMut::new(&mut buffer) {
            Ok(packet_identification) => packet_identification,
            Err(packet_identification_error) => panic!("invalid packet identification: {:?}", packet_identification_error),
        };

        assert_eq!(packet_identification.buffer(), &[0x15, 0xA5]);

        packet_identification.buffer_mut().copy_from_slice(&[0x0F, 0xFE]);

        assert_eq!(packet_identification.buffer(), &[0x0F, 0xFE]);
        assert_eq!(buffer, [0x0F, 0xFE]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(PacketIdentificationMut::new(&mut [0u8; 1]).err(), Some(PacketIdentificationError::InvalidLength));
        assert_eq!(PacketIdentificationMut::new(&mut [0u8; 3]).err(), Some(PacketIdentificationError::InvalidLength));
    }

    #[test]
    fn into_buffer_mut_outlives_packet_identification_mut() {
        let mut buffer = [0x01, 0x23];

        let octets = packet_identification_mut(&mut buffer).into_buffer_mut();

        octets.copy_from_slice(&[0x18, 0x45]);

        assert_eq!(buffer, [0x18, 0x45]);
    }
}
