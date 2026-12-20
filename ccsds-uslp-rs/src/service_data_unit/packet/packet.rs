/// CCSDS 732.1-B-3 - 3.2.2 Packet
pub struct Packet<'a> {
    buffer: &'a [u8],
}

impl<'a> Packet<'a> {
    /// CCSDS 732.1-B-3 - 3.2.2 Packet
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 732.1-B-3 - 3.2.2 Packet
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::packet::packet::Packet;

    #[test]
    fn views_octets() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(Packet::new(&buffer).buffer, &[0xDE, 0xAD]);
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 2];

        let octets = Packet::new(&buffer).buffer();

        assert_eq!(octets, &buffer);
    }
}
