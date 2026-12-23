pub use crate::protocol_data_unit::security_trailer::SecurityTrailerError;

use crate::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH;
use crate::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH;

/// CCSDS 355.0-B-2 - 4.1.2 Security Trailer
pub struct SecurityTrailerMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> SecurityTrailerMut<'a> {
    /// CCSDS 355.0-B-2 - 4.1.2 Security Trailer
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, SecurityTrailerError> {
        if !(MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH..=MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH).contains(&buffer.len()) {
            return Err(SecurityTrailerError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 355.0-B-2 - 4.1.2 Security Trailer
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 355.0-B-2 - 4.1.2 Security Trailer
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 355.0-B-2 - 4.1.2 Security Trailer
    pub fn message_authentication_code(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 355.0-B-2 - 4.1.2 Security Trailer
    pub fn message_authentication_code_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 355.0-B-2 - 4.1.2 Security Trailer
    pub fn into_message_authentication_code_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH;
    use crate::protocol_data_unit::security_trailer::SecurityTrailerError;
    use crate::protocol_data_unit::security_trailer::security_trailer_mut::SecurityTrailerMut;

    #[test]
    fn writes_message_authentication_code_in_place() {
        let mut buffer = [0u8; 8];

        match SecurityTrailerMut::new(&mut buffer) {
            Ok(mut security_trailer) => {
                security_trailer.message_authentication_code_mut().copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
                assert_eq!(security_trailer.message_authentication_code(), &[1, 2, 3, 4, 5, 6, 7, 8]);
            },
            Err(security_trailer_error) => panic!("invalid security trailer: {:?}", security_trailer_error),
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(SecurityTrailerMut::new(&mut [0u8; 4]).err(), Some(SecurityTrailerError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH];

        let mut security_trailer = match SecurityTrailerMut::new(&mut buffer) {
            Ok(security_trailer) => security_trailer,
            Err(security_trailer_error) => panic!("invalid security trailer: {:?}", security_trailer_error),
        };

        assert_eq!(security_trailer.buffer(), &[0u8; MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH]);

        security_trailer.buffer_mut().fill(0xFF);

        assert_eq!(security_trailer.buffer(), &[0xFF; MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH]);
        assert_eq!(buffer, [0xFF; MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH]);
    }

    #[test]
    fn into_subfields_outlive_security_trailer_mut() {
        let mut buffer = [0u8; 8];

        let message_authentication_code = match SecurityTrailerMut::new(&mut buffer) {
            Ok(security_trailer) => security_trailer.into_message_authentication_code_mut(),
            Err(security_trailer_error) => panic!("invalid security trailer: {:?}", security_trailer_error),
        };

        message_authentication_code.copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);

        assert_eq!(buffer, [1, 2, 3, 4, 5, 6, 7, 8]);
    }
}
