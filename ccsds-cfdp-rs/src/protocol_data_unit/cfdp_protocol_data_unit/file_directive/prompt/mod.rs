pub mod prompt;
pub mod prompt_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptError {
    InvalidLength,
}

pub const PROMPT_LENGTH: usize = 1;

pub const RESPONSE_REQUIRED_NEGATIVE_ACKNOWLEDGMENT: u8 = 0;
pub const RESPONSE_REQUIRED_KEEP_ALIVE: u8 = 1;

/// CCSDS 727.0-B-5 - 5.2.7 Prompt PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseRequired {
    NegativeAcknowledgment,
    KeepAlive,
}

impl TryFrom<u8> for ResponseRequired {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.2.7 Prompt PDU
    fn try_from(response_required: u8) -> Result<Self, Self::Error> {
        match response_required {
            RESPONSE_REQUIRED_NEGATIVE_ACKNOWLEDGMENT => Ok(ResponseRequired::NegativeAcknowledgment),
            RESPONSE_REQUIRED_KEEP_ALIVE => Ok(ResponseRequired::KeepAlive),
            _ => Err(response_required),
        }
    }
}

impl From<ResponseRequired> for u8 {
    /// CCSDS 727.0-B-5 - 5.2.7 Prompt PDU
    fn from(response_required: ResponseRequired) -> u8 {
        match response_required {
            ResponseRequired::NegativeAcknowledgment => RESPONSE_REQUIRED_NEGATIVE_ACKNOWLEDGMENT,
            ResponseRequired::KeepAlive => RESPONSE_REQUIRED_KEEP_ALIVE,
        }
    }
}
