/// CCSDS 732.1-B-3 - 3.2.5 MAP Octet Stream Data
pub struct OctetStreamDataMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> OctetStreamDataMut<'a> {
    /// CCSDS 732.1-B-3 - 3.2.5 MAP Octet Stream Data
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::octet_stream_data::octet_stream_data_mut::OctetStreamDataMut;

    #[test]
    fn writes_octets() {
        let mut buffer = [0u8; 2];
        let octet_stream_data = OctetStreamDataMut::new(&mut buffer);

        octet_stream_data.buffer.copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(octet_stream_data.buffer, &[0xBE, 0xEF]);
    }
}
