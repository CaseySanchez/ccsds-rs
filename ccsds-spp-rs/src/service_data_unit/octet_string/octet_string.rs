pub use crate::service_data_unit::octet_string::OctetStringError;

use crate::service_data_unit::octet_string::OCTET_STRING_MINIMUM_LENGTH;
use crate::service_data_unit::octet_string::OCTET_STRING_MAXIMUM_LENGTH;

/// CCSDS 133.0-B-2 - 3.2.3 Octet String
pub struct OctetString<'a> {
    pub buffer: &'a [u8],
}

impl<'a> OctetString<'a> {
    /// CCSDS 133.0-B-2 - 3.2.3 Octet String
    pub fn new(buffer: &'a [u8]) -> Result<Self, OctetStringError> {
        if buffer.len() < OCTET_STRING_MINIMUM_LENGTH || buffer.len() > OCTET_STRING_MAXIMUM_LENGTH {
            return Err(OctetStringError::InvalidLength);
        }

        Ok(Self { buffer })
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::octet_string::OctetStringError;
    use crate::service_data_unit::octet_string::octet_string::OctetString;

    #[test]
    fn accepts_minimum_length() {
        let buffer = [0x00; 1];

        assert!(OctetString::new(&buffer).is_ok());
    }

    #[test]
    fn accepts_maximum_length() {
        let buffer = [0x00; 65536];

        assert!(OctetString::new(&buffer).is_ok());
    }

    #[test]
    fn rejects_empty_buffer() {
        let buffer: [u8; 0] = [];

        assert_eq!(OctetString::new(&buffer).err(), Some(OctetStringError::InvalidLength));
    }

    #[test]
    fn rejects_oversized_buffer() {
        let buffer = [0x00; 65537];

        assert_eq!(OctetString::new(&buffer).err(), Some(OctetStringError::InvalidLength));
    }
}
