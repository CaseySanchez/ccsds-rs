/// CCSDS 232.0-B-4 - 3.2.3 MAP Channel Access Service Data Unit (MAP_SDU)
pub struct MultiplexerAccessPointServiceDataUnit<'a> {
    buffer: &'a [u8],
}

impl<'a> MultiplexerAccessPointServiceDataUnit<'a> {
    /// CCSDS 232.0-B-4 - 3.2.3 MAP Channel Access Service Data Unit (MAP_SDU)
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 232.0-B-4 - 3.2.3 MAP Channel Access Service Data Unit (MAP_SDU)
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 232.0-B-4 - 3.2.3 MAP Channel Access Service Data Unit (MAP_SDU)
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::multiplexer_access_point_service_data_unit::multiplexer_access_point_service_data_unit::MultiplexerAccessPointServiceDataUnit;

    #[test]
    fn views_octets() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(MultiplexerAccessPointServiceDataUnit::new(&buffer).buffer, &[0xDE, 0xAD]);
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 2];

        let octets = MultiplexerAccessPointServiceDataUnit::new(&buffer).buffer();

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_multiplexer_access_point_service_data_unit() {
        let buffer = [0xDE, 0xAD];

        let octets = MultiplexerAccessPointServiceDataUnit::new(&buffer).into_buffer();

        assert_eq!(octets, &buffer);
    }
}
