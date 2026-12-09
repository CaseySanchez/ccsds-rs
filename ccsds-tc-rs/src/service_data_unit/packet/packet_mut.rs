use crate::service_data_unit::packet::packet::Packet;

/// CCSDS 232.0-B-4 - 3.2.2 Packet
pub struct PacketMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> PacketMut<'a> {
    /// CCSDS 232.0-B-4 - 3.2.2 Packet
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 232.0-B-4 - 3.2.2 Packet
    pub fn packet(&self) -> Packet<'_> {
        Packet { buffer: self.buffer }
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

        assert_eq!(packet.packet().buffer, &[0xBE, 0xEF]);
    }
}
