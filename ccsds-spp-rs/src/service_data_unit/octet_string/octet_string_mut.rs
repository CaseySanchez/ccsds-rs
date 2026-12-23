pub use crate::service_data_unit::octet_string::OctetStringError;

use crate::service_data_unit::octet_string::OCTET_STRING_MAXIMUM_LENGTH;
use crate::service_data_unit::octet_string::OCTET_STRING_MINIMUM_LENGTH;

/// CCSDS 133.0-B-2 - 3.2.3 Octet String
pub struct OctetStringMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> OctetStringMut<'a> {
    /// CCSDS 133.0-B-2 - 3.2.3 Octet String
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, OctetStringError> {
        if buffer.len() < OCTET_STRING_MINIMUM_LENGTH || buffer.len() > OCTET_STRING_MAXIMUM_LENGTH {
            return Err(OctetStringError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 3.2.3 Octet String
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 3.2.3 Octet String
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 3.2.3 Octet String
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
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

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0xDE, 0xAD];

        let mut octet_string = match OctetStringMut::new(&mut buffer) {
            Ok(octet_string) => octet_string,
            Err(octet_string_error) => panic!("invalid octet string: {:?}", octet_string_error),
        };

        assert_eq!(octet_string.buffer(), &[0xDE, 0xAD]);

        octet_string.buffer_mut().copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(octet_string.buffer(), &[0xBE, 0xEF]);
        assert_eq!(buffer, [0xBE, 0xEF]);
    }

    #[test]
    fn into_buffer_mut_outlives_octet_string_mut() {
        let mut buffer = [0xDE, 0xAD];

        let octet_string = match OctetStringMut::new(&mut buffer) {
            Ok(octet_string) => octet_string,
            Err(octet_string_error) => panic!("invalid octet string: {:?}", octet_string_error),
        };

        octet_string.into_buffer_mut().copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(buffer, [0xBE, 0xEF]);
    }
}
