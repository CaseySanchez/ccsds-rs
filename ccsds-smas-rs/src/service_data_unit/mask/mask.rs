/// CCSDS 852.0-M-1 - 3.1.8 Mask
pub struct Mask<'a> {
    pub buffer: &'a [u8],
}

impl<'a> Mask<'a> {
    /// CCSDS 852.0-M-1 - 3.1.8 Mask
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::mask::mask::Mask;

    #[test]
    fn views_octet_string() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(Mask::new(&buffer).buffer, &[0xDE, 0xAD]);
    }
}
