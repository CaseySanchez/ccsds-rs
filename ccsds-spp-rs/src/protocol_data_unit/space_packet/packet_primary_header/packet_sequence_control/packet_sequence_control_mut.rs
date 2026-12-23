use core::unreachable;

use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::PACKET_SEQUENCE_CONTROL_LENGTH;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::PACKET_SEQUENCE_COUNT_OR_PACKET_NAME_MAXIMUM;

pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::PacketSequenceControlError;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::SequenceFlags;

/// CCSDS 133.0-B-2 - 4.1.3.4 Packet Sequence Control Field
pub struct PacketSequenceControlMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> PacketSequenceControlMut<'a> {
    /// CCSDS 133.0-B-2 - 4.1.3.4 Packet Sequence Control Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, PacketSequenceControlError> {
        if buffer.len() != PACKET_SEQUENCE_CONTROL_LENGTH {
            return Err(PacketSequenceControlError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.3.4 Packet Sequence Control Field
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.3.4 Packet Sequence Control Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.3.4.2 Sequence Flags
    pub fn sequence_flags(&self) -> SequenceFlags {
        let mut sequence_flags = 0u8;

        sequence_flags |= (self.buffer[0] & 0b11000000) >> 6;

        match SequenceFlags::try_from(sequence_flags) {
            Ok(sequence_flags) => sequence_flags,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.3.4.2 Sequence Flags
    pub fn set_sequence_flags(&mut self, sequence_flags: SequenceFlags) {
        let sequence_flags = u8::from(sequence_flags);

        self.buffer[0] &= !0b11000000;
        self.buffer[0] |= (sequence_flags << 6) & 0b11000000;
    }

    /// CCSDS 133.0-B-2 - 4.1.3.4.3 Packet Sequence Count or Packet Name
    pub fn packet_sequence_count_or_packet_name(&self) -> u16 {
        let mut packet_sequence_count_or_packet_name = 0u16;

        packet_sequence_count_or_packet_name |= ((self.buffer[0] & 0b00111111) as u16) << 8;
        packet_sequence_count_or_packet_name |= self.buffer[1] as u16;

        packet_sequence_count_or_packet_name
    }

    /// CCSDS 133.0-B-2 - 4.1.3.4.3 Packet Sequence Count or Packet Name
    pub fn set_packet_sequence_count_or_packet_name(&mut self, packet_sequence_count_or_packet_name: u16) -> Result<(), PacketSequenceControlError> {
        if packet_sequence_count_or_packet_name > PACKET_SEQUENCE_COUNT_OR_PACKET_NAME_MAXIMUM {
            return Err(PacketSequenceControlError::InvalidPacketSequenceCountOrPacketName);
        }

        self.buffer[0] &= !0b00111111;
        self.buffer[0] |= ((packet_sequence_count_or_packet_name >> 8) as u8) & 0b00111111;
        self.buffer[1] = packet_sequence_count_or_packet_name as u8;

        Ok(())
    }

    /// CCSDS 133.0-B-2 - 4.1.3.4 Packet Sequence Control Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::PacketSequenceControlError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::packet_sequence_control_mut::PacketSequenceControlMut;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::packet_sequence_control_mut::SequenceFlags;

    fn packet_sequence_control_mut(buffer: &mut [u8]) -> PacketSequenceControlMut<'_> {
        match PacketSequenceControlMut::new(buffer) {
            Ok(packet_sequence_control) => packet_sequence_control,
            Err(_) => panic!("invalid packet sequence control length"),
        }
    }

    #[test]
    fn encodes_fields() {
        let mut buffer = [0b0000_0000, 0b0000_0000];
        let mut packet_sequence_control = packet_sequence_control_mut(&mut buffer);

        packet_sequence_control.set_sequence_flags(SequenceFlags::Last);
        assert!(packet_sequence_control.set_packet_sequence_count_or_packet_name(0x2A5C).is_ok());

        assert_eq!(packet_sequence_control.sequence_flags(), SequenceFlags::Last);
        assert_eq!(packet_sequence_control.packet_sequence_count_or_packet_name(), 0x2A5C);
        assert_eq!(buffer, [0b1010_1010, 0b0101_1100]);
    }

    #[test]
    fn overwrites_previous_values() {
        let mut buffer = [0b1111_1111, 0b1111_1111];
        let mut packet_sequence_control = packet_sequence_control_mut(&mut buffer);

        assert!(packet_sequence_control.set_packet_sequence_count_or_packet_name(0x0000).is_ok());

        assert_eq!(packet_sequence_control.sequence_flags(), SequenceFlags::Unsegmented);
        assert_eq!(buffer, [0b1100_0000, 0b0000_0000]);

        let mut packet_sequence_control = packet_sequence_control_mut(&mut buffer);

        packet_sequence_control.set_sequence_flags(SequenceFlags::Continuation);

        assert_eq!(buffer, [0b0000_0000, 0b0000_0000]);
    }

    #[test]
    fn rejects_packet_sequence_count_or_packet_name_exceeding_14_bits() {
        let mut buffer = [0b0000_0000, 0b0000_0000];
        let mut packet_sequence_control = packet_sequence_control_mut(&mut buffer);

        assert_eq!(packet_sequence_control.set_packet_sequence_count_or_packet_name(0x4000), Err(PacketSequenceControlError::InvalidPacketSequenceCountOrPacketName));
        assert_eq!(buffer, [0b0000_0000, 0b0000_0000]);
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0x6A, 0x5C];

        let mut packet_sequence_control = match PacketSequenceControlMut::new(&mut buffer) {
            Ok(packet_sequence_control) => packet_sequence_control,
            Err(packet_sequence_control_error) => panic!("invalid packet sequence control: {:?}", packet_sequence_control_error),
        };

        assert_eq!(packet_sequence_control.buffer(), &[0x6A, 0x5C]);

        packet_sequence_control.buffer_mut().copy_from_slice(&[0xC0, 0x01]);

        assert_eq!(packet_sequence_control.buffer(), &[0xC0, 0x01]);
        assert_eq!(buffer, [0xC0, 0x01]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(PacketSequenceControlMut::new(&mut [0u8; 1]).err(), Some(PacketSequenceControlError::InvalidLength));
        assert_eq!(PacketSequenceControlMut::new(&mut [0u8; 3]).err(), Some(PacketSequenceControlError::InvalidLength));
    }

    #[test]
    fn into_buffer_mut_outlives_packet_sequence_control_mut() {
        let mut buffer = [0xC0, 0x01];

        let octets = packet_sequence_control_mut(&mut buffer).into_buffer_mut();

        octets.copy_from_slice(&[0x40, 0x02]);

        assert_eq!(buffer, [0x40, 0x02]);
    }
}
