pub mod transfer_frame_primary_header;
pub mod transfer_frame_primary_header_mut;

/// CCSDS 732.1-B-3 - 4.1.2.1 General
pub const TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM: usize = 7;

/// CCSDS 732.1-B-3 - 4.1.2.1 General
pub const TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MAXIMUM: usize = 14;

/// CCSDS 732.1-B-3 - 4.1.2.2.2 Transfer Frame Version Number
pub const TRANSFER_FRAME_VERSION_NUMBER_VERSION_4: u8 = 0b1100;

/// CCSDS 732.1-B-3 - 4.1.2.2.2 Transfer Frame Version Number
pub const TRANSFER_FRAME_VERSION_NUMBER_MAXIMUM: u8 = 0b1111;

/// CCSDS 732.1-B-3 - 4.1.2.3 Source-or-Destination Identifier
pub const SOURCE_OR_DESTINATION_IDENTIFIER_SOURCE: u8 = 0b0;

/// CCSDS 732.1-B-3 - 4.1.2.3 Source-or-Destination Identifier
pub const SOURCE_OR_DESTINATION_IDENTIFIER_DESTINATION: u8 = 0b1;

/// CCSDS 732.1-B-3 - 4.1.2.4 Virtual Channel Identifier
pub const VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM: u8 = 0b11_1111;

/// CCSDS 732.1-B-3 - 4.1.2.4 Virtual Channel Identifier
pub const VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA: u8 = 0b11_1111;

/// CCSDS 732.1-B-3 - 4.1.2.5 Multiplexer Access Point Identifier
pub const MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM: u8 = 0b1111;

/// CCSDS 732.1-B-3 - 4.1.2.6 End of Frame Primary Header Flag
pub const END_OF_FRAME_PRIMARY_HEADER_FLAG_NOT_TRUNCATED: u8 = 0b0;

/// CCSDS 732.1-B-3 - 4.1.2.6 End of Frame Primary Header Flag
pub const END_OF_FRAME_PRIMARY_HEADER_FLAG_TRUNCATED: u8 = 0b1;

/// CCSDS 732.1-B-3 - 4.1.2.8.1 Bypass/Sequence Control Flag
pub const BYPASS_SEQUENCE_CONTROL_FLAG_SEQUENCE_CONTROLLED: u8 = 0b0;

/// CCSDS 732.1-B-3 - 4.1.2.8.1 Bypass/Sequence Control Flag
pub const BYPASS_SEQUENCE_CONTROL_FLAG_EXPEDITED: u8 = 0b1;

/// CCSDS 732.1-B-3 - 4.1.2.8.2 Protocol Control Command Flag
pub const PROTOCOL_CONTROL_COMMAND_FLAG_USER_DATA: u8 = 0b0;

/// CCSDS 732.1-B-3 - 4.1.2.8.2 Protocol Control Command Flag
pub const PROTOCOL_CONTROL_COMMAND_FLAG_PROTOCOL_CONTROL_INFORMATION: u8 = 0b1;

/// CCSDS 732.1-B-3 - 4.1.2.9 Reserve Spares
pub const RESERVE_SPARES: u8 = 0b00;

/// CCSDS 732.1-B-3 - 4.1.2.11 Virtual Channel Frame Count Length
pub const VIRTUAL_CHANNEL_FRAME_COUNT_LENGTH_MAXIMUM: u8 = 0b111;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFramePrimaryHeaderError {
    InvalidLength,
    InvalidTransferFrameVersionNumber,
    InvalidVirtualChannelIdentifier,
    InvalidMultiplexerAccessPointIdentifier,
    InvalidEndOfFramePrimaryHeaderFlag,
    ReservedFlagCombination,
    InvalidReserveSpares,
    InvalidVirtualChannelFrameCountLength,
    InvalidVirtualChannelFrameCount,
}

/// CCSDS 732.1-B-3 - 4.1.2.3 Source-or-Destination Identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceOrDestinationIdentifier {
    Source,
    Destination,
}

impl TryFrom<u8> for SourceOrDestinationIdentifier {
    type Error = u8;

    /// CCSDS 732.1-B-3 - 4.1.2.3 Source-or-Destination Identifier
    fn try_from(source_or_destination_identifier: u8) -> Result<Self, Self::Error> {
        match source_or_destination_identifier {
            SOURCE_OR_DESTINATION_IDENTIFIER_SOURCE => Ok(SourceOrDestinationIdentifier::Source),
            SOURCE_OR_DESTINATION_IDENTIFIER_DESTINATION => Ok(SourceOrDestinationIdentifier::Destination),
            _ => Err(source_or_destination_identifier),
        }
    }
}

impl From<SourceOrDestinationIdentifier> for u8 {
    /// CCSDS 732.1-B-3 - 4.1.2.3 Source-or-Destination Identifier
    fn from(source_or_destination_identifier: SourceOrDestinationIdentifier) -> u8 {
        match source_or_destination_identifier {
            SourceOrDestinationIdentifier::Source => SOURCE_OR_DESTINATION_IDENTIFIER_SOURCE,
            SourceOrDestinationIdentifier::Destination => SOURCE_OR_DESTINATION_IDENTIFIER_DESTINATION,
        }
    }
}

/// CCSDS 732.1-B-3 - 4.1.2.6 End of Frame Primary Header Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndOfFramePrimaryHeaderFlag {
    NotTruncated,
    Truncated,
}

impl TryFrom<u8> for EndOfFramePrimaryHeaderFlag {
    type Error = u8;

    /// CCSDS 732.1-B-3 - 4.1.2.6 End of Frame Primary Header Flag
    fn try_from(end_of_frame_primary_header_flag: u8) -> Result<Self, Self::Error> {
        match end_of_frame_primary_header_flag {
            END_OF_FRAME_PRIMARY_HEADER_FLAG_NOT_TRUNCATED => Ok(EndOfFramePrimaryHeaderFlag::NotTruncated),
            END_OF_FRAME_PRIMARY_HEADER_FLAG_TRUNCATED => Ok(EndOfFramePrimaryHeaderFlag::Truncated),
            _ => Err(end_of_frame_primary_header_flag),
        }
    }
}

impl From<EndOfFramePrimaryHeaderFlag> for u8 {
    /// CCSDS 732.1-B-3 - 4.1.2.6 End of Frame Primary Header Flag
    fn from(end_of_frame_primary_header_flag: EndOfFramePrimaryHeaderFlag) -> u8 {
        match end_of_frame_primary_header_flag {
            EndOfFramePrimaryHeaderFlag::NotTruncated => END_OF_FRAME_PRIMARY_HEADER_FLAG_NOT_TRUNCATED,
            EndOfFramePrimaryHeaderFlag::Truncated => END_OF_FRAME_PRIMARY_HEADER_FLAG_TRUNCATED,
        }
    }
}

/// CCSDS 732.1-B-3 - 4.1.2.8.1 Bypass/Sequence Control Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BypassSequenceControlFlag {
    SequenceControlled,
    Expedited,
}

impl TryFrom<u8> for BypassSequenceControlFlag {
    type Error = u8;

    /// CCSDS 732.1-B-3 - 4.1.2.8.1 Bypass/Sequence Control Flag
    fn try_from(bypass_sequence_control_flag: u8) -> Result<Self, Self::Error> {
        match bypass_sequence_control_flag {
            BYPASS_SEQUENCE_CONTROL_FLAG_SEQUENCE_CONTROLLED => Ok(BypassSequenceControlFlag::SequenceControlled),
            BYPASS_SEQUENCE_CONTROL_FLAG_EXPEDITED => Ok(BypassSequenceControlFlag::Expedited),
            _ => Err(bypass_sequence_control_flag),
        }
    }
}

impl From<BypassSequenceControlFlag> for u8 {
    /// CCSDS 732.1-B-3 - 4.1.2.8.1 Bypass/Sequence Control Flag
    fn from(bypass_sequence_control_flag: BypassSequenceControlFlag) -> u8 {
        match bypass_sequence_control_flag {
            BypassSequenceControlFlag::SequenceControlled => BYPASS_SEQUENCE_CONTROL_FLAG_SEQUENCE_CONTROLLED,
            BypassSequenceControlFlag::Expedited => BYPASS_SEQUENCE_CONTROL_FLAG_EXPEDITED,
        }
    }
}

/// CCSDS 732.1-B-3 - 4.1.2.8.2 Protocol Control Command Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolControlCommandFlag {
    UserData,
    ProtocolControlInformation,
}

impl TryFrom<u8> for ProtocolControlCommandFlag {
    type Error = u8;

    /// CCSDS 732.1-B-3 - 4.1.2.8.2 Protocol Control Command Flag
    fn try_from(protocol_control_command_flag: u8) -> Result<Self, Self::Error> {
        match protocol_control_command_flag {
            PROTOCOL_CONTROL_COMMAND_FLAG_USER_DATA => Ok(ProtocolControlCommandFlag::UserData),
            PROTOCOL_CONTROL_COMMAND_FLAG_PROTOCOL_CONTROL_INFORMATION => Ok(ProtocolControlCommandFlag::ProtocolControlInformation),
            _ => Err(protocol_control_command_flag),
        }
    }
}

impl From<ProtocolControlCommandFlag> for u8 {
    /// CCSDS 732.1-B-3 - 4.1.2.8.2 Protocol Control Command Flag
    fn from(protocol_control_command_flag: ProtocolControlCommandFlag) -> u8 {
        match protocol_control_command_flag {
            ProtocolControlCommandFlag::UserData => PROTOCOL_CONTROL_COMMAND_FLAG_USER_DATA,
            ProtocolControlCommandFlag::ProtocolControlInformation => PROTOCOL_CONTROL_COMMAND_FLAG_PROTOCOL_CONTROL_INFORMATION,
        }
    }
}
