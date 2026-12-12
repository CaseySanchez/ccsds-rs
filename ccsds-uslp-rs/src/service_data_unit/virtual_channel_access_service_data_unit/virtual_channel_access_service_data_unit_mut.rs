/// CCSDS 732.1-B-3 - 3.2.4 Virtual Channel Access Service Data Unit
pub struct VirtualChannelAccessServiceDataUnitMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> VirtualChannelAccessServiceDataUnitMut<'a> {
    /// CCSDS 732.1-B-3 - 3.2.4 Virtual Channel Access Service Data Unit
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit_mut::VirtualChannelAccessServiceDataUnitMut;

    #[test]
    fn writes_octets() {
        let mut buffer = [0u8; 2];
        let virtual_channel_access_service_data_unit = VirtualChannelAccessServiceDataUnitMut::new(&mut buffer);

        virtual_channel_access_service_data_unit.buffer.copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(virtual_channel_access_service_data_unit.buffer, &[0xBE, 0xEF]);
    }
}
