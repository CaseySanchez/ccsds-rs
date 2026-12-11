pub mod bitstream_protocol_data_unit_header;
pub mod bitstream_protocol_data_unit;
pub mod bitstream_protocol_data_unit_mut;

use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BitstreamProtocolDataUnitHeaderError;

/// CCSDS 732.0-B-5 - 4.1.4.3.4 B_PDU Bitstream Data Zone
pub const BITSTREAM_DATA_ZONE_LENGTH_MAXIMUM: usize = 2047;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitstreamProtocolDataUnitError {
    InvalidLength,
    BitstreamProtocolDataUnitHeaderError(BitstreamProtocolDataUnitHeaderError),
}
