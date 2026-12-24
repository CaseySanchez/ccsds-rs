use ccsds_io_rs::framing::DataUnitLength;
use ccsds_io_rs::framing::Framing;

use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
use crate::protocol_data_unit::encapsulation_packet::packet_header::PACKET_HEADER_LENGTH_MAXIMUM;
use crate::protocol_data_unit::encapsulation_packet::packet_header::packet_header::PacketHeader;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncapsulationPacketFramingError {
    /// The Packet Length exceeds the largest length the target can address.
    PacketLengthTooLong,
}

/// Frames Encapsulation Packets in an octet stream by their Length of Length and Packet Length.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EncapsulationPacketFraming;

impl Framing for EncapsulationPacketFraming {
    type Error = EncapsulationPacketFramingError;

    fn minimum_buffer_length(&self) -> usize {
        PACKET_HEADER_LENGTH_MAXIMUM
    }

    /// CCSDS 133.1-B-3 - 4.1.2.8 Packet Length
    fn data_unit_length(&self, octets: &[u8]) -> Result<DataUnitLength, Self::Error> {
        let length_of_length_start = 0;
        let length_of_length_end = length_of_length_start + 1;

        let length_of_length_buffer = match octets.get(length_of_length_start..length_of_length_end) {
            Some(length_of_length_buffer) => length_of_length_buffer,
            None => return Ok(DataUnitLength::Incomplete(length_of_length_end)),
        };

        let length_of_length = match PacketHeader::new(length_of_length_buffer) {
            Ok(packet_header) => packet_header.length_of_length(),
            Err(_) => unreachable!(),
        };

        if length_of_length == LengthOfLength::Absent {
            return Ok(DataUnitLength::Complete(length_of_length.packet_header_length()));
        }

        let packet_header_start = 0;
        let packet_header_end = packet_header_start + length_of_length.packet_header_length();

        let packet_header_buffer = match octets.get(packet_header_start..packet_header_end) {
            Some(packet_header_buffer) => packet_header_buffer,
            None => return Ok(DataUnitLength::Incomplete(packet_header_end)),
        };

        let packet_length = match PacketHeader::new(packet_header_buffer) {
            Ok(packet_header) => packet_header.packet_length(),
            Err(_) => unreachable!(),
        };

        let packet_length = match packet_length {
            Some(packet_length) => packet_length,
            None => unreachable!(),
        };

        match usize::try_from(packet_length) {
            Ok(packet_length) => Ok(DataUnitLength::Complete(packet_length)),
            Err(_) => Err(EncapsulationPacketFramingError::PacketLengthTooLong),
        }
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::stream::receive::StreamReceive;
    use ccsds_io_rs::framing::DataUnitLength;
    use ccsds_io_rs::framing::Framing;
    use ccsds_io_rs::receive::Receive;
    use ccsds_io_rs::receive::ReceivedOctets;
    use ccsds_io_rs::test_support::block_on;

    use crate::protocol_data_unit::encapsulation_packet::encapsulation_packet_framing::EncapsulationPacketFraming;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::PACKET_HEADER_LENGTH_MAXIMUM;

    #[test]
    fn requires_length_of_length() {
        assert_eq!(EncapsulationPacketFraming.minimum_buffer_length(), PACKET_HEADER_LENGTH_MAXIMUM);
        assert_eq!(EncapsulationPacketFraming.data_unit_length(&[]), Ok(DataUnitLength::Incomplete(1)));
    }

    #[test]
    fn determines_idle_packet_length() {
        assert_eq!(EncapsulationPacketFraming.data_unit_length(&[0b1110_0000]), Ok(DataUnitLength::Complete(1)));
    }

    #[test]
    fn requires_packet_header() {
        let cases: [(&[u8], usize); 3] = [(&[0b1110_0101, 0x05], 2), (&[0b1110_0110, 0x00, 0x00, 0x09], 4), (&[0b1110_0111, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0A], 8)];

        for (packet_header, packet_header_length) in cases {
            for length in 1..packet_header_length {
                assert_eq!(EncapsulationPacketFraming.data_unit_length(&packet_header[..length]), Ok(DataUnitLength::Incomplete(packet_header_length)));
            }
        }
    }

    #[test]
    fn determines_packet_length() {
        assert_eq!(EncapsulationPacketFraming.data_unit_length(&[0b1110_0101, 0x05]), Ok(DataUnitLength::Complete(5)));
        assert_eq!(EncapsulationPacketFraming.data_unit_length(&[0b1110_0110, 0x00, 0x01, 0x09, 0xFF]), Ok(DataUnitLength::Complete(0x0109)));
        assert_eq!(EncapsulationPacketFraming.data_unit_length(&[0b1110_0111, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x0A]), Ok(DataUnitLength::Complete(0x0001_000A)));
    }

    #[test]
    fn receives_encapsulation_packets_from_stream() {
        let idle_packet: [u8; 1] = [0b1110_0000];
        let one_octet_packet: [u8; 4] = [0b1110_0101, 0x04, 0xDE, 0xAD];
        let four_octet_packet: [u8; 9] = [0b1110_0111, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x09, 0xBE];
        let stream: [u8; 14] = [0b1110_0000, 0b1110_0101, 0x04, 0xDE, 0xAD, 0b1110_0111, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x09, 0xBE];

        let mut stream_receive = match StreamReceive::<_, _, 16>::new(&stream[..], EncapsulationPacketFraming) {
            Ok(stream_receive) => stream_receive,
            Err(stream_receive_error) => panic!("invalid length: {:?}", stream_receive_error),
        };

        let mut buffer = [0u8; 16];

        assert_eq!(block_on(stream_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&idle_packet[..]));
        assert_eq!(block_on(stream_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&one_octet_packet[..]));
        assert_eq!(block_on(stream_receive.receive(&mut buffer)).map(ReceivedOctets::into_octets), Ok(&four_octet_packet[..]));
    }
}
