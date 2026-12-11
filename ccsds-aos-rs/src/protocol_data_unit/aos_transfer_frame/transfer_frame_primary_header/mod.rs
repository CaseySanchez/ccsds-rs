pub mod frame_header_error_control;
pub mod transfer_frame_primary_header;
pub mod transfer_frame_primary_header_mut;

use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FrameHeaderErrorControlError;

/// CCSDS 732.0-B-5 - 4.1.2.1 General
pub const TRANSFER_FRAME_PRIMARY_HEADER_LENGTH: usize = 6;

/// CCSDS 732.0-B-5 - 4.1.2.2.2 Transfer Frame Version Number
pub const TRANSFER_FRAME_VERSION_NUMBER_VERSION_2: u8 = 0b01;

/// CCSDS 732.0-B-5 - 4.1.2.2.2 Transfer Frame Version Number
pub const TRANSFER_FRAME_VERSION_NUMBER_MAXIMUM: u8 = 0b11;

/// CCSDS 732.0-B-5 - 4.1.2.2.3 Spacecraft Identifier
pub const SPACECRAFT_IDENTIFIER_MAXIMUM: u16 = 0b11_1111_1111;

/// CCSDS 732.0-B-5 - 4.1.2.3 Virtual Channel Identifier
pub const VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM: u8 = 0b11_1111;

/// CCSDS 732.0-B-5 - 4.1.2.3 Virtual Channel Identifier
pub const VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA: u8 = 0b11_1111;

/// CCSDS 732.0-B-5 - 4.1.2.4 Virtual Channel Frame Count
pub const VIRTUAL_CHANNEL_FRAME_COUNT_MAXIMUM: u32 = 0xFF_FFFF;

/// CCSDS 732.0-B-5 - 4.1.2.5.2 Replay Flag
pub const REPLAY_FLAG_REALTIME_TRANSFER_FRAME: u8 = 0b0;

/// CCSDS 732.0-B-5 - 4.1.2.5.2 Replay Flag
pub const REPLAY_FLAG_REPLAY_TRANSFER_FRAME: u8 = 0b1;

/// CCSDS 732.0-B-5 - 4.1.2.5.3 Virtual Channel Frame Count Cycle Use Flag
pub const VIRTUAL_CHANNEL_FRAME_COUNT_CYCLE_USE_FLAG_NOT_USED: u8 = 0b0;

/// CCSDS 732.0-B-5 - 4.1.2.5.3 Virtual Channel Frame Count Cycle Use Flag
pub const VIRTUAL_CHANNEL_FRAME_COUNT_CYCLE_USE_FLAG_USED: u8 = 0b1;

/// CCSDS 732.0-B-5 - 4.1.2.5.5 Virtual Channel Frame Count Cycle
pub const VIRTUAL_CHANNEL_FRAME_COUNT_CYCLE_MAXIMUM: u8 = 0b1111;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFramePrimaryHeaderError {
    InvalidLength,
    InvalidTransferFrameVersionNumber,
    InvalidSpacecraftIdentifier,
    InvalidVirtualChannelIdentifier,
    InvalidVirtualChannelFrameCount,
    InvalidVirtualChannelFrameCountCycle,
    FrameHeaderErrorControlError(FrameHeaderErrorControlError),
}

/// CCSDS 732.0-B-5 - 4.1.2.5.2 Replay Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplayFlag {
    RealtimeTransferFrame,
    ReplayTransferFrame,
}

impl TryFrom<u8> for ReplayFlag {
    type Error = u8;

    /// CCSDS 732.0-B-5 - 4.1.2.5.2 Replay Flag
    fn try_from(replay_flag: u8) -> Result<Self, Self::Error> {
        match replay_flag {
            REPLAY_FLAG_REALTIME_TRANSFER_FRAME => Ok(ReplayFlag::RealtimeTransferFrame),
            REPLAY_FLAG_REPLAY_TRANSFER_FRAME => Ok(ReplayFlag::ReplayTransferFrame),
            _ => Err(replay_flag),
        }
    }
}

impl From<ReplayFlag> for u8 {
    /// CCSDS 732.0-B-5 - 4.1.2.5.2 Replay Flag
    fn from(replay_flag: ReplayFlag) -> u8 {
        match replay_flag {
            ReplayFlag::RealtimeTransferFrame => REPLAY_FLAG_REALTIME_TRANSFER_FRAME,
            ReplayFlag::ReplayTransferFrame => REPLAY_FLAG_REPLAY_TRANSFER_FRAME,
        }
    }
}

/// CCSDS 732.0-B-5 - 4.1.2.5.3 Virtual Channel Frame Count Cycle Use Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelFrameCountCycleUseFlag {
    NotUsed,
    Used,
}

impl TryFrom<u8> for VirtualChannelFrameCountCycleUseFlag {
    type Error = u8;

    /// CCSDS 732.0-B-5 - 4.1.2.5.3 Virtual Channel Frame Count Cycle Use Flag
    fn try_from(virtual_channel_frame_count_cycle_use_flag: u8) -> Result<Self, Self::Error> {
        match virtual_channel_frame_count_cycle_use_flag {
            VIRTUAL_CHANNEL_FRAME_COUNT_CYCLE_USE_FLAG_NOT_USED => Ok(VirtualChannelFrameCountCycleUseFlag::NotUsed),
            VIRTUAL_CHANNEL_FRAME_COUNT_CYCLE_USE_FLAG_USED => Ok(VirtualChannelFrameCountCycleUseFlag::Used),
            _ => Err(virtual_channel_frame_count_cycle_use_flag),
        }
    }
}

impl From<VirtualChannelFrameCountCycleUseFlag> for u8 {
    /// CCSDS 732.0-B-5 - 4.1.2.5.3 Virtual Channel Frame Count Cycle Use Flag
    fn from(virtual_channel_frame_count_cycle_use_flag: VirtualChannelFrameCountCycleUseFlag) -> u8 {
        match virtual_channel_frame_count_cycle_use_flag {
            VirtualChannelFrameCountCycleUseFlag::NotUsed => VIRTUAL_CHANNEL_FRAME_COUNT_CYCLE_USE_FLAG_NOT_USED,
            VirtualChannelFrameCountCycleUseFlag::Used => VIRTUAL_CHANNEL_FRAME_COUNT_CYCLE_USE_FLAG_USED,
        }
    }
}
