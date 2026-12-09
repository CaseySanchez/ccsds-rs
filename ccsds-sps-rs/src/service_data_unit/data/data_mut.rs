pub use crate::service_data_unit::data::data::Data;

/// CCSDS 851.0-M-1 - 3.1.2 Data
pub struct DataMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> DataMut<'a> {
    /// CCSDS 851.0-M-1 - 3.1.2 Data
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 851.0-M-1 - 3.1.2 Data
    pub fn data(&self) -> Data<'_> {
        Data { buffer: self.buffer }
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::data::data_mut::DataMut;

    #[test]
    fn writes_octet_string_in_place() {
        let mut buffer = [0u8; 2];
        let data = DataMut::new(&mut buffer);

        data.buffer.copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(data.data().buffer, &[0xBE, 0xEF]);
    }
}
