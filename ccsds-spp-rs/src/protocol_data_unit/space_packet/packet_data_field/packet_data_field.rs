pub use crate::protocol_data_unit::space_packet::packet_data_field::PacketDataFieldError;

pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::packet_secondary_header::PacketSecondaryHeader;

pub use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::user_data_field::UserDataField;

use crate::protocol_data_unit::space_packet::packet_data_field::PACKET_DATA_FIELD_MAXIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::packet_data_field::PACKET_DATA_FIELD_MINIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::PacketSecondaryHeaderError;
use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::UserDataFieldError;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;

/// CCSDS 133.0-B-2 - 4.1.4 Packet Data Field
pub struct PacketDataField<'a> {
    buffer: &'a [u8],
}

impl<'a> PacketDataField<'a> {
    /// CCSDS 133.0-B-2 - 4.1.4.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, PacketDataFieldError> {
        if buffer.len() < PACKET_DATA_FIELD_MINIMUM_LENGTH || buffer.len() > PACKET_DATA_FIELD_MAXIMUM_LENGTH {
            return Err(PacketDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.4 Packet Data Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2 Packet Secondary Header
    pub fn packet_secondary_header(&self, secondary_header_flag: SecondaryHeaderFlag, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Option<PacketSecondaryHeader<'a>>, PacketDataFieldError> {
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

    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn user_data_field(&self, secondary_header_flag: SecondaryHeaderFlag, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Option<UserDataField<'a>>, PacketDataFieldError> {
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

    /// CCSDS 133.0-B-2 - 4.1.4.2 Packet Secondary Header
    pub fn into_packet_secondary_header(self, secondary_header_flag: SecondaryHeaderFlag, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Option<PacketSecondaryHeader<'a>>, PacketDataFieldError> {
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

    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn into_user_data_field(self, secondary_header_flag: SecondaryHeaderFlag, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Option<UserDataField<'a>>, PacketDataFieldError> {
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
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_data_field::PacketDataFieldError;
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_data_field::PacketDataField;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;

    fn packet_data_field(buffer: &[u8]) -> PacketDataField<'_> {
        match PacketDataField::new(buffer) {
            Ok(packet_data_field) => packet_data_field,
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }
    }

    #[test]
    fn user_data_field_fills_packet_data_field_without_packet_secondary_header() {
        let buffer = [0xDE, 0xAD, 0xBE, 0xEF];
        let packet_data_field = packet_data_field(&buffer);

        assert!(matches!(packet_data_field.packet_secondary_header(SecondaryHeaderFlag::Absent, 0, 0), Ok(None)));

        match packet_data_field.user_data_field(SecondaryHeaderFlag::Absent, 0, 0) {
            Ok(Some(user_data_field)) => assert_eq!(user_data_field.buffer(), &[0xDE, 0xAD, 0xBE, 0xEF]),
            Ok(None) => panic!("missing user data field"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }
    }

    #[test]
    fn secondary_header_flag_determines_presence_of_packet_secondary_header() {
        let buffer = [0xDE, 0xAD, 0xBE, 0xEF];
        let packet_data_field = packet_data_field(&buffer);

        assert!(matches!(packet_data_field.packet_secondary_header(SecondaryHeaderFlag::Absent, 2, 1), Ok(None)));

        match packet_data_field.user_data_field(SecondaryHeaderFlag::Absent, 2, 1) {
            Ok(Some(user_data_field)) => assert_eq!(user_data_field.buffer(), &[0xDE, 0xAD, 0xBE, 0xEF]),
            Ok(None) => panic!("missing user data field"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }
    }

    #[test]
    fn splits_packet_secondary_header_and_user_data_field() {
        let buffer = [0x11, 0x22, 0x33, 0xAA, 0xBB, 0xCC];
        let packet_data_field = packet_data_field(&buffer);

        match packet_data_field.packet_secondary_header(SecondaryHeaderFlag::Present, 2, 1) {
            Ok(Some(packet_secondary_header)) => {
                match packet_secondary_header.time_code_field() {
                    Some(time_code_field) => assert_eq!(time_code_field.buffer(), &[0x11, 0x22]),
                    None => panic!("missing time code field"),
                }

                match packet_secondary_header.ancillary_data_field() {
                    Some(ancillary_data_field) => assert_eq!(ancillary_data_field.buffer(), &[0x33]),
                    None => panic!("missing ancillary data field"),
                }
            },
            Ok(None) => panic!("missing packet secondary header"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }

        match packet_data_field.user_data_field(SecondaryHeaderFlag::Present, 2, 1) {
            Ok(Some(user_data_field)) => assert_eq!(user_data_field.buffer(), &[0xAA, 0xBB, 0xCC]),
            Ok(None) => panic!("missing user data field"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }
    }

    #[test]
    fn omits_user_data_field_when_packet_secondary_header_fills_packet_data_field() {
        let buffer = [0x11, 0x22, 0x33, 0x44];
        let packet_data_field = packet_data_field(&buffer);

        assert!(matches!(packet_data_field.packet_secondary_header(SecondaryHeaderFlag::Present, 4, 0), Ok(Some(_))));
        assert!(matches!(packet_data_field.user_data_field(SecondaryHeaderFlag::Present, 4, 0), Ok(None)));
    }

    #[test]
    fn rejects_invalid_lengths() {
        let empty: [u8; 0] = [];
        let oversized = [0u8; 65537];
        let buffer = [0x11, 0x22];
        let packet_data_field = packet_data_field(&buffer);

        assert_eq!(PacketDataField::new(&empty).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(PacketDataField::new(&oversized).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(packet_data_field.packet_secondary_header(SecondaryHeaderFlag::Present, 2, 1).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(packet_data_field.user_data_field(SecondaryHeaderFlag::Present, 2, 1).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(packet_data_field.user_data_field(SecondaryHeaderFlag::Present, usize::MAX, 1).err(), Some(PacketDataFieldError::InvalidLength));
    }

    #[test]
    fn rejects_present_packet_secondary_header_without_length() {
        let buffer = [0x11, 0x22];
        let packet_data_field = packet_data_field(&buffer);

        assert_eq!(packet_data_field.packet_secondary_header(SecondaryHeaderFlag::Present, 0, 0).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(packet_data_field.user_data_field(SecondaryHeaderFlag::Present, 0, 0).err(), Some(PacketDataFieldError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0x11, 0x22, 0xAA];

        let octets = match PacketDataField::new(&buffer) {
            Ok(packet_data_field) => packet_data_field.buffer(),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        };

        assert_eq!(octets, &[0x11, 0x22, 0xAA]);
    }

    #[test]
    fn into_subfields_outlive_packet_data_field() {
        let buffer = [0x11, 0x22, 0x33, 0xAA, 0xBB, 0xCC];

        let packet_secondary_header = packet_data_field(&buffer).into_packet_secondary_header(SecondaryHeaderFlag::Present, 2, 1);
        let user_data_field = packet_data_field(&buffer).into_user_data_field(SecondaryHeaderFlag::Present, 2, 1);

        match packet_secondary_header {
            Ok(Some(packet_secondary_header)) => assert_eq!(packet_secondary_header.buffer(), &[0x11, 0x22, 0x33]),
            Ok(None) => panic!("missing packet secondary header"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }

        match user_data_field {
            Ok(Some(user_data_field)) => assert_eq!(user_data_field.buffer(), &[0xAA, 0xBB, 0xCC]),
            Ok(None) => panic!("missing user data field"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }

        match packet_data_field(&buffer).into_user_data_field(SecondaryHeaderFlag::Absent, 2, 1) {
            Ok(Some(user_data_field)) => assert_eq!(user_data_field.buffer(), &[0x11, 0x22, 0x33, 0xAA, 0xBB, 0xCC]),
            Ok(None) => panic!("missing user data field"),
            Err(packet_data_field_error) => panic!("invalid packet data field: {:?}", packet_data_field_error),
        }

        assert!(matches!(packet_data_field(&buffer).into_packet_secondary_header(SecondaryHeaderFlag::Absent, 2, 1), Ok(None)));
        assert!(matches!(packet_data_field(&buffer).into_user_data_field(SecondaryHeaderFlag::Present, 4, 2), Ok(None)));
        assert_eq!(packet_data_field(&buffer).into_packet_secondary_header(SecondaryHeaderFlag::Present, 0, 0).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(packet_data_field(&buffer).into_user_data_field(SecondaryHeaderFlag::Present, 0, 0).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(packet_data_field(&buffer).into_packet_secondary_header(SecondaryHeaderFlag::Present, 6, 1).err(), Some(PacketDataFieldError::InvalidLength));
        assert_eq!(packet_data_field(&buffer).into_user_data_field(SecondaryHeaderFlag::Present, 6, 1).err(), Some(PacketDataFieldError::InvalidLength));
    }
}
