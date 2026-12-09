use crate::service_data_unit::multiplexer_access_point_service_data_unit::multiplexer_access_point_service_data_unit::MultiplexerAccessPointServiceDataUnit;

/// CCSDS 232.0-B-4 - 3.2.3 MAP Channel Access Service Data Unit (MAP_SDU)
pub struct MultiplexerAccessPointServiceDataUnitMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> MultiplexerAccessPointServiceDataUnitMut<'a> {
    /// CCSDS 232.0-B-4 - 3.2.3 MAP Channel Access Service Data Unit (MAP_SDU)
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 232.0-B-4 - 3.2.3 MAP Channel Access Service Data Unit (MAP_SDU)
    pub fn multiplexer_access_point_service_data_unit(&self) -> MultiplexerAccessPointServiceDataUnit<'_> {
        MultiplexerAccessPointServiceDataUnit { buffer: self.buffer }
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::multiplexer_access_point_service_data_unit::multiplexer_access_point_service_data_unit_mut::MultiplexerAccessPointServiceDataUnitMut;

    #[test]
    fn writes_octets() {
        let mut buffer = [0u8; 2];
        let multiplexer_access_point_service_data_unit = MultiplexerAccessPointServiceDataUnitMut::new(&mut buffer);

        multiplexer_access_point_service_data_unit.buffer.copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(multiplexer_access_point_service_data_unit.multiplexer_access_point_service_data_unit().buffer, &[0xBE, 0xEF]);
    }
}
