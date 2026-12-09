pub use crate::protocol_data_unit::security_trailer::SecurityTrailerError;

use crate::protocol_data_unit::security_trailer::validate_security_trailer;

/// CCSDS 355.0-B-2 - 4.1.2 Security Trailer
pub struct SecurityTrailer<'a> {
    pub buffer: &'a [u8],
}

impl<'a> SecurityTrailer<'a> {
    /// CCSDS 355.0-B-2 - 4.1.2 Security Trailer
    pub fn new(buffer: &'a [u8]) -> Result<Self, SecurityTrailerError> {
        if let Err(security_trailer_error) = validate_security_trailer(buffer) {
            return Err(security_trailer_error);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 355.0-B-2 - 4.1.2 Security Trailer
    pub fn message_authentication_code(&self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::security_trailer::SecurityTrailerError;
    use crate::protocol_data_unit::security_trailer::security_trailer::SecurityTrailer;

    #[test]
    fn accepts_message_authentication_code_lengths() {
        assert!(SecurityTrailer::new(&[0u8; 8]).is_ok());
        assert!(SecurityTrailer::new(&[0u8; 64]).is_ok());
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(SecurityTrailer::new(&[0u8; 7]).err(), Some(SecurityTrailerError::InvalidLength));
        assert_eq!(SecurityTrailer::new(&[0u8; 65]).err(), Some(SecurityTrailerError::InvalidLength));
    }
}
