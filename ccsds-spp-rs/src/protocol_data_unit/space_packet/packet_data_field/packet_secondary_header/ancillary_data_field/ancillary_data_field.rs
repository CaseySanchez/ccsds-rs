pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::AncillaryDataFieldError;

/// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
pub struct AncillaryDataField<'a> {
    buffer: &'a [u8],
}

impl<'a> AncillaryDataField<'a> {
    /// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
    pub fn new(buffer: &'a [u8]) -> Result<Self, AncillaryDataFieldError> {
        if buffer.is_empty() {
            return Err(AncillaryDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::ancillary_data_field::AncillaryDataField;
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::ancillary_data_field::AncillaryDataFieldError;

    #[test]
    fn accepts_integral_number_of_octets() {
        let buffer = [0x11, 0x22];

        assert!(AncillaryDataField::new(&buffer).is_ok());
    }

    #[test]
    fn rejects_empty_buffer() {
        let buffer: [u8; 0] = [];

        assert_eq!(AncillaryDataField::new(&buffer).err(), Some(AncillaryDataFieldError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0x11, 0x22];

        let octets = match AncillaryDataField::new(&buffer) {
            Ok(ancillary_data_field) => ancillary_data_field.buffer(),
            Err(ancillary_data_field_error) => panic!("invalid ancillary data field: {:?}", ancillary_data_field_error),
        };

        assert_eq!(octets, &[0x11, 0x22]);
    }

    #[test]
    fn into_buffer_outlives_ancillary_data_field() {
        let buffer = [0x11, 0x22];

        let octets = match AncillaryDataField::new(&buffer) {
            Ok(ancillary_data_field) => ancillary_data_field.into_buffer(),
            Err(ancillary_data_field_error) => panic!("invalid ancillary data field: {:?}", ancillary_data_field_error),
        };

        assert_eq!(octets, &[0x11, 0x22]);
    }
}
