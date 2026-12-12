/// CCSDS 732.1-B-3 - 3.2.5 MAP Octet Stream Data
pub struct OctetStreamData<'a> {
    pub buffer: &'a [u8],
}

impl<'a> OctetStreamData<'a> {
    /// CCSDS 732.1-B-3 - 3.2.5 MAP Octet Stream Data
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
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
}
