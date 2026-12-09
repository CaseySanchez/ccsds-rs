pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::PacketSecondaryHeaderError;

pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::time_code_field::TimeCodeField;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::TimeCodeFieldError;

pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::ancillary_data_field::AncillaryDataField;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::AncillaryDataFieldError;

/// CCSDS 133.0-B-2 - 4.1.4.2 Packet Secondary Header
pub struct PacketSecondaryHeader<'a> {
    pub time_code_field: Option<TimeCodeField<'a>>,
    pub ancillary_data_field: Option<AncillaryDataField<'a>>,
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

        let time_code_field_start = 0usize;
        let time_code_field_end = time_code_field_start + time_code_field_length;

        let time_code_field = if time_code_field_length != 0 {
            match TimeCodeField::new(&buffer[time_code_field_start..time_code_field_end]) {
                Ok(time_code_field) => Some(time_code_field),
                Err(time_code_field_error) => return Err(PacketSecondaryHeaderError::TimeCodeFieldError(time_code_field_error)),
            }
        } else {
            None
        };

        let ancillary_data_field_start = time_code_field_end;
        let ancillary_data_field_end = ancillary_data_field_start + ancillary_data_field_length;

        let ancillary_data_field = if ancillary_data_field_length != 0 {
            match AncillaryDataField::new(&buffer[ancillary_data_field_start..ancillary_data_field_end]) {
                Ok(ancillary_data_field) => Some(ancillary_data_field),
                Err(ancillary_data_field_error) => return Err(PacketSecondaryHeaderError::AncillaryDataFieldError(ancillary_data_field_error)),
            }
        } else {
            None
        };

        Ok(Self {
            time_code_field,
            ancillary_data_field,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::packet_secondary_header::PacketSecondaryHeader;
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::packet_secondary_header::PacketSecondaryHeaderError;

    fn packet_secondary_header(buffer: &[u8], time_code_field_length: usize, ancillary_data_field_length: usize) -> PacketSecondaryHeader<'_> {
        match PacketSecondaryHeader::new(buffer, time_code_field_length, ancillary_data_field_length) {
            Ok(packet_secondary_header) => packet_secondary_header,
            Err(packet_secondary_header_error) => panic!("invalid secondary header: {:?}", packet_secondary_header_error),
        }
    }

    #[test]
    fn decodes_time_code_field_only() {
        let buffer = [0x11, 0x22];
        let packet_secondary_header = packet_secondary_header(&buffer, 2, 0);

        assert!(packet_secondary_header.ancillary_data_field.is_none());

        match packet_secondary_header.time_code_field {
            Some(time_code_field) => assert_eq!(time_code_field.buffer, &[0x11, 0x22]),
            None => panic!("missing time code field"),
        }
    }

    #[test]
    fn decodes_ancillary_data_field_only() {
        let buffer = [0x33, 0x44];
        let packet_secondary_header = packet_secondary_header(&buffer, 0, 2);

        assert!(packet_secondary_header.time_code_field.is_none());

        match packet_secondary_header.ancillary_data_field {
            Some(ancillary_data_field) => assert_eq!(ancillary_data_field.buffer, &[0x33, 0x44]),
            None => panic!("missing ancillary data field"),
        }
    }

    #[test]
    fn decodes_time_code_field_followed_by_ancillary_data_field() {
        let buffer = [0x11, 0x22, 0x33];
        let packet_secondary_header = packet_secondary_header(&buffer, 2, 1);

        match packet_secondary_header.time_code_field {
            Some(time_code_field) => assert_eq!(time_code_field.buffer, &[0x11, 0x22]),
            None => panic!("missing time code field"),
        }

        match packet_secondary_header.ancillary_data_field {
            Some(ancillary_data_field) => assert_eq!(ancillary_data_field.buffer, &[0x33]),
            None => panic!("missing ancillary data field"),
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        let buffer = [0x11, 0x22, 0x33];

        assert_eq!(PacketSecondaryHeader::new(&buffer, 0, 0).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeader::new(&buffer, 2, 0).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeader::new(&buffer, 2, 2).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeader::new(&buffer, usize::MAX, 1).err(), Some(PacketSecondaryHeaderError::InvalidLength));
    }
}
