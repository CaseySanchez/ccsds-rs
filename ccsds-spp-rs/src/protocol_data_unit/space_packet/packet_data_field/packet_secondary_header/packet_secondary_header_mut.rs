pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::PacketSecondaryHeaderError;

pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::time_code_field_mut::TimeCodeFieldMut;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::TimeCodeFieldError;

pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::ancillary_data_field_mut::AncillaryDataFieldMut;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::AncillaryDataFieldError;

/// CCSDS 133.0-B-2 - 4.1.4.2 Packet Secondary Header
pub struct PacketSecondaryHeaderMut<'a> {
    pub time_code_field: Option<TimeCodeFieldMut<'a>>,
    pub ancillary_data_field: Option<AncillaryDataFieldMut<'a>>,
}

impl<'a> PacketSecondaryHeaderMut<'a> {
    /// CCSDS 133.0-B-2 - 4.1.4.2.1 General
    pub fn new(buffer: &'a mut [u8], time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Self, PacketSecondaryHeaderError> {
        let packet_secondary_header_length = match time_code_field_length.checked_add(ancillary_data_field_length) {
            Some(packet_secondary_header_length) => packet_secondary_header_length,
            None => return Err(PacketSecondaryHeaderError::InvalidLength),
        };

        if packet_secondary_header_length == 0 || buffer.len() != packet_secondary_header_length {
            return Err(PacketSecondaryHeaderError::InvalidLength);
        }

        let (time_code_field_buffer, ancillary_data_field_buffer) = match buffer.split_at_mut_checked(time_code_field_length) {
            Some(buffers) => buffers,
            None => return Err(PacketSecondaryHeaderError::InvalidLength),
        };

        let time_code_field = if time_code_field_length != 0 {
            match TimeCodeFieldMut::new(time_code_field_buffer) {
                Ok(time_code_field) => Some(time_code_field),
                Err(time_code_field_error) => return Err(PacketSecondaryHeaderError::TimeCodeFieldError(time_code_field_error)),
            }
        } else {
            None
        };

        let ancillary_data_field = if ancillary_data_field_length != 0 {
            match AncillaryDataFieldMut::new(ancillary_data_field_buffer) {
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
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::packet_secondary_header_mut::PacketSecondaryHeaderMut;
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::packet_secondary_header_mut::PacketSecondaryHeaderError;

    #[test]
    fn writes_time_code_field_and_ancillary_data_field_in_place() {
        let mut buffer = [0x00, 0x00, 0x00];
        let packet_secondary_header = match PacketSecondaryHeaderMut::new(&mut buffer, 2, 1) {
            Ok(packet_secondary_header) => packet_secondary_header,
            Err(packet_secondary_header_error) => panic!("invalid secondary header: {:?}", packet_secondary_header_error),
        };

        match packet_secondary_header.time_code_field {
            Some(time_code_field) => time_code_field.buffer.copy_from_slice(&[0x11, 0x22]),
            None => panic!("missing time code field"),
        }

        match packet_secondary_header.ancillary_data_field {
            Some(ancillary_data_field) => ancillary_data_field.buffer.copy_from_slice(&[0x33]),
            None => panic!("missing ancillary data field"),
        }

        assert_eq!(buffer, [0x11, 0x22, 0x33]);
    }

    #[test]
    fn rejects_invalid_lengths() {
        let mut buffer = [0x11, 0x22, 0x33];

        assert_eq!(PacketSecondaryHeaderMut::new(&mut buffer, 0, 0).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeaderMut::new(&mut buffer, 2, 0).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeaderMut::new(&mut buffer, usize::MAX, 1).err(), Some(PacketSecondaryHeaderError::InvalidLength));
    }
}
