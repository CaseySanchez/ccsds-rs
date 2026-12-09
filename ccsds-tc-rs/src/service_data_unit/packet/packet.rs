/// CCSDS 232.0-B-4 - 3.2.2 Packet
pub struct Packet<'a> {
    pub buffer: &'a [u8],
}

impl<'a> Packet<'a> {
    /// CCSDS 232.0-B-4 - 3.2.2 Packet
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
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
}
