pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::AncillaryDataFieldError;

/// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
pub struct AncillaryDataFieldMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> AncillaryDataFieldMut<'a> {
    /// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, AncillaryDataFieldError> {
        if buffer.is_empty() {
            return Err(AncillaryDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::ancillary_data_field_mut::AncillaryDataFieldError;
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::ancillary_data_field_mut::AncillaryDataFieldMut;

    #[test]
    fn accepts_integral_number_of_octets() {
        let mut buffer = [0x11, 0x22];

        assert!(AncillaryDataFieldMut::new(&mut buffer).is_ok());
    }

    #[test]
    fn rejects_empty_buffer() {
        let mut buffer: [u8; 0] = [];

        assert_eq!(AncillaryDataFieldMut::new(&mut buffer).err(), Some(AncillaryDataFieldError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0x11, 0x22];

        let mut ancillary_data_field = match AncillaryDataFieldMut::new(&mut buffer) {
            Ok(ancillary_data_field) => ancillary_data_field,
            Err(ancillary_data_field_error) => panic!("invalid ancillary data field: {:?}", ancillary_data_field_error),
        };

        assert_eq!(ancillary_data_field.buffer(), &[0x11, 0x22]);

        ancillary_data_field.buffer_mut().copy_from_slice(&[0x33, 0x44]);

        assert_eq!(ancillary_data_field.buffer(), &[0x33, 0x44]);
        assert_eq!(buffer, [0x33, 0x44]);
    }

    #[test]
    fn into_buffer_mut_outlives_ancillary_data_field_mut() {
        let mut buffer = [0xDE, 0xAD];

        let ancillary_data_field = match AncillaryDataFieldMut::new(&mut buffer) {
            Ok(ancillary_data_field) => ancillary_data_field,
            Err(ancillary_data_field_error) => panic!("invalid ancillary data field: {:?}", ancillary_data_field_error),
        };

        ancillary_data_field.into_buffer_mut().copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(buffer, [0xBE, 0xEF]);
    }
}
