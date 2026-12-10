pub mod security_trailer;
pub mod security_trailer_mut;

/// CCSDS 355.0-B-2 - 6.2 Requirements
pub const MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH: usize = 8;

/// CCSDS 355.0-B-2 - 6.2 Requirements
pub const MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityTrailerError {
    InvalidLength,
}

