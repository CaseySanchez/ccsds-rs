use core::convert::Infallible;

use ccsds_io_rs::framing::DataUnitLength;
use ccsds_io_rs::framing::Framing;

use crate::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_primary_header::PacketPrimaryHeader;

/// Frames Space Packets in an octet stream by their Packet Data Length.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SpacePacketFraming;

impl Framing for SpacePacketFraming {
    type Error = Infallible;

    fn minimum_buffer_length(&self) -> usize {
        PACKET_PRIMARY_HEADER_LENGTH
    }

    /// CCSDS 133.0-B-2 - 4.1.3.5 Packet Data Length
    fn data_unit_length(&self, octets: &[u8]) -> Result<DataUnitLength, Self::Error> {
        let packet_primary_header_start = 0;
        let packet_primary_header_end = packet_primary_header_start + PACKET_PRIMARY_HEADER_LENGTH;

        let packet_primary_header_buffer = match octets.get(packet_primary_header_start..packet_primary_header_end) {
            Some(packet_primary_header_buffer) => packet_primary_header_buffer,
            None => return Ok(DataUnitLength::Incomplete(PACKET_PRIMARY_HEADER_LENGTH)),
        };

        let packet_primary_header = match PacketPrimaryHeader::new(packet_primary_header_buffer) {
            Ok(packet_primary_header) => packet_primary_header,
            Err(_) => unreachable!(),
        };

        let packet_data_field_length = usize::from(packet_primary_header.packet_data_length()) + 1;

        Ok(DataUnitLength::Complete(PACKET_PRIMARY_HEADER_LENGTH + packet_data_field_length))
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::framing::DataUnitLength;
    use ccsds_io_rs::framing::Framing;

    use crate::protocol_data_unit::space_packet::SPACE_PACKET_MAXIMUM_LENGTH;
    use crate::protocol_data_unit::space_packet::SPACE_PACKET_MINIMUM_LENGTH;
    use crate::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;
    use crate::protocol_data_unit::space_packet::space_packet_framing::SpacePacketFraming;

    #[test]
    fn requires_packet_primary_header() {
        let space_packet = [0x08, 0x80, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        assert_eq!(SpacePacketFraming.minimum_buffer_length(), PACKET_PRIMARY_HEADER_LENGTH);

        for length in 0..PACKET_PRIMARY_HEADER_LENGTH {
            assert_eq!(SpacePacketFraming.data_unit_length(&space_packet[..length]), Ok(DataUnitLength::Incomplete(PACKET_PRIMARY_HEADER_LENGTH)));
        }
    }

    #[test]
    fn determines_space_packet_length() {
        assert_eq!(SpacePacketFraming.data_unit_length(&[0x08, 0x80, 0xC0, 0x00, 0x00, 0x00]), Ok(DataUnitLength::Complete(SPACE_PACKET_MINIMUM_LENGTH)));
        assert_eq!(SpacePacketFraming.data_unit_length(&[0x08, 0x80, 0xC0, 0x00, 0x00, 0x01, 0xDE]), Ok(DataUnitLength::Complete(8)));
        assert_eq!(SpacePacketFraming.data_unit_length(&[0x08, 0x80, 0xC0, 0x00, 0xFF, 0xFF]), Ok(DataUnitLength::Complete(SPACE_PACKET_MAXIMUM_LENGTH)));
    }
}
