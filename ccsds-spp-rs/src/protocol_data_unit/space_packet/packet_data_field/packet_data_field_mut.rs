pub use crate::protocol_data_unit::space_packet::packet_data_field::PacketDataFieldError;

pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::packet_secondary_header::PacketSecondaryHeader;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::packet_secondary_header_mut::PacketSecondaryHeaderMut;

pub use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::user_data_field::UserDataField;
pub use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::user_data_field_mut::UserDataFieldMut;

use crate::protocol_data_unit::space_packet::packet_data_field::PACKET_DATA_FIELD_MAXIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::packet_data_field::PACKET_DATA_FIELD_MINIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::PacketSecondaryHeaderError;
use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::UserDataFieldError;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;

/// CCSDS 133.0-B-2 - 4.1.4 Packet Data Field
pub struct PacketDataFieldMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> PacketDataFieldMut<'a> {
    /// CCSDS 133.0-B-2 - 4.1.4.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, PacketDataFieldError> {
        if buffer.len() < PACKET_DATA_FIELD_MINIMUM_LENGTH || buffer.len() > PACKET_DATA_FIELD_MAXIMUM_LENGTH {
            return Err(PacketDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.4 Packet Data Field
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4 Packet Data Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2 Packet Secondary Header
    pub fn packet_secondary_header(&self, secondary_header_flag: SecondaryHeaderFlag, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Option<PacketSecondaryHeader<'_>>, PacketDataFieldError> {
        let (packet_secondary_header_length, _) = match self.packet_data_field_layout(secondary_header_flag, time_code_field_length, ancillary_data_field_length) {
            Ok(packet_data_field_layout) => packet_data_field_layout,
            Err(packet_data_field_error) => return Err(packet_data_field_error),
        };

        if packet_secondary_header_length == 0 {
            return Ok(None);
        }

        let packet_secondary_header_start = 0usize;
        let packet_secondary_header_end = packet_secondary_header_start + packet_secondary_header_length;

        match PacketSecondaryHeader::new(&self.buffer[packet_secondary_header_start..packet_secondary_header_end], time_code_field_length, ancillary_data_field_length) {
            Ok(packet_secondary_header) => Ok(Some(packet_secondary_header)),
            Err(PacketSecondaryHeaderError::InvalidLength) => Err(PacketDataFieldError::InvalidLength),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2 Packet Secondary Header
    pub fn packet_secondary_header_mut(&mut self, secondary_header_flag: SecondaryHeaderFlag, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Option<PacketSecondaryHeaderMut<'_>>, PacketDataFieldError> {
        let (packet_secondary_header_length, _) = match self.packet_data_field_layout(secondary_header_flag, time_code_field_length, ancillary_data_field_length) {
            Ok(packet_data_field_layout) => packet_data_field_layout,
            Err(packet_data_field_error) => return Err(packet_data_field_error),
        };

        if packet_secondary_header_length == 0 {
            return Ok(None);
        }

        let packet_secondary_header_start = 0usize;
        let packet_secondary_header_end = packet_secondary_header_start + packet_secondary_header_length;

        match PacketSecondaryHeaderMut::new(&mut self.buffer[packet_secondary_header_start..packet_secondary_header_end], time_code_field_length, ancillary_data_field_length) {
            Ok(packet_secondary_header) => Ok(Some(packet_secondary_header)),
            Err(PacketSecondaryHeaderError::InvalidLength) => Err(PacketDataFieldError::InvalidLength),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn user_data_field(&self, secondary_header_flag: SecondaryHeaderFlag, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Option<UserDataField<'_>>, PacketDataFieldError> {
        let (packet_secondary_header_length, user_data_field_length) = match self.packet_data_field_layout(secondary_header_flag, time_code_field_length, ancillary_data_field_length) {
            Ok(packet_data_field_layout) => packet_data_field_layout,
            Err(packet_data_field_error) => return Err(packet_data_field_error),
        };

        if user_data_field_length == 0 {
            return Ok(None);
        }

        let user_data_field_start = packet_secondary_header_length;
        let user_data_field_end = user_data_field_start + user_data_field_length;

        match UserDataField::new(&self.buffer[user_data_field_start..user_data_field_end]) {
            Ok(user_data_field) => Ok(Some(user_data_field)),
            Err(UserDataFieldError::InvalidLength) => Err(PacketDataFieldError::InvalidLength),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn user_data_field_mut(&mut self, secondary_header_flag: SecondaryHeaderFlag, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Option<UserDataFieldMut<'_>>, PacketDataFieldError> {
        let (packet_secondary_header_length, user_data_field_length) = match self.packet_data_field_layout(secondary_header_flag, time_code_field_length, ancillary_data_field_length) {
            Ok(packet_data_field_layout) => packet_data_field_layout,
            Err(packet_data_field_error) => return Err(packet_data_field_error),
        };

        if user_data_field_length == 0 {
            return Ok(None);
        }

        let user_data_field_start = packet_secondary_header_length;
        let user_data_field_end = user_data_field_start + user_data_field_length;

        match UserDataFieldMut::new(&mut self.buffer[user_data_field_start..user_data_field_end]) {
            Ok(user_data_field) => Ok(Some(user_data_field)),
            Err(UserDataFieldError::InvalidLength) => Err(PacketDataFieldError::InvalidLength),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2 Packet Secondary Header
    pub fn into_packet_secondary_header_mut(self, secondary_header_flag: SecondaryHeaderFlag, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Option<PacketSecondaryHeaderMut<'a>>, PacketDataFieldError> {
        let (packet_secondary_header_length, _) = match self.packet_data_field_layout(secondary_header_flag, time_code_field_length, ancillary_data_field_length) {
            Ok(packet_data_field_layout) => packet_data_field_layout,
            Err(packet_data_field_error) => return Err(packet_data_field_error),
        };

        if packet_secondary_header_length == 0 {
            return Ok(None);
        }

        let packet_secondary_header_start = 0usize;
        let packet_secondary_header_end = packet_secondary_header_start + packet_secondary_header_length;

        let buffer = self.buffer;

        match PacketSecondaryHeaderMut::new(&mut buffer[packet_secondary_header_start..packet_secondary_header_end], time_code_field_length, ancillary_data_field_length) {
            Ok(packet_secondary_header) => Ok(Some(packet_secondary_header)),
            Err(PacketSecondaryHeaderError::InvalidLength) => Err(PacketDataFieldError::InvalidLength),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn into_user_data_field_mut(self, secondary_header_flag: SecondaryHeaderFlag, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Option<UserDataFieldMut<'a>>, PacketDataFieldError> {
        let (packet_secondary_header_length, user_data_field_length) = match self.packet_data_field_layout(secondary_header_flag, time_code_field_length, ancillary_data_field_length) {
            Ok(packet_data_field_layout) => packet_data_field_layout,
            Err(packet_data_field_error) => return Err(packet_data_field_error),
        };

        if user_data_field_length == 0 {
            return Ok(None);
        }

        let user_data_field_start = packet_secondary_header_length;
        let user_data_field_end = user_data_field_start + user_data_field_length;

        let buffer = self.buffer;

        match UserDataFieldMut::new(&mut buffer[user_data_field_start..user_data_field_end]) {
            Ok(user_data_field) => Ok(Some(user_data_field)),
            Err(UserDataFieldError::InvalidLength) => Err(PacketDataFieldError::InvalidLength),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4.1 General
    fn packet_data_field_layout(&self, secondary_header_flag: SecondaryHeaderFlag, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<(usize, usize), PacketDataFieldError> {
        let packet_secondary_header_length = match secondary_header_flag {
            SecondaryHeaderFlag::Present => match time_code_field_length.checked_add(ancillary_data_field_length) {
                Some(0) | None => return Err(PacketDataFieldError::InvalidLength),
                Some(packet_secondary_header_length) => packet_secondary_header_length,
            },
            SecondaryHeaderFlag::Absent => 0usize,
        };

        match self.buffer.len().checked_sub(packet_secondary_header_length) {
            Some(user_data_field_length) => Ok((packet_secondary_header_length, user_data_field_length)),
            None => Err(PacketDataFieldError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_data_field::PacketDataFieldError;
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_data_field_mut::PacketDataFieldMut;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;

    fn packet_data_field_mut(buffer: &mut [u8]) -> PacketDataFieldMut<'_> {
        match PacketDataFieldMut::new(buffer) {
            Ok(packet_data_field) => packet_data_field,
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }
    }

    #[test]
    fn writes_each_component_in_place() {
        let mut buffer = [0x00; 6];
        let mut packet_data_field = packet_data_field_mut(&mut buffer);

        match packet_data_field.packet_secondary_header_mut(SecondaryHeaderFlag::Present, 2, 1) {
            Ok(Some(mut packet_secondary_header)) => {
                match packet_secondary_header.time_code_field_mut() {
                    Some(mut time_code_field) => time_code_field.buffer_mut().copy_from_slice(&[0x11, 0x22]),
                    None => panic!("missing time code field"),
                }

                match packet_secondary_header.ancillary_data_field_mut() {
                    Some(mut ancillary_data_field) => ancillary_data_field.buffer_mut().copy_from_slice(&[0x33]),
                    None => panic!("missing ancillary data field"),
                }
            },
            Ok(None) => panic!("missing packet secondary header"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }

        match packet_data_field.user_data_field_mut(SecondaryHeaderFlag::Present, 2, 1) {
            Ok(Some(mut user_data_field)) => user_data_field.buffer_mut().copy_from_slice(&[0xAA, 0xBB, 0xCC]),
            Ok(None) => panic!("missing user data field"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }

        match packet_data_field.packet_secondary_header(SecondaryHeaderFlag::Present, 2, 1) {
            Ok(Some(packet_secondary_header)) => assert_eq!(packet_secondary_header.buffer(), &[0x11, 0x22, 0x33]),
            Ok(None) => panic!("missing packet secondary header"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }

        match packet_data_field.user_data_field(SecondaryHeaderFlag::Present, 2, 1) {
            Ok(Some(user_data_field)) => assert_eq!(user_data_field.buffer(), &[0xAA, 0xBB, 0xCC]),
            Ok(None) => panic!("missing user data field"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }

        assert_eq!(buffer, [0x11, 0x22, 0x33, 0xAA, 0xBB, 0xCC]);
    }

    #[test]
    fn secondary_header_flag_determines_presence_of_packet_secondary_header() {
        let mut buffer = [0xDE, 0xAD, 0xBE, 0xEF];
        let mut packet_data_field = packet_data_field_mut(&mut buffer);

        assert!(matches!(packet_data_field.packet_secondary_header_mut(SecondaryHeaderFlag::Absent, 2, 1), Ok(None)));

        match packet_data_field.user_data_field_mut(SecondaryHeaderFlag::Absent, 2, 1) {
            Ok(Some(user_data_field)) => assert_eq!(user_data_field.buffer(), &[0xDE, 0xAD, 0xBE, 0xEF]),
            Ok(None) => panic!("missing user data field"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }
    }

    #[test]
    fn omits_user_data_field_when_packet_secondary_header_fills_packet_data_field() {
        let mut buffer = [0x11, 0x22, 0x33, 0x44];
        let mut packet_data_field = packet_data_field_mut(&mut buffer);

        assert!(matches!(packet_data_field.packet_secondary_header_mut(SecondaryHeaderFlag::Present, 4, 0), Ok(Some(_))));
        assert!(matches!(packet_data_field.user_data_field_mut(SecondaryHeaderFlag::Present, 4, 0), Ok(None)));
    }

    #[test]
    fn rejects_invalid_lengths() {
        let mut empty: [u8; 0] = [];
        let mut oversized = [0u8; 65537];
        let mut buffer = [0x11, 0x22];

        assert_eq!(PacketDataFieldMut::new(&mut empty).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(PacketDataFieldMut::new(&mut oversized).err(), Some(PacketDataFieldError::InvalidLength));

        let mut packet_data_field = packet_data_field_mut(&mut buffer);

        assert_eq!(packet_data_field.packet_secondary_header_mut(SecondaryHeaderFlag::Present, 2, 1).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(packet_data_field.user_data_field_mut(SecondaryHeaderFlag::Present, 2, 1).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(packet_data_field.user_data_field_mut(SecondaryHeaderFlag::Present, usize::MAX, 1).err(), Some(PacketDataFieldError::InvalidLength));
    }

    #[test]
    fn rejects_present_packet_secondary_header_without_length() {
        let mut buffer = [0x11, 0x22];
        let mut packet_data_field = packet_data_field_mut(&mut buffer);

        assert_eq!(packet_data_field.packet_secondary_header_mut(SecondaryHeaderFlag::Present, 0, 0).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(packet_data_field.user_data_field_mut(SecondaryHeaderFlag::Present, 0, 0).err(), Some(PacketDataFieldError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0x11, 0x22, 0xAA];

        let mut packet_data_field = match PacketDataFieldMut::new(&mut buffer) {
            Ok(packet_data_field) => packet_data_field,
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        };

        assert_eq!(packet_data_field.buffer(), &[0x11, 0x22, 0xAA]);

        packet_data_field.buffer_mut().copy_from_slice(&[0x33, 0x44, 0xBB]);

        assert_eq!(packet_data_field.buffer(), &[0x33, 0x44, 0xBB]);
        assert_eq!(buffer, [0x33, 0x44, 0xBB]);
    }

    #[test]
    fn into_subfields_outlive_packet_data_field_mut() {
        let mut buffer = [0x00; 6];

        match packet_data_field_mut(&mut buffer).into_packet_secondary_header_mut(SecondaryHeaderFlag::Present, 2, 1) {
            Ok(Some(mut packet_secondary_header)) => packet_secondary_header.buffer_mut().copy_from_slice(&[0x11, 0x22, 0x33]),
            Ok(None) => panic!("missing packet secondary header"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }

        assert!(matches!(packet_data_field_mut(&mut buffer).into_packet_secondary_header_mut(SecondaryHeaderFlag::Absent, 2, 1), Ok(None)));
        assert_eq!(packet_data_field_mut(&mut buffer).into_packet_secondary_header_mut(SecondaryHeaderFlag::Present, 0, 0).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(packet_data_field_mut(&mut buffer).into_packet_secondary_header_mut(SecondaryHeaderFlag::Present, 6, 1).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(buffer, [0x11, 0x22, 0x33, 0x00, 0x00, 0x00]);

        match packet_data_field_mut(&mut buffer).into_user_data_field_mut(SecondaryHeaderFlag::Present, 2, 1) {
            Ok(Some(mut user_data_field)) => user_data_field.buffer_mut().copy_from_slice(&[0xAA, 0xBB, 0xCC]),
            Ok(None) => panic!("missing user data field"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }

        assert!(matches!(packet_data_field_mut(&mut buffer).into_user_data_field_mut(SecondaryHeaderFlag::Present, 4, 2), Ok(None)));
        assert_eq!(packet_data_field_mut(&mut buffer).into_user_data_field_mut(SecondaryHeaderFlag::Present, 0, 0).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(packet_data_field_mut(&mut buffer).into_user_data_field_mut(SecondaryHeaderFlag::Present, 6, 1).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(buffer, [0x11, 0x22, 0x33, 0xAA, 0xBB, 0xCC]);

        match packet_data_field_mut(&mut buffer).into_user_data_field_mut(SecondaryHeaderFlag::Absent, 2, 1) {
            Ok(Some(user_data_field)) => assert_eq!(user_data_field.buffer(), &[0x11, 0x22, 0x33, 0xAA, 0xBB, 0xCC]),
            Ok(None) => panic!("missing user data field"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }
    }
}
