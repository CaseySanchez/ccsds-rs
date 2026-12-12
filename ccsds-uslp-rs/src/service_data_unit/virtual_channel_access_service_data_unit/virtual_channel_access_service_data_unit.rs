/// CCSDS 732.1-B-3 - 3.2.4 Virtual Channel Access Service Data Unit
pub struct VirtualChannelAccessServiceDataUnit<'a> {
    pub buffer: &'a [u8],
}

impl<'a> VirtualChannelAccessServiceDataUnit<'a> {
    /// CCSDS 732.1-B-3 - 3.2.4 Virtual Channel Access Service Data Unit
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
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
}
