pub mod transfer_frame_primary_header;
pub mod transfer_frame_primary_header_mut;

/// CCSDS 232.0-B-4 - 4.1.2.1 General
pub const TRANSFER_FRAME_PRIMARY_HEADER_LENGTH: usize = 5;

/// CCSDS 232.0-B-4 - 4.1.2.2 Transfer Frame Version Number
pub const TRANSFER_FRAME_VERSION_NUMBER_VERSION_1: u8 = 0b00;

/// CCSDS 232.0-B-4 - 4.1.2.3.1 Bypass Flag
pub const BYPASS_FLAG_TYPE_A: u8 = 0b0;

/// CCSDS 232.0-B-4 - 4.1.2.3.1 Bypass Flag
pub const BYPASS_FLAG_TYPE_B: u8 = 0b1;

/// CCSDS 232.0-B-4 - 4.1.2.3.2 Control Command Flag
pub const CONTROL_COMMAND_FLAG_TYPE_D: u8 = 0b0;

/// CCSDS 232.0-B-4 - 4.1.2.3.2 Control Command Flag
pub const CONTROL_COMMAND_FLAG_TYPE_C: u8 = 0b1;

/// CCSDS 232.0-B-4 - 4.1.2.4 Reserved Spare
pub const RESERVED_SPARE: u8 = 0b00;

/// CCSDS 232.0-B-4 - 4.1.2.5 Spacecraft Identifier
pub const SPACECRAFT_IDENTIFIER_MAXIMUM: u16 = 0b11_1111_1111;

/// CCSDS 232.0-B-4 - 4.1.2.6 Virtual Channel Identifier
pub const VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM: u8 = 0b11_1111;

/// CCSDS 232.0-B-4 - 4.1.2.7 Frame Length
pub const FRAME_LENGTH_MAXIMUM: u16 = 0b11_1111_1111;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFramePrimaryHeaderError {
    InvalidLength,
    InvalidTransferFrameVersionNumber,
    InvalidReservedSpare,
    ReservedBypassFlagAndControlCommandFlag,
    InvalidSpacecraftIdentifier,
    InvalidVirtualChannelIdentifier,
    InvalidFrameLength,
}

/// CCSDS 232.0-B-4 - 4.1.2.3.1 Bypass Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BypassFlag {
    TypeA,
    TypeB,
}

impl TryFrom<u8> for BypassFlag {
    type Error = u8;

    /// CCSDS 232.0-B-4 - 4.1.2.3.1 Bypass Flag
    fn try_from(bypass_flag: u8) -> Result<Self, Self::Error> {
        match bypass_flag {
            BYPASS_FLAG_TYPE_A => Ok(BypassFlag::TypeA),
            BYPASS_FLAG_TYPE_B => Ok(BypassFlag::TypeB),
            _ => Err(bypass_flag),
        }
    }
}

impl From<BypassFlag> for u8 {
    /// CCSDS 232.0-B-4 - 4.1.2.3.1 Bypass Flag
    fn from(bypass_flag: BypassFlag) -> u8 {
        match bypass_flag {
            BypassFlag::TypeA => BYPASS_FLAG_TYPE_A,
            BypassFlag::TypeB => BYPASS_FLAG_TYPE_B,
        }
    }
}

/// CCSDS 232.0-B-4 - 4.1.2.3.2 Control Command Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlCommandFlag {
    TypeD,
    TypeC,
}

impl TryFrom<u8> for ControlCommandFlag {
    type Error = u8;

    /// CCSDS 232.0-B-4 - 4.1.2.3.2 Control Command Flag
    fn try_from(control_command_flag: u8) -> Result<Self, Self::Error> {
        match control_command_flag {
            CONTROL_COMMAND_FLAG_TYPE_D => Ok(ControlCommandFlag::TypeD),
            CONTROL_COMMAND_FLAG_TYPE_C => Ok(ControlCommandFlag::TypeC),
            _ => Err(control_command_flag),
        }
    }
}

impl From<ControlCommandFlag> for u8 {
    /// CCSDS 232.0-B-4 - 4.1.2.3.2 Control Command Flag
    fn from(control_command_flag: ControlCommandFlag) -> u8 {
        match control_command_flag {
            ControlCommandFlag::TypeD => CONTROL_COMMAND_FLAG_TYPE_D,
            ControlCommandFlag::TypeC => CONTROL_COMMAND_FLAG_TYPE_C,
        }
    }
}

/// CCSDS 232.0-B-4 - 4.1.2.3.3 Combined States of the Bypass Flag and Control Command Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFrameType {
    TypeAD,
    TypeBD,
    TypeBC,
}

impl TransferFrameType {
    /// CCSDS 232.0-B-4 - 4.1.2.3.3 Combined States of the Bypass Flag and Control Command Flag
    pub fn new(bypass_flag: BypassFlag, control_command_flag: ControlCommandFlag) -> Result<Self, TransferFramePrimaryHeaderError> {
        match (bypass_flag, control_command_flag) {
            (BypassFlag::TypeA, ControlCommandFlag::TypeD) => Ok(TransferFrameType::TypeAD),
            (BypassFlag::TypeA, ControlCommandFlag::TypeC) => Err(TransferFramePrimaryHeaderError::ReservedBypassFlagAndControlCommandFlag),
            (BypassFlag::TypeB, ControlCommandFlag::TypeD) => Ok(TransferFrameType::TypeBD),
            (BypassFlag::TypeB, ControlCommandFlag::TypeC) => Ok(TransferFrameType::TypeBC),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.2.3.1 Bypass Flag
    pub fn bypass_flag(&self) -> BypassFlag {
        match self {
            TransferFrameType::TypeAD => BypassFlag::TypeA,
            TransferFrameType::TypeBD => BypassFlag::TypeB,
            TransferFrameType::TypeBC => BypassFlag::TypeB,
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.2.3.2 Control Command Flag
    pub fn control_command_flag(&self) -> ControlCommandFlag {
        match self {
            TransferFrameType::TypeAD => ControlCommandFlag::TypeD,
            TransferFrameType::TypeBD => ControlCommandFlag::TypeD,
            TransferFrameType::TypeBC => ControlCommandFlag::TypeC,
        }
    }
}

/// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
pub(crate) fn validate_transfer_frame_primary_header(buffer: &[u8]) -> Result<(), TransferFramePrimaryHeaderError> {
    if buffer.len() != TRANSFER_FRAME_PRIMARY_HEADER_LENGTH {
        return Err(TransferFramePrimaryHeaderError::InvalidLength);
    }

    if (buffer[0] & 0b1100_0000) >> 6 != TRANSFER_FRAME_VERSION_NUMBER_VERSION_1 {
        return Err(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber);
    }

    if (buffer[0] & 0b0000_1100) >> 2 != RESERVED_SPARE {
        return Err(TransferFramePrimaryHeaderError::InvalidReservedSpare);
    }

    if (buffer[0] & 0b0011_0000) >> 4 == 0b01 {
        return Err(TransferFramePrimaryHeaderError::ReservedBypassFlagAndControlCommandFlag);
    }

    Ok(())
}

/// CCSDS 232.0-B-4 - 4.1.2.3.1 Bypass Flag
pub(crate) fn bypass_flag(buffer: &[u8]) -> BypassFlag {
    match BypassFlag::try_from((buffer[0] & 0b0010_0000) >> 5) {
        Ok(bypass_flag) => bypass_flag,
        Err(_) => unreachable!(),
    }
}

/// CCSDS 232.0-B-4 - 4.1.2.3.2 Control Command Flag
pub(crate) fn control_command_flag(buffer: &[u8]) -> ControlCommandFlag {
    match ControlCommandFlag::try_from((buffer[0] & 0b0001_0000) >> 4) {
        Ok(control_command_flag) => control_command_flag,
        Err(_) => unreachable!(),
    }
}

/// CCSDS 232.0-B-4 - 4.1.2.5 Spacecraft Identifier
pub(crate) fn spacecraft_identifier(buffer: &[u8]) -> u16 {
    let mut spacecraft_identifier = 0u16;

    spacecraft_identifier |= ((buffer[0] & 0b0000_0011) as u16) << 8;
    spacecraft_identifier |= buffer[1] as u16;

    spacecraft_identifier
}

/// CCSDS 232.0-B-4 - 4.1.2.6 Virtual Channel Identifier
pub(crate) fn virtual_channel_identifier(buffer: &[u8]) -> u8 {
    (buffer[2] & 0b1111_1100) >> 2
}

/// CCSDS 232.0-B-4 - 4.1.2.7 Frame Length
pub(crate) fn frame_length(buffer: &[u8]) -> u16 {
    let mut frame_length = 0u16;

    frame_length |= ((buffer[2] & 0b0000_0011) as u16) << 8;
    frame_length |= buffer[3] as u16;

    frame_length
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::BypassFlag;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::ControlCommandFlag;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::validate_transfer_frame_primary_header;

    #[test]
    fn interprets_bypass_and_control_command_flags() {
        assert_eq!(TransferFrameType::new(BypassFlag::TypeA, ControlCommandFlag::TypeD), Ok(TransferFrameType::TypeAD));
        assert_eq!(TransferFrameType::new(BypassFlag::TypeA, ControlCommandFlag::TypeC), Err(TransferFramePrimaryHeaderError::ReservedBypassFlagAndControlCommandFlag));
        assert_eq!(TransferFrameType::new(BypassFlag::TypeB, ControlCommandFlag::TypeD), Ok(TransferFrameType::TypeBD));
        assert_eq!(TransferFrameType::new(BypassFlag::TypeB, ControlCommandFlag::TypeC), Ok(TransferFrameType::TypeBC));
        assert_eq!(TransferFrameType::TypeBC.bypass_flag(), BypassFlag::TypeB);
        assert_eq!(TransferFrameType::TypeBC.control_command_flag(), ControlCommandFlag::TypeC);
    }

    #[test]
    fn rejects_invalid_headers() {
        assert_eq!(validate_transfer_frame_primary_header(&[0u8; 4]), Err(TransferFramePrimaryHeaderError::InvalidLength));
        assert_eq!(validate_transfer_frame_primary_header(&[0b0100_0000, 0, 0, 0, 0]), Err(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber));
        assert_eq!(validate_transfer_frame_primary_header(&[0b0000_0100, 0, 0, 0, 0]), Err(TransferFramePrimaryHeaderError::InvalidReservedSpare));
        assert_eq!(validate_transfer_frame_primary_header(&[0b0001_0000, 0, 0, 0, 0]), Err(TransferFramePrimaryHeaderError::ReservedBypassFlagAndControlCommandFlag));
        assert_eq!(validate_transfer_frame_primary_header(&[0b0011_0011, 0xFF, 0xFF, 0xFF, 0xFF]), Ok(()));
    }
}
