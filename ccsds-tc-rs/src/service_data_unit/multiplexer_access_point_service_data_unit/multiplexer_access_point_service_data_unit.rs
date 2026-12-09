/// CCSDS 232.0-B-4 - 3.2.3 MAP Channel Access Service Data Unit (MAP_SDU)
pub struct MultiplexerAccessPointServiceDataUnit<'a> {
    pub buffer: &'a [u8],
}

impl<'a> MultiplexerAccessPointServiceDataUnit<'a> {
    /// CCSDS 232.0-B-4 - 3.2.3 MAP Channel Access Service Data Unit (MAP_SDU)
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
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
}
