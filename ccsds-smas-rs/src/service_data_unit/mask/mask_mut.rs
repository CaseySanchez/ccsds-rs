/// CCSDS 852.0-M-1 - 3.1.8 Mask
pub struct MaskMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> MaskMut<'a> {
    /// CCSDS 852.0-M-1 - 3.1.8 Mask
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 852.0-M-1 - 3.1.8 Mask
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 852.0-M-1 - 3.1.8 Mask
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 852.0-M-1 - 3.1.8 Mask
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::mask::mask_mut::MaskMut;

    #[test]
    fn writes_octet_string_in_place() {
        let mut buffer = [0u8; 2];
        let mut mask = MaskMut::new(&mut buffer);

        mask.buffer_mut().copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(mask.buffer(), &[0xBE, 0xEF]);
    }

    #[test]
    fn into_buffer_mut_outlives_mask_mut() {
        let mut buffer = [0u8; 2];
        let octet_string = MaskMut::new(&mut buffer).into_buffer_mut();

        octet_string.copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(buffer, [0xBE, 0xEF]);
    }
}
