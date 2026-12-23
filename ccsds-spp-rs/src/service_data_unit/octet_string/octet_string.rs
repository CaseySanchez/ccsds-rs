pub use crate::service_data_unit::octet_string::OctetStringError;

use crate::service_data_unit::octet_string::OCTET_STRING_MAXIMUM_LENGTH;
use crate::service_data_unit::octet_string::OCTET_STRING_MINIMUM_LENGTH;

/// CCSDS 133.0-B-2 - 3.2.3 Octet String
pub struct OctetString<'a> {
    buffer: &'a [u8],
}

impl<'a> OctetString<'a> {
    /// CCSDS 133.0-B-2 - 3.2.3 Octet String
    pub fn new(buffer: &'a [u8]) -> Result<Self, OctetStringError> {
        if buffer.len() < OCTET_STRING_MINIMUM_LENGTH || buffer.len() > OCTET_STRING_MAXIMUM_LENGTH {
            return Err(OctetStringError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 3.2.3 Octet String
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 3.2.3 Octet String
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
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

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xDE, 0xAD];

        let octets = match OctetString::new(&buffer) {
            Ok(octet_string) => octet_string.buffer(),
            Err(octet_string_error) => panic!("invalid octet string: {:?}", octet_string_error),
        };

        assert_eq!(octets, &[0xDE, 0xAD]);
    }

    #[test]
    fn into_buffer_outlives_octet_string() {
        let buffer = [0xDE, 0xAD];

        let octets = match OctetString::new(&buffer) {
            Ok(octet_string) => octet_string.into_buffer(),
            Err(octet_string_error) => panic!("invalid octet string: {:?}", octet_string_error),
        };

        assert_eq!(octets, &[0xDE, 0xAD]);
    }
}
