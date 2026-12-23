use core::unreachable;

use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::PACKET_SEQUENCE_CONTROL_LENGTH;

pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::PacketSequenceControlError;
pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::SequenceFlags;

/// CCSDS 133.0-B-2 - 4.1.3.4 Packet Sequence Control Field
pub struct PacketSequenceControl<'a> {
    buffer: &'a [u8],
}

impl<'a> PacketSequenceControl<'a> {
    /// CCSDS 133.0-B-2 - 4.1.3.4 Packet Sequence Control Field
    pub fn new(buffer: &'a [u8]) -> Result<Self, PacketSequenceControlError> {
        if buffer.len() != PACKET_SEQUENCE_CONTROL_LENGTH {
            return Err(PacketSequenceControlError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.3.4 Packet Sequence Control Field
    pub fn buffer(&self) -> &'a [u8] {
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

    /// CCSDS 133.0-B-2 - 4.1.3.4.3 Packet Sequence Count or Packet Name
    pub fn packet_sequence_count_or_packet_name(&self) -> u16 {
        let mut packet_sequence_count_or_packet_name = 0u16;

        packet_sequence_count_or_packet_name |= ((self.buffer[0] & 0b00111111) as u16) << 8;
        packet_sequence_count_or_packet_name |= self.buffer[1] as u16;

        packet_sequence_count_or_packet_name
    }

    /// CCSDS 133.0-B-2 - 4.1.3.4 Packet Sequence Control Field
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::packet_sequence_control::PacketSequenceControl;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::packet_sequence_control::SequenceFlags;

    fn packet_sequence_control(buffer: &[u8]) -> PacketSequenceControl<'_> {
        match PacketSequenceControl::new(buffer) {
            Ok(packet_sequence_control) => packet_sequence_control,
            Err(_) => panic!("invalid packet sequence control length"),
        }
    }

    #[test]
    fn decodes_each_sequence_flags_value() {
        let cases = [
            (0b0000_0000, SequenceFlags::Continuation),
            (0b0100_0000, SequenceFlags::First),
            (0b1000_0000, SequenceFlags::Last),
            (0b1100_0000, SequenceFlags::Unsegmented),
        ];

        for (octet, sequence_flags) in cases {
            let buffer = [octet, 0b0000_0000];

            assert_eq!(packet_sequence_control(&buffer).sequence_flags(), sequence_flags);
            assert_eq!(packet_sequence_control(&buffer).packet_sequence_count_or_packet_name(), 0);
        }
    }

    #[test]
    fn decodes_packet_sequence_count() {
        let buffer = [0b0110_1010, 0b0101_1100];
        let packet_sequence_control = packet_sequence_control(&buffer);

        assert_eq!(packet_sequence_control.sequence_flags(), SequenceFlags::First);
        assert_eq!(packet_sequence_control.packet_sequence_count_or_packet_name(), 0x2A5C);
    }

    #[test]
    fn decodes_maximum_packet_sequence_count() {
        let buffer = [0b0011_1111, 0b1111_1111];
        let packet_sequence_control = packet_sequence_control(&buffer);

        assert_eq!(packet_sequence_control.sequence_flags(), SequenceFlags::Continuation);
        assert_eq!(packet_sequence_control.packet_sequence_count_or_packet_name(), 0x3FFF);
    }

    #[test]
    fn rejects_invalid_length() {
        let buffer = [0u8; 1];

        assert!(PacketSequenceControl::new(&buffer).is_err());
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0x6A, 0x5C];

        let octets = match PacketSequenceControl::new(&buffer) {
            Ok(packet_sequence_control) => packet_sequence_control.buffer(),
            Err(packet_sequence_control_error) => panic!("invalid packet sequence control: {:?}", packet_sequence_control_error),
        };

        assert_eq!(octets, &[0x6A, 0x5C]);
    }

    #[test]
    fn into_buffer_outlives_packet_sequence_control() {
        let buffer = [0xC0, 0x01];

        let octets = packet_sequence_control(&buffer).into_buffer();

        assert_eq!(octets, &[0xC0, 0x01]);
    }
}
