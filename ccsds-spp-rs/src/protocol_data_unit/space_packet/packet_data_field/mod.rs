pub mod packet_secondary_header;
pub mod user_data_field;

pub mod packet_data_field;
pub mod packet_data_field_mut;

pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::PacketSecondaryHeaderError;
pub use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::UserDataFieldError;

use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketDataFieldError {
    InvalidLength,
    PacketSecondaryHeaderError(PacketSecondaryHeaderError),
    UserDataFieldError(UserDataFieldError),
}

pub const PACKET_DATA_FIELD_MINIMUM_LENGTH: usize = 1;
pub const PACKET_DATA_FIELD_MAXIMUM_LENGTH: usize = 65536;

pub(crate) struct PacketDataFieldLayout {
    pub packet_secondary_header_length: usize,
    pub user_data_field_length: usize,
}

/// CCSDS 133.0-B-2 - 4.1.4.1 General
pub(crate) fn packet_data_field_layout(packet_data_field_length: usize, secondary_header_flag: SecondaryHeaderFlag, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<PacketDataFieldLayout, PacketDataFieldError> {
    if !(PACKET_DATA_FIELD_MINIMUM_LENGTH..=PACKET_DATA_FIELD_MAXIMUM_LENGTH).contains(&packet_data_field_length) {
        return Err(PacketDataFieldError::InvalidLength);
    }

    let packet_secondary_header_length = match secondary_header_flag {
        SecondaryHeaderFlag::Present => {
            match time_code_field_length.checked_add(ancillary_data_field_length) {
                Some(0) => return Err(PacketDataFieldError::PacketSecondaryHeaderError(PacketSecondaryHeaderError::InvalidLength)),
                Some(packet_secondary_header_length) => packet_secondary_header_length,
                None => return Err(PacketDataFieldError::InvalidLength),
            }
        },
        SecondaryHeaderFlag::Absent => 0usize,
    };

    let user_data_field_length = match packet_data_field_length.checked_sub(packet_secondary_header_length) {
        Some(user_data_field_length) => user_data_field_length,
        None => return Err(PacketDataFieldError::InvalidLength),
    };

    Ok(PacketDataFieldLayout {
        packet_secondary_header_length,
        user_data_field_length,
    })
}
