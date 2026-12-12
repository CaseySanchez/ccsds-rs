pub mod application_ams_message_header;
pub mod application_ams_message_header_mut;

/// CCSDS 735.1-B-1 - 5.2.1 General
pub const APPLICATION_AMS_MESSAGE_HEADER_LENGTH: usize = 16;

/// CCSDS 735.1-B-1 - 5.2.1 General
pub const VERSION_NUMBER_APPLICATION_AMS: u8 = 0b00;

/// CCSDS 735.1-B-1 - 5.2.1 General
pub const VERSION_NUMBER_MAXIMUM: u8 = 0b11;

/// CCSDS 735.1-B-1 - 5.2.1 General
pub const MESSAGE_TYPE_UNARY: u8 = 0;

/// CCSDS 735.1-B-1 - 5.2.1 General
pub const MESSAGE_TYPE_QUERY: u8 = 1;

/// CCSDS 735.1-B-1 - 5.2.1 General
pub const MESSAGE_TYPE_REPLY: u8 = 2;

/// CCSDS 735.1-B-1 - 5.2.1 General
pub const MESSAGE_TYPE_MAXIMUM: u8 = 0b11;

/// CCSDS 735.1-B-1 - 5.2.1 General
pub const PRIORITY_MINIMUM: u8 = 1;

/// CCSDS 735.1-B-1 - 5.2.1 General
pub const PRIORITY_MAXIMUM: u8 = 15;

/// CCSDS 735.1-B-1 - 5.2.1 General
pub const SOURCE_CONTINUUM_NUMBER_MAXIMUM: u16 = 0x7FFF;

/// CCSDS 735.1-B-1 - 5.2.1 General
pub const RESERVED: u8 = 0;

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
pub const APPLICATION_DATA_LENGTH_MAXIMUM: u16 = 65000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplicationAmsMessageHeaderError {
    InvalidLength,
    InvalidVersionNumber,
    InvalidMessageType,
    InvalidPriority,
    InvalidSourceContinuumNumber,
    InvalidReserved,
    InvalidApplicationDataLength,
}

/// CCSDS 735.1-B-1 - 5.2.1 General
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageType {
    Unary,
    Query,
    Reply,
    Reserved(u8),
}

impl From<u8> for MessageType {
    fn from(message_type: u8) -> Self {
        match message_type {
            MESSAGE_TYPE_UNARY => MessageType::Unary,
            MESSAGE_TYPE_QUERY => MessageType::Query,
            MESSAGE_TYPE_REPLY => MessageType::Reply,
            message_type => MessageType::Reserved(message_type),
        }
    }
}

impl From<MessageType> for u8 {
    fn from(message_type: MessageType) -> Self {
        match message_type {
            MessageType::Unary => MESSAGE_TYPE_UNARY,
            MessageType::Query => MESSAGE_TYPE_QUERY,
            MessageType::Reply => MESSAGE_TYPE_REPLY,
            MessageType::Reserved(message_type) => message_type,
        }
    }
}
