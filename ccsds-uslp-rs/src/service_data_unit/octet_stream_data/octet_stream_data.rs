/// CCSDS 732.1-B-3 - 3.2.5 MAP Octet Stream Data
pub struct OctetStreamData<'a> {
    buffer: &'a [u8],
}

impl<'a> OctetStreamData<'a> {
    /// CCSDS 732.1-B-3 - 3.2.5 MAP Octet Stream Data
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 732.1-B-3 - 3.2.5 MAP Octet Stream Data
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 3.2.5 MAP Octet Stream Data
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::octet_stream_data::octet_stream_data::OctetStreamData;

    #[test]
    fn views_octets() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(OctetStreamData::new(&buffer).buffer, &[0xDE, 0xAD]);
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 2];

        let octets = OctetStreamData::new(&buffer).buffer();

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_octet_stream_data() {
        let buffer = [0xFFu8; 2];

        let octets = OctetStreamData::new(&buffer).into_buffer();

        assert_eq!(octets, &buffer);
    }
}
