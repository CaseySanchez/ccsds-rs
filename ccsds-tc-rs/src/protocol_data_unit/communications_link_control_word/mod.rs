pub mod communications_link_control_word;
pub mod communications_link_control_word_mut;

/// CCSDS 232.0-B-4 - 4.2.1.1 General
pub const COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH: usize = 4;

/// CCSDS 232.0-B-4 - 4.2.1.2 Control Word Type
pub const CONTROL_WORD_TYPE: u8 = 0b0;

/// CCSDS 232.0-B-4 - 4.2.1.3 CLCW Version Number
pub const COMMUNICATIONS_LINK_CONTROL_WORD_VERSION_NUMBER: u8 = 0b00;

/// CCSDS 232.0-B-4 - 4.2.1.4 Status Field
pub const STATUS_FIELD_MAXIMUM: u8 = 0b111;

/// CCSDS 232.0-B-4 - 4.2.1.5 COP in Effect
pub const COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1: u8 = 0b01;

/// CCSDS 232.0-B-4 - 4.2.1.5 COP in Effect
pub const COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_MAXIMUM: u8 = 0b11;

/// CCSDS 232.0-B-4 - 4.2.1.6 Virtual Channel Identification
pub const VIRTUAL_CHANNEL_IDENTIFICATION_MAXIMUM: u8 = 0b11_1111;

/// CCSDS 232.0-B-4 - 4.2.1.7 Reserved Spare
pub const RESERVED_SPARE_1: u8 = 0b00;

/// CCSDS 232.0-B-4 - 4.2.1.9 FARM-B Counter
pub const FARM_B_COUNTER_MAXIMUM: u8 = 0b11;

/// CCSDS 232.0-B-4 - 4.2.1.10 Reserved Spare
pub const RESERVED_SPARE_2: u8 = 0b0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommunicationsLinkControlWordError {
    InvalidLength,
    InvalidControlWordType,
    InvalidCommunicationsLinkControlWordVersionNumber,
    InvalidReservedSpare,
    InvalidStatusField,
    InvalidCommunicationsOperationProcedureInEffect,
    InvalidVirtualChannelIdentification,
    InvalidFarmBCounter,
}
