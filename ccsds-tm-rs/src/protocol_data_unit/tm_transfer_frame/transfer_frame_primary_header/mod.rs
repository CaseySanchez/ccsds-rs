pub mod master_channel_identifier;
pub mod transfer_frame_data_field_status;
pub mod transfer_frame_primary_header;
pub mod transfer_frame_primary_header_mut;

use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::MasterChannelIdentifierError;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameDataFieldStatusError;

/// CCSDS 132.0-B-3 - 4.1.2.1 General
pub const TRANSFER_FRAME_PRIMARY_HEADER_LENGTH: usize = 6;

/// CCSDS 132.0-B-3 - 4.1.2.3 Virtual Channel Identifier
pub const VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM: u8 = 0b111;

/// CCSDS 132.0-B-3 - 4.1.2.4 Operational Control Field Flag
pub const OPERATIONAL_CONTROL_FIELD_FLAG_ABSENT: u8 = 0b0;

/// CCSDS 132.0-B-3 - 4.1.2.4 Operational Control Field Flag
pub const OPERATIONAL_CONTROL_FIELD_FLAG_PRESENT: u8 = 0b1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFramePrimaryHeaderError {
    InvalidLength,
    InvalidVirtualChannelIdentifier,
    MasterChannelIdentifierError(MasterChannelIdentifierError),
    TransferFrameDataFieldStatusError(TransferFrameDataFieldStatusError),
}

/// CCSDS 132.0-B-3 - 4.1.2.4 Operational Control Field Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationalControlFieldFlag {
    Absent,
    Present,
}

impl TryFrom<u8> for OperationalControlFieldFlag {
    type Error = u8;

    /// CCSDS 132.0-B-3 - 4.1.2.4 Operational Control Field Flag
    fn try_from(operational_control_field_flag: u8) -> Result<Self, Self::Error> {
        match operational_control_field_flag {
            OPERATIONAL_CONTROL_FIELD_FLAG_ABSENT => Ok(OperationalControlFieldFlag::Absent),
            OPERATIONAL_CONTROL_FIELD_FLAG_PRESENT => Ok(OperationalControlFieldFlag::Present),
            _ => Err(operational_control_field_flag),
        }
    }
}

impl From<OperationalControlFieldFlag> for u8 {
    /// CCSDS 132.0-B-3 - 4.1.2.4 Operational Control Field Flag
    fn from(operational_control_field_flag: OperationalControlFieldFlag) -> u8 {
        match operational_control_field_flag {
            OperationalControlFieldFlag::Absent => OPERATIONAL_CONTROL_FIELD_FLAG_ABSENT,
            OperationalControlFieldFlag::Present => OPERATIONAL_CONTROL_FIELD_FLAG_PRESENT,
        }
    }
}
