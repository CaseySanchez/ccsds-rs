pub use crate::service_data_unit::bitstream_data::BitstreamDataError;

/// CCSDS 732.0-B-5 - 3.2.3 Bitstream Data
pub struct BitstreamDataMut<'a> {
    buffer: &'a mut [u8],
    number_of_bits: usize,
}

impl<'a> BitstreamDataMut<'a> {
    /// CCSDS 732.0-B-5 - 3.2.3 Bitstream Data
    pub fn new(buffer: &'a mut [u8], number_of_bits: usize) -> Result<Self, BitstreamDataError> {
        if number_of_bits > buffer.len() * 8 {
            return Err(BitstreamDataError::InvalidNumberOfBits);
        }

        Ok(Self { buffer, number_of_bits })
    }

    /// CCSDS 732.0-B-5 - 3.2.3 Bitstream Data
    pub fn number_of_bits(&self) -> usize {
        self.number_of_bits
    }

    /// CCSDS 732.0-B-5 - 3.2.3 Bitstream Data
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 3.2.3 Bitstream Data
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::bitstream_data::BitstreamDataError;
    use crate::service_data_unit::bitstream_data::bitstream_data_mut::BitstreamDataMut;

    #[test]
    fn views_bits() {
        let mut buffer = [0xDE, 0xA0];

        match BitstreamDataMut::new(&mut buffer, 11) {
            Ok(bitstream_data) => {
                assert_eq!(bitstream_data.buffer, &[0xDE, 0xA0]);
                assert_eq!(bitstream_data.number_of_bits, 11);
            },
            Err(_) => panic!("invalid bitstream data"),
        }
    }

    #[test]
    fn rejects_invalid_number_of_bits() {
        assert!(matches!(BitstreamDataMut::new(&mut [0u8; 2], 17), Err(BitstreamDataError::InvalidNumberOfBits)));
    }
}
