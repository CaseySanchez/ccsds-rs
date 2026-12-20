pub mod packet_secondary_header;
pub mod packet_secondary_header_mut;

pub mod time_code_field;
pub mod ancillary_data_field;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketSecondaryHeaderError {
    InvalidLength,
}
