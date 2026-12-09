pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::AncillaryDataFieldError;

/// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
pub struct AncillaryDataFieldMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> AncillaryDataFieldMut<'a> {
    /// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, AncillaryDataFieldError> {
        if buffer.is_empty() {
            return Err(AncillaryDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::ancillary_data_field_mut::AncillaryDataFieldMut;
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::ancillary_data_field_mut::AncillaryDataFieldError;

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
}
