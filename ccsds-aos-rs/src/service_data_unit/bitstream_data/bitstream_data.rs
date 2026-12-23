pub use crate::service_data_unit::bitstream_data::BitstreamDataError;

/// CCSDS 732.0-B-5 - 3.2.3 Bitstream Data
pub struct BitstreamData<'a> {
    buffer: &'a [u8],
    number_of_bits: usize,
}

impl<'a> BitstreamData<'a> {
    /// CCSDS 732.0-B-5 - 3.2.3 Bitstream Data
    pub fn new(buffer: &'a [u8], number_of_bits: usize) -> Result<Self, BitstreamDataError> {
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
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 3.2.3 Bitstream Data
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::bitstream_data::BitstreamDataError;
    use crate::service_data_unit::bitstream_data::bitstream_data::BitstreamData;

    #[test]
    fn views_bits() {
        let buffer = [0xDE, 0xA0];

        match BitstreamData::new(&buffer, 11) {
            Ok(bitstream_data) => {
                assert_eq!(bitstream_data.buffer, &[0xDE, 0xA0]);
                assert_eq!(bitstream_data.number_of_bits, 11);
            },
            Err(_) => panic!("invalid bitstream data"),
        }
    }

    #[test]
    fn rejects_invalid_number_of_bits() {
        assert!(matches!(BitstreamData::new(&[0u8; 2], 17), Err(BitstreamDataError::InvalidNumberOfBits)));
    }

    #[test]
    fn into_buffer_outlives_bitstream_data() {
        let buffer = [0xFFu8; 2];

        let octets = match BitstreamData::new(&buffer, 11) {
            Ok(bitstream_data) => bitstream_data.into_buffer(),
            Err(bitstream_data_error) => panic!("invalid bitstream data: {:?}", bitstream_data_error),
        };

        assert_eq!(octets, &buffer);
    }
}
