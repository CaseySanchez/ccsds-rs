/// CCSDS 852.0-M-1 - 3.1.8 Mask
pub struct Mask<'a> {
    buffer: &'a [u8],
}

impl<'a> Mask<'a> {
    /// CCSDS 852.0-M-1 - 3.1.8 Mask
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 852.0-M-1 - 3.1.8 Mask
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 852.0-M-1 - 3.1.8 Mask
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::mask::mask::Mask;

    #[test]
    fn views_octet_string() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(Mask::new(&buffer).buffer(), &[0xDE, 0xAD]);
    }

    #[test]
    fn into_buffer_outlives_mask() {
        let buffer = [0xDE, 0xAD];
        let octet_string = Mask::new(&buffer).into_buffer();

        assert_eq!(octet_string, &[0xDE, 0xAD]);
    }
}
