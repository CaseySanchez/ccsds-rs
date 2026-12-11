pub mod bitstream_protocol_data_unit_header;
pub mod bitstream_protocol_data_unit_header_mut;

/// CCSDS 732.0-B-5 - 4.1.4.3.1 Overview
pub const BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH: usize = 2;

/// CCSDS 732.0-B-5 - 4.1.4.3.2 Reserved Spare
pub const RESERVED_SPARE_RESERVED: u8 = 0b00;

/// CCSDS 732.0-B-5 - 4.1.4.3.2 Reserved Spare
pub const RESERVED_SPARE_MAXIMUM: u8 = 0b11;

/// CCSDS 732.0-B-5 - 4.1.4.3.3 Bitstream Data Pointer
pub const BITSTREAM_DATA_POINTER_MAXIMUM: u16 = 0x3FFF;

/// CCSDS 732.0-B-5 - 4.1.4.3.3 Bitstream Data Pointer
pub const BITSTREAM_DATA_POINTER_NO_IDLE_DATA: u16 = 0x3FFF;

/// CCSDS 732.0-B-5 - 4.1.4.3.3 Bitstream Data Pointer
pub const BITSTREAM_DATA_POINTER_ONLY_IDLE_DATA: u16 = 0x3FFE;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitstreamProtocolDataUnitHeaderError {
    InvalidLength,
    InvalidReservedSpare,
    InvalidBitstreamDataPointer,
}
