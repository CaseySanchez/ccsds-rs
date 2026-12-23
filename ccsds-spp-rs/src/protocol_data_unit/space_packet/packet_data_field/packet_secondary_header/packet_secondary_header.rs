pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::PacketSecondaryHeaderError;

pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::TimeCodeFieldError;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::time_code_field::TimeCodeField;

pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::AncillaryDataFieldError;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::ancillary_data_field::AncillaryDataField;

/// CCSDS 133.0-B-2 - 4.1.4.2 Packet Secondary Header
pub struct PacketSecondaryHeader<'a> {
    buffer: &'a [u8],
    time_code_field_length: usize,
    ancillary_data_field_length: usize,
}

impl<'a> PacketSecondaryHeader<'a> {
    /// CCSDS 133.0-B-2 - 4.1.4.2.1 General
    pub fn new(buffer: &'a [u8], time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Self, PacketSecondaryHeaderError> {
        let packet_secondary_header_length = match time_code_field_length.checked_add(ancillary_data_field_length) {
            Some(packet_secondary_header_length) => packet_secondary_header_length,
            None => return Err(PacketSecondaryHeaderError::InvalidLength),
        };

        if packet_secondary_header_length == 0 || buffer.len() != packet_secondary_header_length {
            return Err(PacketSecondaryHeaderError::InvalidLength);
        }

        Ok(Self {
            buffer,
            time_code_field_length,
            ancillary_data_field_length,
        })
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2 Packet Secondary Header
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
    pub fn time_code_field(&self) -> Option<TimeCodeField<'a>> {
        if self.time_code_field_length == 0 {
            return None;
        }

        let time_code_field_start = 0usize;
        let time_code_field_end = time_code_field_start + self.time_code_field_length;

        match TimeCodeField::new(&self.buffer[time_code_field_start..time_code_field_end]) {
            Ok(time_code_field) => Some(time_code_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
    pub fn ancillary_data_field(&self) -> Option<AncillaryDataField<'a>> {
        if self.ancillary_data_field_length == 0 {
            return None;
        }

        let time_code_field_start = 0usize;
        let time_code_field_end = time_code_field_start + self.time_code_field_length;

        let ancillary_data_field_start = time_code_field_end;
        let ancillary_data_field_end = ancillary_data_field_start + self.ancillary_data_field_length;

        match AncillaryDataField::new(&self.buffer[ancillary_data_field_start..ancillary_data_field_end]) {
            Ok(ancillary_data_field) => Some(ancillary_data_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
    pub fn into_time_code_field(self) -> Option<TimeCodeField<'a>> {
        if self.time_code_field_length == 0 {
            return None;
        }

        let time_code_field_start = 0usize;
        let time_code_field_end = time_code_field_start + self.time_code_field_length;

        match TimeCodeField::new(&self.buffer[time_code_field_start..time_code_field_end]) {
            Ok(time_code_field) => Some(time_code_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
    pub fn into_ancillary_data_field(self) -> Option<AncillaryDataField<'a>> {
        if self.ancillary_data_field_length == 0 {
            return None;
        }

        let time_code_field_start = 0usize;
        let time_code_field_end = time_code_field_start + self.time_code_field_length;

        let ancillary_data_field_start = time_code_field_end;
        let ancillary_data_field_end = ancillary_data_field_start + self.ancillary_data_field_length;

        match AncillaryDataField::new(&self.buffer[ancillary_data_field_start..ancillary_data_field_end]) {
            Ok(ancillary_data_field) => Some(ancillary_data_field),
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::packet_secondary_header::PacketSecondaryHeader;
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::packet_secondary_header::PacketSecondaryHeaderError;

    #[test]
    fn decodes_time_code_field_only() {
        let buffer = [0x11, 0x22];

        let packet_secondary_header = match PacketSecondaryHeader::new(&buffer, 2, 0) {
            Ok(packet_secondary_header) => packet_secondary_header,
            Err(packet_secondary_header_error) => panic!("invalid secondary header: {:?}", packet_secondary_header_error),
        };

        assert!(packet_secondary_header.ancillary_data_field().is_none());

        match packet_secondary_header.time_code_field() {
            Some(time_code_field) => assert_eq!(time_code_field.buffer(), &[0x11, 0x22]),
            None => panic!("missing time code field"),
        }
    }

    #[test]
    fn decodes_ancillary_data_field_only() {
        let buffer = [0x33, 0x44];

        let packet_secondary_header = match PacketSecondaryHeader::new(&buffer, 0, 2) {
            Ok(packet_secondary_header) => packet_secondary_header,
            Err(packet_secondary_header_error) => panic!("invalid secondary header: {:?}", packet_secondary_header_error),
        };

        assert!(packet_secondary_header.time_code_field().is_none());

        match packet_secondary_header.ancillary_data_field() {
            Some(ancillary_data_field) => assert_eq!(ancillary_data_field.buffer(), &[0x33, 0x44]),
            None => panic!("missing ancillary data field"),
        }
    }

    #[test]
    fn decodes_time_code_field_followed_by_ancillary_data_field() {
        let buffer = [0x11, 0x22, 0x33];

        let packet_secondary_header = match PacketSecondaryHeader::new(&buffer, 2, 1) {
            Ok(packet_secondary_header) => packet_secondary_header,
            Err(packet_secondary_header_error) => panic!("invalid secondary header: {:?}", packet_secondary_header_error),
        };

        match packet_secondary_header.time_code_field() {
            Some(time_code_field) => assert_eq!(time_code_field.buffer(), &[0x11, 0x22]),
            None => panic!("missing time code field"),
        }

        match packet_secondary_header.ancillary_data_field() {
            Some(ancillary_data_field) => assert_eq!(ancillary_data_field.buffer(), &[0x33]),
            None => panic!("missing ancillary data field"),
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        let buffer = [0x11, 0x22, 0x33];

        assert_eq!(PacketSecondaryHeader::new(&buffer, 0, 0).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeader::new(&buffer, 2, 0).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeader::new(&buffer, 0, 2).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeader::new(&buffer, 2, 2).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeader::new(&buffer, usize::MAX, 1).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeader::new(&buffer, 1, usize::MAX).err(), Some(PacketSecondaryHeaderError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0x11, 0x22, 0x33];

        let octets = match PacketSecondaryHeader::new(&buffer, 2, 1) {
            Ok(packet_secondary_header) => packet_secondary_header.buffer(),
            Err(packet_secondary_header_error) => panic!("invalid packet secondary header: {:?}", packet_secondary_header_error),
        };

        assert_eq!(octets, &[0x11, 0x22, 0x33]);
    }

    #[test]
    fn into_subfields_outlive_packet_secondary_header() {
        let buffer = [0x11, 0x22, 0x33];

        let time_code_field = match PacketSecondaryHeader::new(&buffer, 2, 1) {
            Ok(packet_secondary_header) => packet_secondary_header.into_time_code_field(),
            Err(packet_secondary_header_error) => panic!("invalid packet secondary header: {:?}", packet_secondary_header_error),
        };

        let ancillary_data_field = match PacketSecondaryHeader::new(&buffer, 2, 1) {
            Ok(packet_secondary_header) => packet_secondary_header.into_ancillary_data_field(),
            Err(packet_secondary_header_error) => panic!("invalid packet secondary header: {:?}", packet_secondary_header_error),
        };

        match time_code_field {
            Some(time_code_field) => assert_eq!(time_code_field.buffer(), &[0x11, 0x22]),
            None => panic!("missing time code field"),
        }

        match ancillary_data_field {
            Some(ancillary_data_field) => assert_eq!(ancillary_data_field.buffer(), &[0x33]),
            None => panic!("missing ancillary data field"),
        }

        match PacketSecondaryHeader::new(&buffer, 0, 3) {
            Ok(packet_secondary_header) => assert!(packet_secondary_header.into_time_code_field().is_none()),
            Err(packet_secondary_header_error) => panic!("invalid packet secondary header: {:?}", packet_secondary_header_error),
        }

        match PacketSecondaryHeader::new(&buffer, 3, 0) {
            Ok(packet_secondary_header) => assert!(packet_secondary_header.into_ancillary_data_field().is_none()),
            Err(packet_secondary_header_error) => panic!("invalid packet secondary header: {:?}", packet_secondary_header_error),
        }
    }
}
