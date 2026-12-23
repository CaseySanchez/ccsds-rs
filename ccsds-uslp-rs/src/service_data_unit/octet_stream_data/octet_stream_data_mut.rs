/// CCSDS 732.1-B-3 - 3.2.5 MAP Octet Stream Data
pub struct OctetStreamDataMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> OctetStreamDataMut<'a> {
    /// CCSDS 732.1-B-3 - 3.2.5 MAP Octet Stream Data
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 732.1-B-3 - 3.2.5 MAP Octet Stream Data
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 3.2.5 MAP Octet Stream Data
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 3.2.5 MAP Octet Stream Data
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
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

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 2];

        let mut octet_stream_data = OctetStreamDataMut::new(&mut buffer);

        assert_eq!(octet_stream_data.buffer(), &[0u8; 2]);

        octet_stream_data.buffer_mut().fill(0xFF);

        assert_eq!(octet_stream_data.buffer(), &[0xFF; 2]);
        assert_eq!(buffer, [0xFF; 2]);
    }

    #[test]
    fn into_buffer_mut_outlives_octet_stream_data_mut() {
        let mut buffer = [0u8; 2];

        let octets = OctetStreamDataMut::new(&mut buffer).into_buffer_mut();

        octets.fill(0xFF);

        assert_eq!(buffer, [0xFF; 2]);
    }
}
