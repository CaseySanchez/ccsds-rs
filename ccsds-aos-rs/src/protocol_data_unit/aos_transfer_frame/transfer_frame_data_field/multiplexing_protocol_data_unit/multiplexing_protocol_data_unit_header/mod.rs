pub mod multiplexing_protocol_data_unit_header;
pub mod multiplexing_protocol_data_unit_header_mut;

/// CCSDS 732.0-B-5 - 4.1.4.2.1 Overview
pub const MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH: usize = 2;

/// CCSDS 732.0-B-5 - 4.1.4.2.2 First Header Pointer
pub const FIRST_HEADER_POINTER_NO_PACKET_START: u16 = 0xFFFF;

/// CCSDS 732.0-B-5 - 4.1.4.2.2 First Header Pointer
pub const FIRST_HEADER_POINTER_ONLY_IDLE_DATA: u16 = 0xFFFE;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexingProtocolDataUnitHeaderError {
    InvalidLength,
}
