pub mod packet_secondary_header;
pub mod user_data_field;

pub mod packet_data_field;
pub mod packet_data_field_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketDataFieldError {
    InvalidLength,
}

pub const PACKET_DATA_FIELD_MINIMUM_LENGTH: usize = 1;
pub const PACKET_DATA_FIELD_MAXIMUM_LENGTH: usize = 65536;
