pub mod meta_ams_protocol_data_unit_header;
pub mod supplementary_data;

pub mod meta_ams_protocol_data_unit;
pub mod meta_ams_protocol_data_unit_mut;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitHeaderError;

/// CCSDS 735.1-B-1 - 4.1 General
pub const CHECKSUM_LENGTH: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaAmsProtocolDataUnitError {
    InvalidLength,
    LengthMismatch,
    ChecksumMismatch,
    MetaAmsProtocolDataUnitHeaderError(MetaAmsProtocolDataUnitHeaderError),
}
