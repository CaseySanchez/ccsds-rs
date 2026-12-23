/// CCSDS 851.0-M-1 - 3.1.2 Data
pub struct DataMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> DataMut<'a> {
    /// CCSDS 851.0-M-1 - 3.1.2 Data
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 851.0-M-1 - 3.1.2 Data
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 851.0-M-1 - 3.1.2 Data
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 851.0-M-1 - 3.1.2 Data
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::data::data_mut::DataMut;

    #[test]
    fn writes_octet_string_in_place() {
        let mut buffer = [0u8; 2];
        let mut data = DataMut::new(&mut buffer);

        data.buffer_mut().copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(data.buffer(), &[0xBE, 0xEF]);
    }

    #[test]
    fn into_buffer_mut_outlives_data_mut() {
        let mut buffer = [0u8; 2];
        let octets = DataMut::new(&mut buffer).into_buffer_mut();

        octets.copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(buffer, [0xBE, 0xEF]);
    }
}
