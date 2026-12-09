pub use crate::service_data_unit::mask::mask::Mask;

/// CCSDS 852.0-M-1 - 3.1.8 Mask
pub struct MaskMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> MaskMut<'a> {
    /// CCSDS 852.0-M-1 - 3.1.8 Mask
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 852.0-M-1 - 3.1.8 Mask
    pub fn mask(&self) -> Mask<'_> {
        Mask { buffer: self.buffer }
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::mask::mask_mut::MaskMut;

    #[test]
    fn writes_octet_string_in_place() {
        let mut buffer = [0u8; 2];
        let mask = MaskMut::new(&mut buffer);

        mask.buffer.copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(mask.mask().buffer, &[0xBE, 0xEF]);
    }
}
