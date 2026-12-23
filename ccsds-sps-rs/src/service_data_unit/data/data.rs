/// CCSDS 851.0-M-1 - 3.1.2 Data
pub struct Data<'a> {
    buffer: &'a [u8],
}

impl<'a> Data<'a> {
    /// CCSDS 851.0-M-1 - 3.1.2 Data
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 851.0-M-1 - 3.1.2 Data
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 851.0-M-1 - 3.1.2 Data
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::data::data::Data;

    #[test]
    fn views_octet_string() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(Data::new(&buffer).buffer(), &[0xDE, 0xAD]);
    }

    #[test]
    fn into_buffer_outlives_data() {
        let buffer = [0xDE, 0xAD];
        let octets = Data::new(&buffer).into_buffer();

        assert_eq!(octets, &[0xDE, 0xAD]);
    }
}
