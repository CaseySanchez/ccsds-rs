pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::PacketSecondaryHeaderError;

pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::TimeCodeFieldError;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::time_code_field::TimeCodeField;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::time_code_field_mut::TimeCodeFieldMut;

pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::AncillaryDataFieldError;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::ancillary_data_field::AncillaryDataField;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::ancillary_data_field::ancillary_data_field_mut::AncillaryDataFieldMut;

/// CCSDS 133.0-B-2 - 4.1.4.2 Packet Secondary Header
pub struct PacketSecondaryHeaderMut<'a> {
    buffer: &'a mut [u8],
    time_code_field_length: usize,
    ancillary_data_field_length: usize,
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

        Ok(Self {
            buffer,
            time_code_field_length,
            ancillary_data_field_length,
        })
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2 Packet Secondary Header
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2 Packet Secondary Header
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
    pub fn time_code_field(&self) -> Option<TimeCodeField<'_>> {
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

    /// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
    pub fn time_code_field_mut(&mut self) -> Option<TimeCodeFieldMut<'_>> {
        if self.time_code_field_length == 0 {
            return None;
        }

        let time_code_field_start = 0usize;
        let time_code_field_end = time_code_field_start + self.time_code_field_length;

        match TimeCodeFieldMut::new(&mut self.buffer[time_code_field_start..time_code_field_end]) {
            Ok(time_code_field) => Some(time_code_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
    pub fn ancillary_data_field(&self) -> Option<AncillaryDataField<'_>> {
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

    /// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
    pub fn ancillary_data_field_mut(&mut self) -> Option<AncillaryDataFieldMut<'_>> {
        if self.ancillary_data_field_length == 0 {
            return None;
        }

        let time_code_field_start = 0usize;
        let time_code_field_end = time_code_field_start + self.time_code_field_length;

        let ancillary_data_field_start = time_code_field_end;
        let ancillary_data_field_end = ancillary_data_field_start + self.ancillary_data_field_length;

        match AncillaryDataFieldMut::new(&mut self.buffer[ancillary_data_field_start..ancillary_data_field_end]) {
            Ok(ancillary_data_field) => Some(ancillary_data_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
    pub fn into_time_code_field_mut(self) -> Option<TimeCodeFieldMut<'a>> {
        if self.time_code_field_length == 0 {
            return None;
        }

        let time_code_field_start = 0usize;
        let time_code_field_end = time_code_field_start + self.time_code_field_length;

        let buffer = self.buffer;

        match TimeCodeFieldMut::new(&mut buffer[time_code_field_start..time_code_field_end]) {
            Ok(time_code_field) => Some(time_code_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.3 Ancillary Data Field
    pub fn into_ancillary_data_field_mut(self) -> Option<AncillaryDataFieldMut<'a>> {
        if self.ancillary_data_field_length == 0 {
            return None;
        }

        let time_code_field_start = 0usize;
        let time_code_field_end = time_code_field_start + self.time_code_field_length;

        let ancillary_data_field_start = time_code_field_end;
        let ancillary_data_field_end = ancillary_data_field_start + self.ancillary_data_field_length;

        let buffer = self.buffer;

        match AncillaryDataFieldMut::new(&mut buffer[ancillary_data_field_start..ancillary_data_field_end]) {
            Ok(ancillary_data_field) => Some(ancillary_data_field),
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::packet_secondary_header_mut::PacketSecondaryHeaderError;
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::packet_secondary_header_mut::PacketSecondaryHeaderMut;

    #[test]
    fn writes_time_code_field_and_ancillary_data_field_in_place() {
        let mut buffer = [0x00, 0x00, 0x00];

        let mut packet_secondary_header = match PacketSecondaryHeaderMut::new(&mut buffer, 2, 1) {
            Ok(packet_secondary_header) => packet_secondary_header,
            Err(packet_secondary_header_error) => panic!("invalid secondary header: {:?}", packet_secondary_header_error),
        };

        match packet_secondary_header.time_code_field_mut() {
            Some(mut time_code_field) => time_code_field.buffer_mut().copy_from_slice(&[0x11, 0x22]),
            None => panic!("missing time code field"),
        }

        match packet_secondary_header.ancillary_data_field_mut() {
            Some(mut ancillary_data_field) => ancillary_data_field.buffer_mut().copy_from_slice(&[0x33]),
            None => panic!("missing ancillary data field"),
        }

        assert_eq!(buffer, [0x11, 0x22, 0x33]);
    }

    #[test]
    fn rejects_invalid_lengths() {
        let mut buffer = [0x11, 0x22, 0x33];

        assert_eq!(PacketSecondaryHeaderMut::new(&mut buffer, 0, 0).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeaderMut::new(&mut buffer, 2, 0).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeaderMut::new(&mut buffer, 0, 2).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeaderMut::new(&mut buffer, 2, 2).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeaderMut::new(&mut buffer, usize::MAX, 1).err(), Some(PacketSecondaryHeaderError::InvalidLength));
        assert_eq!(PacketSecondaryHeaderMut::new(&mut buffer, 1, usize::MAX).err(), Some(PacketSecondaryHeaderError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0x11, 0x22, 0x33];

        let mut packet_secondary_header = match PacketSecondaryHeaderMut::new(&mut buffer, 2, 1) {
            Ok(packet_secondary_header) => packet_secondary_header,
            Err(packet_secondary_header_error) => panic!("invalid packet secondary header: {:?}", packet_secondary_header_error),
        };

        assert_eq!(packet_secondary_header.buffer(), &[0x11, 0x22, 0x33]);

        packet_secondary_header.buffer_mut().copy_from_slice(&[0x44, 0x55, 0x66]);

        assert_eq!(packet_secondary_header.buffer(), &[0x44, 0x55, 0x66]);
        assert_eq!(buffer, [0x44, 0x55, 0x66]);
    }

    #[test]
    fn reads_time_code_field_followed_by_ancillary_data_field() {
        let mut buffer = [0x11, 0x22, 0x33];

        let packet_secondary_header = match PacketSecondaryHeaderMut::new(&mut buffer, 2, 1) {
            Ok(packet_secondary_header) => packet_secondary_header,
            Err(packet_secondary_header_error) => panic!("invalid packet secondary header: {:?}", packet_secondary_header_error),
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
    fn omits_ancillary_data_field_without_length() {
        let mut buffer = [0x11, 0x22];

        let mut packet_secondary_header = match PacketSecondaryHeaderMut::new(&mut buffer, 2, 0) {
            Ok(packet_secondary_header) => packet_secondary_header,
            Err(packet_secondary_header_error) => panic!("invalid packet secondary header: {:?}", packet_secondary_header_error),
        };

        match packet_secondary_header.time_code_field() {
            Some(time_code_field) => assert_eq!(time_code_field.buffer(), &[0x11, 0x22]),
            None => panic!("missing time code field"),
        }

        assert!(packet_secondary_header.ancillary_data_field().is_none());
        assert!(packet_secondary_header.time_code_field_mut().is_some());
        assert!(packet_secondary_header.ancillary_data_field_mut().is_none());
    }

    #[test]
    fn omits_time_code_field_without_length() {
        let mut buffer = [0x33, 0x44];

        let mut packet_secondary_header = match PacketSecondaryHeaderMut::new(&mut buffer, 0, 2) {
            Ok(packet_secondary_header) => packet_secondary_header,
            Err(packet_secondary_header_error) => panic!("invalid packet secondary header: {:?}", packet_secondary_header_error),
        };

        match packet_secondary_header.ancillary_data_field() {
            Some(ancillary_data_field) => assert_eq!(ancillary_data_field.buffer(), &[0x33, 0x44]),
            None => panic!("missing ancillary data field"),
        }

        assert!(packet_secondary_header.time_code_field().is_none());
        assert!(packet_secondary_header.time_code_field_mut().is_none());
        assert!(packet_secondary_header.ancillary_data_field_mut().is_some());
    }

    fn packet_secondary_header_mut(buffer: &mut [u8], time_code_field_length: usize, ancillary_data_field_length: usize) -> PacketSecondaryHeaderMut<'_> {
        match PacketSecondaryHeaderMut::new(buffer, time_code_field_length, ancillary_data_field_length) {
            Ok(packet_secondary_header) => packet_secondary_header,
            Err(packet_secondary_header_error) => panic!("invalid packet secondary header: {:?}", packet_secondary_header_error),
        }
    }

    #[test]
    fn into_time_code_field_mut_outlives_packet_secondary_header() {
        let mut buffer = [0x00, 0x00, 0x00];

        match packet_secondary_header_mut(&mut buffer, 2, 1).into_time_code_field_mut() {
            Some(mut time_code_field) => time_code_field.buffer_mut().copy_from_slice(&[0x11, 0x22]),
            None => panic!("missing time code field"),
        }

        assert!(packet_secondary_header_mut(&mut buffer, 0, 3).into_time_code_field_mut().is_none());
        assert_eq!(buffer, [0x11, 0x22, 0x00]);
    }

    #[test]
    fn into_ancillary_data_field_mut_outlives_packet_secondary_header() {
        let mut buffer = [0x00, 0x00, 0x00];

        match packet_secondary_header_mut(&mut buffer, 2, 1).into_ancillary_data_field_mut() {
            Some(mut ancillary_data_field) => ancillary_data_field.buffer_mut().copy_from_slice(&[0x33]),
            None => panic!("missing ancillary data field"),
        }

        assert!(packet_secondary_header_mut(&mut buffer, 3, 0).into_ancillary_data_field_mut().is_none());
        assert_eq!(buffer, [0x00, 0x00, 0x33]);
    }
}
