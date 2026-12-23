/// CCSDS 232.0-B-4 - 3.2.4 Virtual Channel Access Service Data Unit (VCA_SDU)
pub struct VirtualChannelAccessServiceDataUnitMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> VirtualChannelAccessServiceDataUnitMut<'a> {
    /// CCSDS 232.0-B-4 - 3.2.4 Virtual Channel Access Service Data Unit (VCA_SDU)
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 232.0-B-4 - 3.2.4 Virtual Channel Access Service Data Unit (VCA_SDU)
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 232.0-B-4 - 3.2.4 Virtual Channel Access Service Data Unit (VCA_SDU)
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 232.0-B-4 - 3.2.4 Virtual Channel Access Service Data Unit (VCA_SDU)
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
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

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 2];

        let mut virtual_channel_access_service_data_unit = VirtualChannelAccessServiceDataUnitMut::new(&mut buffer);

        assert_eq!(virtual_channel_access_service_data_unit.buffer(), &[0u8; 2]);

        virtual_channel_access_service_data_unit.buffer_mut().fill(0xFF);

        assert_eq!(virtual_channel_access_service_data_unit.buffer(), &[0xFF; 2]);
        assert_eq!(buffer, [0xFF; 2]);
    }

    #[test]
    fn into_buffer_mut_outlives_virtual_channel_access_service_data_unit_mut() {
        let mut buffer = [0u8; 2];

        let octets = VirtualChannelAccessServiceDataUnitMut::new(&mut buffer).into_buffer_mut();

        octets.copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(buffer, [0xBE, 0xEF]);
    }
}
