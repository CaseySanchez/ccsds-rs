/// CCSDS 732.1-B-3 - 3.2.3 MAP Access Service Data Unit
pub struct MultiplexerAccessPointAccessServiceDataUnit<'a> {
    pub buffer: &'a [u8],
}

impl<'a> MultiplexerAccessPointAccessServiceDataUnit<'a> {
    /// CCSDS 732.1-B-3 - 3.2.3 MAP Access Service Data Unit
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::multiplexer_access_point_access_service_data_unit::multiplexer_access_point_access_service_data_unit::MultiplexerAccessPointAccessServiceDataUnit;

    #[test]
    fn views_octets() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(MultiplexerAccessPointAccessServiceDataUnit::new(&buffer).buffer, &[0xDE, 0xAD]);
    }
}
