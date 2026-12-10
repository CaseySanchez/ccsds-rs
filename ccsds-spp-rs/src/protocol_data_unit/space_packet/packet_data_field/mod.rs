pub mod packet_secondary_header;
pub mod user_data_field;

pub mod packet_data_field;
pub mod packet_data_field_mut;

pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::PacketSecondaryHeaderError;
pub use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::UserDataFieldError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketDataFieldError {
    InvalidLength,
    PacketSecondaryHeaderError(PacketSecondaryHeaderError),
    UserDataFieldError(UserDataFieldError),
}

pub const PACKET_DATA_FIELD_MINIMUM_LENGTH: usize = 1;
pub const PACKET_DATA_FIELD_MAXIMUM_LENGTH: usize = 65536;
