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

/// CCSDS 355.0-B-2 - 4.1.2 Security Trailer
pub(crate) fn validate_security_trailer(buffer: &[u8]) -> Result<(), SecurityTrailerError> {
    if !(MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH..=MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH).contains(&buffer.len()) {
        return Err(SecurityTrailerError::InvalidLength);
    }

    Ok(())
}
