pub mod transfer_frame_data_field_status;
pub mod transfer_frame_data_field_status_mut;

/// CCSDS 132.0-B-3 - 4.1.2.7.1 General
pub const TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH: usize = 2;

/// CCSDS 132.0-B-3 - 4.1.2.7.2 Transfer Frame Secondary Header Flag
pub const TRANSFER_FRAME_SECONDARY_HEADER_FLAG_ABSENT: u8 = 0b0;

/// CCSDS 132.0-B-3 - 4.1.2.7.2 Transfer Frame Secondary Header Flag
pub const TRANSFER_FRAME_SECONDARY_HEADER_FLAG_PRESENT: u8 = 0b1;

/// CCSDS 132.0-B-3 - 4.1.2.7.3 Synchronization Flag
pub const SYNCHRONIZATION_FLAG_PACKETS_OR_IDLE_DATA: u8 = 0b0;

/// CCSDS 132.0-B-3 - 4.1.2.7.3 Synchronization Flag
pub const SYNCHRONIZATION_FLAG_VIRTUAL_CHANNEL_ACCESS_SERVICE_DATA_UNIT: u8 = 0b1;

/// CCSDS 132.0-B-3 - 4.1.2.7.4 Packet Order Flag
pub const PACKET_ORDER_FLAG_MAXIMUM: u8 = 0b1;

/// CCSDS 132.0-B-3 - 4.1.2.7.5 Segment Length Identifier
pub const SEGMENT_LENGTH_IDENTIFIER_MAXIMUM: u8 = 0b11;

/// CCSDS 132.0-B-3 - 4.1.2.7.5 Segment Length Identifier
pub const SEGMENT_LENGTH_IDENTIFIER_NO_SOURCE_PACKET_SEGMENTS: u8 = 0b11;

/// CCSDS 132.0-B-3 - 4.1.2.7.6 First Header Pointer
pub const FIRST_HEADER_POINTER_MAXIMUM: u16 = 0b111_1111_1111;

/// CCSDS 132.0-B-3 - 4.1.2.7.6 First Header Pointer
pub const FIRST_HEADER_POINTER_NO_PACKET_START: u16 = 0b111_1111_1111;

/// CCSDS 132.0-B-3 - 4.1.2.7.6 First Header Pointer
pub const FIRST_HEADER_POINTER_ONLY_IDLE_DATA: u16 = 0b111_1111_1110;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFrameDataFieldStatusError {
    InvalidLength,
    InvalidPacketOrderFlag,
    InvalidSegmentLengthIdentifier,
    InvalidFirstHeaderPointer,
}

/// CCSDS 132.0-B-3 - 4.1.2.7.2 Transfer Frame Secondary Header Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFrameSecondaryHeaderFlag {
    Absent,
    Present,
}

impl TryFrom<u8> for TransferFrameSecondaryHeaderFlag {
    type Error = u8;

    /// CCSDS 132.0-B-3 - 4.1.2.7.2 Transfer Frame Secondary Header Flag
    fn try_from(transfer_frame_secondary_header_flag: u8) -> Result<Self, Self::Error> {
        match transfer_frame_secondary_header_flag {
            TRANSFER_FRAME_SECONDARY_HEADER_FLAG_ABSENT => Ok(TransferFrameSecondaryHeaderFlag::Absent),
            TRANSFER_FRAME_SECONDARY_HEADER_FLAG_PRESENT => Ok(TransferFrameSecondaryHeaderFlag::Present),
            _ => Err(transfer_frame_secondary_header_flag),
        }
    }
}

impl From<TransferFrameSecondaryHeaderFlag> for u8 {
    /// CCSDS 132.0-B-3 - 4.1.2.7.2 Transfer Frame Secondary Header Flag
    fn from(transfer_frame_secondary_header_flag: TransferFrameSecondaryHeaderFlag) -> u8 {
        match transfer_frame_secondary_header_flag {
            TransferFrameSecondaryHeaderFlag::Absent => TRANSFER_FRAME_SECONDARY_HEADER_FLAG_ABSENT,
            TransferFrameSecondaryHeaderFlag::Present => TRANSFER_FRAME_SECONDARY_HEADER_FLAG_PRESENT,
        }
    }
}

/// CCSDS 132.0-B-3 - 4.1.2.7.3 Synchronization Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SynchronizationFlag {
    PacketsOrIdleData,
    VirtualChannelAccessServiceDataUnit,
}

impl TryFrom<u8> for SynchronizationFlag {
    type Error = u8;

    /// CCSDS 132.0-B-3 - 4.1.2.7.3 Synchronization Flag
    fn try_from(synchronization_flag: u8) -> Result<Self, Self::Error> {
        match synchronization_flag {
            SYNCHRONIZATION_FLAG_PACKETS_OR_IDLE_DATA => Ok(SynchronizationFlag::PacketsOrIdleData),
            SYNCHRONIZATION_FLAG_VIRTUAL_CHANNEL_ACCESS_SERVICE_DATA_UNIT => Ok(SynchronizationFlag::VirtualChannelAccessServiceDataUnit),
            _ => Err(synchronization_flag),
        }
    }
}

impl From<SynchronizationFlag> for u8 {
    /// CCSDS 132.0-B-3 - 4.1.2.7.3 Synchronization Flag
    fn from(synchronization_flag: SynchronizationFlag) -> u8 {
        match synchronization_flag {
            SynchronizationFlag::PacketsOrIdleData => SYNCHRONIZATION_FLAG_PACKETS_OR_IDLE_DATA,
            SynchronizationFlag::VirtualChannelAccessServiceDataUnit => SYNCHRONIZATION_FLAG_VIRTUAL_CHANNEL_ACCESS_SERVICE_DATA_UNIT,
        }
    }
}
