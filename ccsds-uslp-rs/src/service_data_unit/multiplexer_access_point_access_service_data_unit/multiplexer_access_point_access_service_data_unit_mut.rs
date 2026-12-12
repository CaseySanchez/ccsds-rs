/// CCSDS 732.1-B-3 - 3.2.3 MAP Access Service Data Unit
pub struct MultiplexerAccessPointAccessServiceDataUnitMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> MultiplexerAccessPointAccessServiceDataUnitMut<'a> {
    /// CCSDS 732.1-B-3 - 3.2.3 MAP Access Service Data Unit
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::multiplexer_access_point_access_service_data_unit::multiplexer_access_point_access_service_data_unit_mut::MultiplexerAccessPointAccessServiceDataUnitMut;

    #[test]
    fn writes_octets() {
        let mut buffer = [0u8; 2];
        let multiplexer_access_point_access_service_data_unit = MultiplexerAccessPointAccessServiceDataUnitMut::new(&mut buffer);

        multiplexer_access_point_access_service_data_unit.buffer.copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(multiplexer_access_point_access_service_data_unit.buffer, &[0xBE, 0xEF]);
    }
}
