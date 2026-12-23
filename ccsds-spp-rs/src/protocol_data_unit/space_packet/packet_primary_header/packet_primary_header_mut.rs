use crate::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::space_packet::packet_primary_header::PACKET_VERSION_NUMBER_MAXIMUM;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PACKET_IDENTIFICATION_LENGTH;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::PACKET_SEQUENCE_CONTROL_LENGTH;

pub use crate::protocol_data_unit::space_packet::packet_primary_header::PacketPrimaryHeaderError;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::PacketVersionNumber;

pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::packet_identification::PacketIdentification;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::packet_identification_mut::PacketIdentificationMut;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::packet_sequence_control::PacketSequenceControl;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::packet_sequence_control_mut::PacketSequenceControlMut;

/// CCSDS 133.0-B-2 - 4.1.3 Packet Primary Header
pub struct PacketPrimaryHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> PacketPrimaryHeaderMut<'a> {
    /// CCSDS 133.0-B-2 - 4.1.3 Packet Primary Header
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, PacketPrimaryHeaderError> {
        if buffer.len() != PACKET_PRIMARY_HEADER_LENGTH {
            return Err(PacketPrimaryHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.3 Packet Primary Header
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.3 Packet Primary Header
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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

    /// CCSDS 133.0-B-2 - 4.1.3.2 Packet Version Number
    pub fn set_packet_version_number(&mut self, packet_version_number: PacketVersionNumber) -> Result<(), PacketPrimaryHeaderError> {
        let packet_version_number = u8::from(packet_version_number);

        if packet_version_number > PACKET_VERSION_NUMBER_MAXIMUM {
            return Err(PacketPrimaryHeaderError::InvalidPacketVersionNumber);
        }

        self.buffer[0] &= !0b11100000;
        self.buffer[0] |= (packet_version_number << 5) & 0b11100000;

        Ok(())
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
    pub fn packet_identification(&self) -> PacketIdentification<'_> {
        let packet_identification_start = 0usize;
        let packet_identification_end = packet_identification_start + PACKET_IDENTIFICATION_LENGTH;

        match PacketIdentification::new(&self.buffer[packet_identification_start..packet_identification_end]) {
            Ok(packet_identification) => packet_identification,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
    pub fn packet_identification_mut(&mut self) -> PacketIdentificationMut<'_> {
        let packet_identification_start = 0usize;
        let packet_identification_end = packet_identification_start + PACKET_IDENTIFICATION_LENGTH;

        match PacketIdentificationMut::new(&mut self.buffer[packet_identification_start..packet_identification_end]) {
            Ok(packet_identification) => packet_identification,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.3.4 Packet Sequence Control Field
    pub fn packet_sequence_control(&self) -> PacketSequenceControl<'_> {
        let packet_sequence_control_start = PACKET_IDENTIFICATION_LENGTH;
        let packet_sequence_control_end = packet_sequence_control_start + PACKET_SEQUENCE_CONTROL_LENGTH;

        match PacketSequenceControl::new(&self.buffer[packet_sequence_control_start..packet_sequence_control_end]) {
            Ok(packet_sequence_control) => packet_sequence_control,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.3.4 Packet Sequence Control Field
    pub fn packet_sequence_control_mut(&mut self) -> PacketSequenceControlMut<'_> {
        let packet_sequence_control_start = PACKET_IDENTIFICATION_LENGTH;
        let packet_sequence_control_end = packet_sequence_control_start + PACKET_SEQUENCE_CONTROL_LENGTH;

        match PacketSequenceControlMut::new(&mut self.buffer[packet_sequence_control_start..packet_sequence_control_end]) {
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

    /// CCSDS 133.0-B-2 - 4.1.3.5 Packet Data Length
    pub fn set_packet_data_length(&mut self, packet_data_length: u16) {
        self.buffer[4] = (packet_data_length >> 8) as u8;
        self.buffer[5] = packet_data_length as u8;
    }

    /// CCSDS 133.0-B-2 - 4.1.3.3 Packet Identification Field
    pub fn into_packet_identification_mut(self) -> PacketIdentificationMut<'a> {
        let packet_identification_start = 0usize;
        let packet_identification_end = packet_identification_start + PACKET_IDENTIFICATION_LENGTH;

        let buffer = self.buffer;

        match PacketIdentificationMut::new(&mut buffer[packet_identification_start..packet_identification_end]) {
            Ok(packet_identification) => packet_identification,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.3.4 Packet Sequence Control Field
    pub fn into_packet_sequence_control_mut(self) -> PacketSequenceControlMut<'a> {
        let packet_sequence_control_start = PACKET_IDENTIFICATION_LENGTH;
        let packet_sequence_control_end = packet_sequence_control_start + PACKET_SEQUENCE_CONTROL_LENGTH;

        let buffer = self.buffer;

        match PacketSequenceControlMut::new(&mut buffer[packet_sequence_control_start..packet_sequence_control_end]) {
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
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_primary_header_mut::PacketPrimaryHeaderMut;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_primary_header_mut::PacketVersionNumber;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::SequenceFlags;

    fn packet_primary_header_mut(buffer: &mut [u8]) -> PacketPrimaryHeaderMut<'_> {
        match PacketPrimaryHeaderMut::new(buffer) {
            Ok(packet_primary_header) => packet_primary_header,
            Err(_) => panic!("invalid primary header length"),
        }
    }

    #[test]
    fn encodes_telecommand_header() {
        let mut buffer = [0xFF; 6];
        let mut packet_primary_header = packet_primary_header_mut(&mut buffer);

        assert!(packet_primary_header.set_packet_version_number(PacketVersionNumber::Version1).is_ok());
        packet_primary_header.packet_identification_mut().set_packet_type(PacketType::Telecommand);
        packet_primary_header.packet_identification_mut().set_secondary_header_flag(SecondaryHeaderFlag::Absent);
        assert!(packet_primary_header.packet_identification_mut().set_application_process_identifier(0x5A5).is_ok());
        packet_primary_header.packet_sequence_control_mut().set_sequence_flags(SequenceFlags::First);
        assert!(packet_primary_header.packet_sequence_control_mut().set_packet_sequence_count_or_packet_name(0x2A5C).is_ok());
        packet_primary_header.set_packet_data_length(0x1234);

        assert_eq!(buffer, [0x15, 0xA5, 0x6A, 0x5C, 0x12, 0x34]);
    }

    #[test]
    fn encodes_telemetry_header() {
        let mut buffer = [0x00; 6];
        let mut packet_primary_header = packet_primary_header_mut(&mut buffer);

        assert!(packet_primary_header.set_packet_version_number(PacketVersionNumber::Version1).is_ok());
        packet_primary_header.packet_identification_mut().set_packet_type(PacketType::Telemetry);
        packet_primary_header.packet_identification_mut().set_secondary_header_flag(SecondaryHeaderFlag::Present);
        assert!(packet_primary_header.packet_identification_mut().set_application_process_identifier(0x7FF).is_ok());
        packet_primary_header.packet_sequence_control_mut().set_sequence_flags(SequenceFlags::Unsegmented);
        assert!(packet_primary_header.packet_sequence_control_mut().set_packet_sequence_count_or_packet_name(0x3FFF).is_ok());
        packet_primary_header.set_packet_data_length(0x0000);

        assert_eq!(buffer, [0x0F, 0xFF, 0xFF, 0xFF, 0x00, 0x00]);
    }

    #[test]
    fn encodes_reserved_packet_version_number() {
        let mut buffer = [0x00; 6];
        let mut packet_primary_header = packet_primary_header_mut(&mut buffer);

        assert!(packet_primary_header.set_packet_version_number(PacketVersionNumber::Reserved(0b101)).is_ok());

        assert_eq!(packet_primary_header.packet_version_number(), PacketVersionNumber::Reserved(0b101));
        assert_eq!(buffer, [0b1010_0000, 0x00, 0x00, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn rejects_packet_version_number_exceeding_3_bits() {
        let mut buffer = [0x00; 6];
        let mut packet_primary_header = packet_primary_header_mut(&mut buffer);

        assert_eq!(packet_primary_header.set_packet_version_number(PacketVersionNumber::Reserved(0b1000)), Err(PacketPrimaryHeaderError::InvalidPacketVersionNumber));
        assert_eq!(buffer, [0x00; 6]);
    }

    #[test]
    fn validates_fields() {
        let cases = [
            ([0x01, 0x23, 0xC0, 0x00, 0x00, 0x00], Ok(())),
            ([0x21, 0x23, 0xC0, 0x00, 0x00, 0x00], Err(PacketPrimaryHeaderError::InvalidPacketVersionNumber)),
            ([0x0F, 0xFF, 0xC0, 0x00, 0x00, 0x00], Err(PacketPrimaryHeaderError::PacketIdentificationError(PacketIdentificationError::IdlePacketSecondaryHeader))),
        ];

        for (mut buffer, expected) in cases {
            match PacketPrimaryHeaderMut::new(&mut buffer) {
                Ok(packet_primary_header) => assert_eq!(packet_primary_header.validate(), expected),
                Err(_) => panic!("invalid primary header length"),
            }
        }
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0x15, 0xA5, 0x6A, 0x5C, 0x12, 0x34];

        let mut packet_primary_header = match PacketPrimaryHeaderMut::new(&mut buffer) {
            Ok(packet_primary_header) => packet_primary_header,
            Err(packet_primary_header_error) => panic!("invalid packet primary header: {:?}", packet_primary_header_error),
        };

        assert_eq!(packet_primary_header.buffer(), &[0x15, 0xA5, 0x6A, 0x5C, 0x12, 0x34]);

        packet_primary_header.buffer_mut().copy_from_slice(&[0x0F, 0xFE, 0xC0, 0x01, 0x00, 0x02]);

        assert_eq!(packet_primary_header.buffer(), &[0x0F, 0xFE, 0xC0, 0x01, 0x00, 0x02]);
        assert_eq!(buffer, [0x0F, 0xFE, 0xC0, 0x01, 0x00, 0x02]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(PacketPrimaryHeaderMut::new(&mut [0u8; 5]).err(), Some(PacketPrimaryHeaderError::InvalidLength));
        assert_eq!(PacketPrimaryHeaderMut::new(&mut [0u8; 7]).err(), Some(PacketPrimaryHeaderError::InvalidLength));
    }

    #[test]
    fn reads_each_field() {
        let mut buffer = [0x15, 0xA5, 0x6A, 0x5C, 0x12, 0x34];
        let packet_primary_header = packet_primary_header_mut(&mut buffer);

        assert_eq!(packet_primary_header.packet_version_number(), PacketVersionNumber::Version1);
        assert_eq!(packet_primary_header.packet_identification().packet_type(), PacketType::Telecommand);
        assert_eq!(packet_primary_header.packet_identification().secondary_header_flag(), SecondaryHeaderFlag::Absent);
        assert_eq!(packet_primary_header.packet_identification().application_process_identifier(), 0x5A5);
        assert_eq!(packet_primary_header.packet_sequence_control().sequence_flags(), SequenceFlags::First);
        assert_eq!(packet_primary_header.packet_sequence_control().packet_sequence_count_or_packet_name(), 0x2A5C);
        assert_eq!(packet_primary_header.packet_data_length(), 0x1234);
    }

    #[test]
    fn into_subfields_outlive_packet_primary_header_mut() {
        let mut buffer = [0x00; 6];

        let mut packet_identification = packet_primary_header_mut(&mut buffer).into_packet_identification_mut();

        assert!(packet_identification.set_application_process_identifier(0x5A5).is_ok());
        assert_eq!(buffer, [0x05, 0xA5, 0x00, 0x00, 0x00, 0x00]);

        let mut packet_sequence_control = packet_primary_header_mut(&mut buffer).into_packet_sequence_control_mut();

        assert!(packet_sequence_control.set_packet_sequence_count_or_packet_name(0x2A5C).is_ok());
        assert_eq!(buffer, [0x05, 0xA5, 0x2A, 0x5C, 0x00, 0x00]);
    }
}
