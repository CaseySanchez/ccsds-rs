/// CCSDS 732.0-B-5 - 3.2.4 Virtual Channel Access Service Data Unit
pub struct VirtualChannelAccessServiceDataUnit<'a> {
    buffer: &'a [u8],
}

impl<'a> VirtualChannelAccessServiceDataUnit<'a> {
    /// CCSDS 732.0-B-5 - 3.2.4 Virtual Channel Access Service Data Unit
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 732.0-B-5 - 3.2.4 Virtual Channel Access Service Data Unit
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 3.2.4 Virtual Channel Access Service Data Unit
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

    #[test]
    fn views_octets() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(VirtualChannelAccessServiceDataUnit::new(&buffer).buffer, &[0xDE, 0xAD]);
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 2];

        let octets = VirtualChannelAccessServiceDataUnit::new(&buffer).buffer();

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_virtual_channel_access_service_data_unit() {
        let buffer = [0xFFu8; 2];

        let octets = VirtualChannelAccessServiceDataUnit::new(&buffer).into_buffer();

        assert_eq!(octets, &buffer);
    }
}
