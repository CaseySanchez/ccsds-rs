pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_data_field::PacketDataField;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_data_field_mut::PacketDataFieldMut;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_primary_header::PacketPrimaryHeader;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_primary_header_mut::PacketPrimaryHeaderMut;

pub use crate::protocol_data_unit::space_packet::SpacePacketError;

use crate::protocol_data_unit::space_packet::SPACE_PACKET_MAXIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::SPACE_PACKET_MINIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;

/// CCSDS 133.0-B-2 - 4.1.1 Space Packet Overview
pub struct SpacePacketMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> SpacePacketMut<'a> {
    /// CCSDS 133.0-B-2 - 4.1.2 Space Packet Requirements
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, SpacePacketError> {
        if buffer.len() < SPACE_PACKET_MINIMUM_LENGTH || buffer.len() > SPACE_PACKET_MAXIMUM_LENGTH {
            return Err(SpacePacketError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.1 Space Packet Overview
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.1 Space Packet Overview
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn packet_primary_header(&self) -> PacketPrimaryHeader<'_> {
        let packet_primary_header_start = 0usize;
        let packet_primary_header_end = packet_primary_header_start + PACKET_PRIMARY_HEADER_LENGTH;

        match PacketPrimaryHeader::new(&self.buffer[packet_primary_header_start..packet_primary_header_end]) {
            Ok(packet_primary_header) => packet_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.3 Packet Primary Header
    pub fn packet_primary_header_mut(&mut self) -> PacketPrimaryHeaderMut<'_> {
        let packet_primary_header_start = 0usize;
        let packet_primary_header_end = packet_primary_header_start + PACKET_PRIMARY_HEADER_LENGTH;

        match PacketPrimaryHeaderMut::new(&mut self.buffer[packet_primary_header_start..packet_primary_header_end]) {
            Ok(packet_primary_header) => packet_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4 Packet Data Field
    pub fn packet_data_field(&self) -> PacketDataField<'_> {
        let packet_data_field_start = PACKET_PRIMARY_HEADER_LENGTH;
        let packet_data_field_end = self.buffer.len();

        match PacketDataField::new(&self.buffer[packet_data_field_start..packet_data_field_end]) {
            Ok(packet_data_field) => packet_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4 Packet Data Field
    pub fn packet_data_field_mut(&mut self) -> PacketDataFieldMut<'_> {
        let packet_data_field_start = PACKET_PRIMARY_HEADER_LENGTH;
        let packet_data_field_end = self.buffer.len();

        match PacketDataFieldMut::new(&mut self.buffer[packet_data_field_start..packet_data_field_end]) {
            Ok(packet_data_field) => packet_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4 Packet Data Field
    pub fn into_packet_data_field_mut(self) -> PacketDataFieldMut<'a> {
        let packet_data_field_start = PACKET_PRIMARY_HEADER_LENGTH;
        let packet_data_field_end = self.buffer.len();

        let buffer = self.buffer;

        match PacketDataFieldMut::new(&mut buffer[packet_data_field_start..packet_data_field_end]) {
            Ok(packet_data_field) => packet_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.3 Packet Primary Header
    pub fn into_packet_primary_header_mut(self) -> PacketPrimaryHeaderMut<'a> {
        let packet_primary_header_start = 0usize;
        let packet_primary_header_end = packet_primary_header_start + PACKET_PRIMARY_HEADER_LENGTH;

        let buffer = self.buffer;

        match PacketPrimaryHeaderMut::new(&mut buffer[packet_primary_header_start..packet_primary_header_end]) {
            Ok(packet_primary_header) => packet_primary_header,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::SpacePacketError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::PacketPrimaryHeaderError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketIdentificationError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::SequenceFlags;
    use crate::protocol_data_unit::space_packet::space_packet_mut::SpacePacketMut;

    #[test]
    fn writes_packet_primary_header_and_packet_data_field_in_place() {
        let mut buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00];

        let mut space_packet = match SpacePacketMut::new(&mut buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        };

        let mut packet_primary_header = space_packet.packet_primary_header_mut();
        let mut packet_sequence_control = packet_primary_header.packet_sequence_control_mut();

        packet_sequence_control.set_sequence_flags(SequenceFlags::First);
        assert!(packet_sequence_control.set_packet_sequence_count_or_packet_name(0x0001).is_ok());

        space_packet.packet_data_field_mut().buffer_mut().copy_from_slice(&[0xAA, 0xBB, 0xCC]);

        assert_eq!(space_packet.packet_primary_header().packet_sequence_control().sequence_flags(), SequenceFlags::First);
        assert_eq!(space_packet.packet_data_field().buffer(), &[0xAA, 0xBB, 0xCC]);
        assert_eq!(space_packet.validate(), Ok(()));
        assert_eq!(buffer, [0x01, 0x23, 0x40, 0x01, 0x00, 0x02, 0xAA, 0xBB, 0xCC]);
    }

    #[test]
    fn rejects_invalid_lengths() {
        let mut packet_primary_header_only = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x00];
        let mut oversized = [0u8; 65543];

        assert_eq!(SpacePacketMut::new(&mut packet_primary_header_only).err(), Some(SpacePacketError::InvalidLength));
        assert_eq!(SpacePacketMut::new(&mut oversized).err(), Some(SpacePacketError::InvalidLength));
    }

    #[test]
    fn rejects_packet_data_length_mismatch() {
        let mut buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x04, 0xDE, 0xAD, 0xBE, 0xEF];

        let space_packet = match SpacePacketMut::new(&mut buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        };

        assert_eq!(space_packet.validate(), Err(SpacePacketError::PacketDataLengthMismatch));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        let mut space_packet = match SpacePacketMut::new(&mut buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        };

        assert_eq!(space_packet.buffer(), &[0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD]);

        space_packet.buffer_mut().copy_from_slice(&[0x11, 0x24, 0xC0, 0x01, 0x00, 0x01, 0xBE, 0xEF]);

        assert_eq!(space_packet.buffer(), &[0x11, 0x24, 0xC0, 0x01, 0x00, 0x01, 0xBE, 0xEF]);
        assert_eq!(buffer, [0x11, 0x24, 0xC0, 0x01, 0x00, 0x01, 0xBE, 0xEF]);
    }

    #[test]
    fn rejects_nonconforming_packet_primary_header() {
        let cases = [
            ([0x21, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE], PacketPrimaryHeaderError::InvalidPacketVersionNumber),
            ([0x0F, 0xFF, 0xC0, 0x00, 0x00, 0x00, 0x55], PacketPrimaryHeaderError::PacketIdentificationError(PacketIdentificationError::IdlePacketSecondaryHeader)),
        ];

        for (mut buffer, expected) in cases {
            match SpacePacketMut::new(&mut buffer) {
                Ok(space_packet) => assert_eq!(space_packet.validate(), Err(SpacePacketError::PacketPrimaryHeaderError(expected))),
                Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
            }
        }
    }

    #[test]
    fn into_subfields_outlive_space_packet_mut() {
        let mut buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        let space_packet = match SpacePacketMut::new(&mut buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        };

        let mut packet_primary_header = space_packet.into_packet_primary_header_mut();

        packet_primary_header.packet_sequence_control_mut().set_sequence_flags(SequenceFlags::First);

        assert_eq!(buffer, [0x01, 0x23, 0x40, 0x00, 0x00, 0x01, 0xDE, 0xAD]);

        let space_packet = match SpacePacketMut::new(&mut buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        };

        let mut packet_data_field = space_packet.into_packet_data_field_mut();

        packet_data_field.buffer_mut().copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(packet_data_field.buffer(), &[0xBE, 0xEF]);
        assert_eq!(buffer, [0x01, 0x23, 0x40, 0x00, 0x00, 0x01, 0xBE, 0xEF]);
    }
}
