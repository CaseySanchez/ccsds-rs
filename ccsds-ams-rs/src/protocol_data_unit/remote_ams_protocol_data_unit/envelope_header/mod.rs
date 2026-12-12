pub mod envelope_header;
pub mod envelope_header_mut;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub const ENVELOPE_HEADER_LENGTH: usize = 12;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub const VERSION_NUMBER_REMOTE_AMS: u8 = 0b00;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub const VERSION_NUMBER_MAXIMUM: u8 = 0b11;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub const FIRST_RESERVED: u8 = 0b00;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub const FIRST_RESERVED_MAXIMUM: u8 = 0b11;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub const SECOND_RESERVED: u16 = 0b0_0000_0000;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub const SECOND_RESERVED_MAXIMUM: u16 = 0b1_1111_1111;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub const CONTROL_CODE_PETITION_ASSERTION: u8 = 2;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub const CONTROL_CODE_PETITION_CANCELLATION: u8 = 3;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub const CONTROL_CODE_PUBLISH_ON_RECEPTION: u8 = 4;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub const CONTROL_CODE_SEND_ON_RECEPTION: u8 = 5;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub const CONTROL_CODE_ANNOUNCE_ON_RECEPTION: u8 = 6;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub const CONTROL_CODE_MAXIMUM: u8 = 0b1111;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub const CONTINUUM_NUMBER_MAXIMUM: u16 = 0x7FFF;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvelopeHeaderError {
    InvalidLength,
    InvalidVersionNumber,
    InvalidFirstReserved,
    InvalidControlCode,
    InvalidSecondReserved,
    InvalidContinuumNumber,
    InvalidUnitNumber,
    InvalidDestinationIdentifierNumber,
}

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlCode {
    PetitionAssertion,
    PetitionCancellation,
    PublishOnReception,
    SendOnReception,
    AnnounceOnReception,
    Reserved(u8),
}

impl From<u8> for ControlCode {
    fn from(control_code: u8) -> Self {
        match control_code {
            CONTROL_CODE_PETITION_ASSERTION => ControlCode::PetitionAssertion,
            CONTROL_CODE_PETITION_CANCELLATION => ControlCode::PetitionCancellation,
            CONTROL_CODE_PUBLISH_ON_RECEPTION => ControlCode::PublishOnReception,
            CONTROL_CODE_SEND_ON_RECEPTION => ControlCode::SendOnReception,
            CONTROL_CODE_ANNOUNCE_ON_RECEPTION => ControlCode::AnnounceOnReception,
            control_code => ControlCode::Reserved(control_code),
        }
    }
}

impl From<ControlCode> for u8 {
    fn from(control_code: ControlCode) -> Self {
        match control_code {
            ControlCode::PetitionAssertion => CONTROL_CODE_PETITION_ASSERTION,
            ControlCode::PetitionCancellation => CONTROL_CODE_PETITION_CANCELLATION,
            ControlCode::PublishOnReception => CONTROL_CODE_PUBLISH_ON_RECEPTION,
            ControlCode::SendOnReception => CONTROL_CODE_SEND_ON_RECEPTION,
            ControlCode::AnnounceOnReception => CONTROL_CODE_ANNOUNCE_ON_RECEPTION,
            ControlCode::Reserved(control_code) => control_code,
        }
    }
}
