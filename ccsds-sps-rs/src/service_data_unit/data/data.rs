/// CCSDS 851.0-M-1 - 3.1.2 Data
pub struct Data<'a> {
    pub buffer: &'a [u8],
}

impl<'a> Data<'a> {
    /// CCSDS 851.0-M-1 - 3.1.2 Data
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::data::data::Data;

    #[test]
    fn views_octet_string() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(Data::new(&buffer).buffer, &[0xDE, 0xAD]);
    }
}
