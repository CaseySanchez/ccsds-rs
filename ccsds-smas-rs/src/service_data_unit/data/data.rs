/// CCSDS 852.0-M-1 - 3.1.9 Data
pub struct Data<'a> {
    buffer: &'a [u8],
}

impl<'a> Data<'a> {
    /// CCSDS 852.0-M-1 - 3.1.9 Data
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 852.0-M-1 - 3.1.9 Data
    pub fn buffer(&self) -> &'a [u8] {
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
}
