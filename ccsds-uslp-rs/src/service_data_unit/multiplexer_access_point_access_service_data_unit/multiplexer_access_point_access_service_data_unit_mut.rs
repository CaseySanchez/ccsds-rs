/// CCSDS 732.1-B-3 - 3.2.3 MAP Access Service Data Unit
pub struct MultiplexerAccessPointAccessServiceDataUnitMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> MultiplexerAccessPointAccessServiceDataUnitMut<'a> {
    /// CCSDS 732.1-B-3 - 3.2.3 MAP Access Service Data Unit
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 732.1-B-3 - 3.2.3 MAP Access Service Data Unit
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 3.2.3 MAP Access Service Data Unit
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 3.2.3 MAP Access Service Data Unit
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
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

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 2];

        let mut multiplexer_access_point_access_service_data_unit = MultiplexerAccessPointAccessServiceDataUnitMut::new(&mut buffer);

        assert_eq!(multiplexer_access_point_access_service_data_unit.buffer(), &[0u8; 2]);

        multiplexer_access_point_access_service_data_unit.buffer_mut().fill(0xFF);

        assert_eq!(multiplexer_access_point_access_service_data_unit.buffer(), &[0xFF; 2]);
        assert_eq!(buffer, [0xFF; 2]);
    }

    #[test]
    fn into_buffer_mut_outlives_multiplexer_access_point_access_service_data_unit_mut() {
        let mut buffer = [0u8; 2];

        let octets = MultiplexerAccessPointAccessServiceDataUnitMut::new(&mut buffer).into_buffer_mut();

        octets.fill(0xFF);

        assert_eq!(buffer, [0xFF; 2]);
    }
}
