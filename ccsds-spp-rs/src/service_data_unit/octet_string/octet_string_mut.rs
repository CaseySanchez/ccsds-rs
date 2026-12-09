pub use crate::service_data_unit::octet_string::OctetStringError;

use crate::service_data_unit::octet_string::OCTET_STRING_MINIMUM_LENGTH;
use crate::service_data_unit::octet_string::OCTET_STRING_MAXIMUM_LENGTH;

/// CCSDS 133.0-B-2 - 3.2.3 Octet String
pub struct OctetStringMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> OctetStringMut<'a> {
    /// CCSDS 133.0-B-2 - 3.2.3 Octet String
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, OctetStringError> {
        if buffer.len() < OCTET_STRING_MINIMUM_LENGTH || buffer.len() > OCTET_STRING_MAXIMUM_LENGTH {
            return Err(OctetStringError::InvalidLength);
        }

        Ok(Self { buffer })
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::octet_string::OctetStringError;
    use crate::service_data_unit::octet_string::octet_string_mut::OctetStringMut;

    #[test]
    fn accepts_minimum_length() {
        let mut buffer = [0x00; 1];

        assert!(OctetStringMut::new(&mut buffer).is_ok());
    }

    #[test]
    fn accepts_maximum_length() {
        let mut buffer = [0x00; 65536];

        assert!(OctetStringMut::new(&mut buffer).is_ok());
    }

    #[test]
    fn rejects_empty_buffer() {
        let mut buffer: [u8; 0] = [];

        assert_eq!(OctetStringMut::new(&mut buffer).err(), Some(OctetStringError::InvalidLength));
    }

    #[test]
    fn rejects_oversized_buffer() {
        let mut buffer = [0x00; 65537];

        assert_eq!(OctetStringMut::new(&mut buffer).err(), Some(OctetStringError::InvalidLength));
    }
}
