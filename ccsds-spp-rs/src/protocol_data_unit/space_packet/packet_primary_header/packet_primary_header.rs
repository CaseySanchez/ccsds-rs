use crate::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;

use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PACKET_IDENTIFICATION_LENGTH;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::PACKET_SEQUENCE_CONTROL_LENGTH;

pub use crate::protocol_data_unit::space_packet::packet_primary_header::PacketPrimaryHeaderError;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::PacketVersionNumber;

pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::packet_identification::PacketIdentification;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::packet_sequence_control::PacketSequenceControl;

/// CCSDS 133.0-B-2 - 4.1.3 Packet Primary Header
pub struct PacketPrimaryHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> PacketPrimaryHeader<'a> {
    /// CCSDS 133.0-B-2 - 4.1.3 Packet Primary Header
    pub fn new(buffer: &'a [u8]) -> Result<Self, PacketPrimaryHeaderError> {
        if buffer.len() != PACKET_PRIMARY_HEADER_LENGTH {
            return Err(PacketPrimaryHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.3 Packet Primary Header
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.3 Packet Primary Header
    pub fn validate(&self) -> Result<(), PacketPrimaryHeaderError> {
        if self.packet_version_number() != PacketVersionNumber::Version1 {
            return Err(PacketPrimaryHeaderError::InvalidPacketVersionNumber);
        }

        if let Err(packet_identification_error) = self.packet_identification().validate() {
            return Err(PacketPrimaryHeaderError::PacketIdentificationError(packet_identification_error));
        }

        Ok(())
    }

    /// CCSDS 133.0-B-2 - 4.1.3.2 Packet Version Number
    pub fn packet_version_number(&self) -> PacketVersionNumber {
        let mut packet_version_number = 0u8;

        packet_version_number |= (self.buffer[0] & 0b11100000) >> 5;

        PacketVersionNumber::from(packet_version_number)
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
    pub fn packet_identification(&self) -> PacketIdentification<'a> {
        let packet_identification_start = 0usize;
        let packet_identification_end = packet_identification_start + PACKET_IDENTIFICATION_LENGTH;

        match PacketIdentification::new(&self.buffer[packet_identification_start..packet_identification_end]) {
            Ok(packet_identification) => packet_identification,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.3.4 Packet Sequence Control Field
    pub fn packet_sequence_control(&self) -> PacketSequenceControl<'a> {
        let packet_sequence_control_start = PACKET_IDENTIFICATION_LENGTH;
        let packet_sequence_control_end = packet_sequence_control_start + PACKET_SEQUENCE_CONTROL_LENGTH;

        match PacketSequenceControl::new(&self.buffer[packet_sequence_control_start..packet_sequence_control_end]) {
            Ok(packet_sequence_control) => packet_sequence_control,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.3.5 Packet Data Length
    pub fn packet_data_length(&self) -> u16 {
        let mut packet_data_length = 0u16;

        packet_data_length |= (self.buffer[4] as u16) << 8;
        packet_data_length |= self.buffer[5] as u16;

        packet_data_length
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
    pub fn into_packet_identification(self) -> PacketIdentification<'a> {
        let packet_identification_start = 0usize;
        let packet_identification_end = packet_identification_start + PACKET_IDENTIFICATION_LENGTH;

        match PacketIdentification::new(&self.buffer[packet_identification_start..packet_identification_end]) {
            Ok(packet_identification) => packet_identification,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.3.4 Packet Sequence Control Field
    pub fn into_packet_sequence_control(self) -> PacketSequenceControl<'a> {
        let packet_sequence_control_start = PACKET_IDENTIFICATION_LENGTH;
        let packet_sequence_control_end = packet_sequence_control_start + PACKET_SEQUENCE_CONTROL_LENGTH;

        match PacketSequenceControl::new(&self.buffer[packet_sequence_control_start..packet_sequence_control_end]) {
            Ok(packet_sequence_control) => packet_sequence_control,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_primary_header::PacketPrimaryHeaderError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketIdentificationError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_primary_header::PacketPrimaryHeader;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_primary_header::PacketVersionNumber;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::SequenceFlags;

    fn packet_primary_header(buffer: &[u8]) -> PacketPrimaryHeader<'_> {
        match PacketPrimaryHeader::new(buffer) {
            Ok(packet_primary_header) => packet_primary_header,
            Err(_) => panic!("invalid primary header length"),
        }
    }

    #[test]
    fn decodes_telecommand_header() {
        let buffer = [0x15, 0xA5, 0x6A, 0x5C, 0x12, 0x34];
        let packet_primary_header = packet_primary_header(&buffer);

        assert_eq!(packet_primary_header.packet_version_number(), PacketVersionNumber::Version1);
        assert_eq!(packet_primary_header.packet_identification().packet_type(), PacketType::Telecommand);
        assert_eq!(packet_primary_header.packet_identification().secondary_header_flag(), SecondaryHeaderFlag::Absent);
        assert_eq!(packet_primary_header.packet_identification().application_process_identifier(), 0x5A5);
        assert_eq!(packet_primary_header.packet_sequence_control().sequence_flags(), SequenceFlags::First);
        assert_eq!(packet_primary_header.packet_sequence_control().packet_sequence_count_or_packet_name(), 0x2A5C);
        assert_eq!(packet_primary_header.packet_data_length(), 0x1234);
    }

    #[test]
    fn decodes_telemetry_header() {
        let buffer = [0x0F, 0xFF, 0xFF, 0xFF, 0x00, 0x00];
        let packet_primary_header = packet_primary_header(&buffer);

        assert_eq!(packet_primary_header.packet_version_number(), PacketVersionNumber::Version1);
        assert_eq!(packet_primary_header.packet_identification().packet_type(), PacketType::Telemetry);
        assert_eq!(packet_primary_header.packet_identification().secondary_header_flag(), SecondaryHeaderFlag::Present);
        assert_eq!(packet_primary_header.packet_identification().application_process_identifier(), 0x7FF);
        assert_eq!(packet_primary_header.packet_sequence_control().sequence_flags(), SequenceFlags::Unsegmented);
        assert_eq!(packet_primary_header.packet_sequence_control().packet_sequence_count_or_packet_name(), 0x3FFF);
        assert_eq!(packet_primary_header.packet_data_length(), 0x0000);
    }

    #[test]
    fn decodes_reserved_packet_version_number() {
        let buffer = [0b1010_0000, 0x00, 0x00, 0x00, 0x00, 0x00];

        assert_eq!(packet_primary_header(&buffer).packet_version_number(), PacketVersionNumber::Reserved(0b101));
    }

    #[test]
    fn rejects_invalid_length() {
        let buffer = [0u8; 7];

        assert!(PacketPrimaryHeader::new(&buffer).is_err());
    }

    #[test]
    fn validates_fields() {
        let cases = [
            ([0x01, 0x23, 0xC0, 0x00, 0x00, 0x00], Ok(())),
            ([0x21, 0x23, 0xC0, 0x00, 0x00, 0x00], Err(PacketPrimaryHeaderError::InvalidPacketVersionNumber)),
            ([0x0F, 0xFF, 0xC0, 0x00, 0x00, 0x00], Err(PacketPrimaryHeaderError::PacketIdentificationError(PacketIdentificationError::IdlePacketSecondaryHeader))),
        ];

        for (buffer, expected) in cases {
            match PacketPrimaryHeader::new(&buffer) {
                Ok(packet_primary_header) => assert_eq!(packet_primary_header.validate(), expected),
                Err(_) => panic!("invalid primary header length"),
            }
        }
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0x15, 0xA5, 0x6A, 0x5C, 0x12, 0x34];

        let octets = match PacketPrimaryHeader::new(&buffer) {
            Ok(packet_primary_header) => packet_primary_header.buffer(),
            Err(packet_primary_header_error) => panic!("invalid packet primary header: {:?}", packet_primary_header_error),
        };

        assert_eq!(octets, &[0x15, 0xA5, 0x6A, 0x5C, 0x12, 0x34]);
    }

    #[test]
    fn into_subfields_outlive_packet_primary_header() {
        let buffer = [0x15, 0xA5, 0x6A, 0x5C, 0x12, 0x34];

        let packet_identification = packet_primary_header(&buffer).into_packet_identification();
        let packet_sequence_control = packet_primary_header(&buffer).into_packet_sequence_control();

        assert_eq!(packet_identification.buffer(), &[0x15, 0xA5]);
        assert_eq!(packet_sequence_control.buffer(), &[0x6A, 0x5C]);
    }
}
