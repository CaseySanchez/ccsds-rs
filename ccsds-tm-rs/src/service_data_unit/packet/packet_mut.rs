/// CCSDS 132.0-B-3 - 3.2.2 Packet
pub struct PacketMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> PacketMut<'a> {
    /// CCSDS 132.0-B-3 - 3.2.2 Packet
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 132.0-B-3 - 3.2.2 Packet
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 3.2.2 Packet
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 3.2.2 Packet
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::packet::packet_mut::PacketMut;

    #[test]
    fn writes_octets() {
        let mut buffer = [0u8; 2];
        let packet = PacketMut::new(&mut buffer);

        packet.buffer.copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(packet.buffer, &[0xBE, 0xEF]);
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 2];

        let mut packet = PacketMut::new(&mut buffer);

        assert_eq!(packet.buffer(), &[0u8; 2]);

        packet.buffer_mut().fill(0xFF);

        assert_eq!(packet.buffer(), &[0xFF; 2]);
        assert_eq!(buffer, [0xFF; 2]);
    }

    #[test]
    fn into_buffer_mut_outlives_packet_mut() {
        let mut buffer = [0u8; 2];

        let octets = PacketMut::new(&mut buffer).into_buffer_mut();

        octets.copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(buffer, [0xBE, 0xEF]);
    }
}
