/// CCSDS 132.0-B-3 - 3.2.3 Virtual Channel Access Service Data Unit (VCA_SDU)
pub struct VirtualChannelAccessServiceDataUnit<'a> {
    buffer: &'a [u8],
}

impl<'a> VirtualChannelAccessServiceDataUnit<'a> {
    /// CCSDS 132.0-B-3 - 3.2.3 Virtual Channel Access Service Data Unit (VCA_SDU)
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 132.0-B-3 - 3.2.3 Virtual Channel Access Service Data Unit (VCA_SDU)
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 3.2.3 Virtual Channel Access Service Data Unit (VCA_SDU)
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
        let buffer = [0xDE, 0xAD];

        let octets = VirtualChannelAccessServiceDataUnit::new(&buffer).into_buffer();

        assert_eq!(octets, &[0xDE, 0xAD]);
    }
}
