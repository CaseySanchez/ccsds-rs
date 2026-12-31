pub use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_request::DirectoryListingRequestError;

use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::length_value_object::length_value_object_mut::LengthValueObjectMut;
use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_request::DIRECTORY_LISTING_REQUEST_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_request::DIRECTORY_LISTING_REQUEST_MINIMUM_LENGTH;

/// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
pub struct DirectoryListingRequestMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> DirectoryListingRequestMut<'a> {
    /// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, DirectoryListingRequestError> {
        if buffer.len() < DIRECTORY_LISTING_REQUEST_MINIMUM_LENGTH || buffer.len() > DIRECTORY_LISTING_REQUEST_MAXIMUM_LENGTH {
            return Err(DirectoryListingRequestError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
    pub fn validate(&self) -> Result<(), DirectoryListingRequestError> {
        let mut directory_listing_request_length = 0;

        match self.directory_name() {
            Ok(directory_name) => directory_listing_request_length += directory_name.buffer().len(),
            Err(directory_listing_request_error) => return Err(directory_listing_request_error),
        }

        match self.directory_file_name() {
            Ok(directory_file_name) => directory_listing_request_length += directory_file_name.buffer().len(),
            Err(directory_listing_request_error) => return Err(directory_listing_request_error),
        }

        if directory_listing_request_length != self.buffer.len() {
            return Err(DirectoryListingRequestError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
    pub fn directory_name(&self) -> Result<LengthValueObject<'_>, DirectoryListingRequestError> {
        let directory_name_start = 0;
        let directory_name_end = match self.buffer.get(directory_name_start) {
            Some(directory_name_length) => directory_name_start + 1 + usize::from(*directory_name_length),
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };

        let directory_name_buffer = match self.buffer.get(directory_name_start..directory_name_end) {
            Some(directory_name_buffer) => directory_name_buffer,
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };

        match LengthValueObject::new(directory_name_buffer) {
            Ok(directory_name) => Ok(directory_name),
            Err(_) => Err(DirectoryListingRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
    pub fn directory_name_mut(&mut self) -> Result<LengthValueObjectMut<'_>, DirectoryListingRequestError> {
        let directory_name_start = 0;
        let directory_name_end = match self.buffer.get(directory_name_start) {
            Some(directory_name_length) => directory_name_start + 1 + usize::from(*directory_name_length),
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };

        let directory_name_buffer = match self.buffer.get_mut(directory_name_start..directory_name_end) {
            Some(directory_name_buffer) => directory_name_buffer,
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };

        match LengthValueObjectMut::new(directory_name_buffer) {
            Ok(directory_name) => Ok(directory_name),
            Err(_) => Err(DirectoryListingRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
    pub fn set_directory_name(&mut self, directory_name: &[u8]) -> Result<(), DirectoryListingRequestError> {
        let directory_name_length = match u8::try_from(directory_name.len()) {
            Ok(directory_name_length) => directory_name_length,
            Err(_) => return Err(DirectoryListingRequestError::InvalidLength),
        };

        let directory_name_start = 0;
        let value_start = directory_name_start + 1;
        let value_end = value_start + directory_name.len();

        match self.buffer.get_mut(value_start..value_end) {
            Some(value) => value.copy_from_slice(directory_name),
            None => return Err(DirectoryListingRequestError::InvalidLength),
        }

        self.buffer[directory_name_start] = directory_name_length;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
    pub fn directory_file_name(&self) -> Result<LengthValueObject<'_>, DirectoryListingRequestError> {
        let directory_name_start = 0;
        let directory_name_end = match self.buffer.get(directory_name_start) {
            Some(directory_name_length) => directory_name_start + 1 + usize::from(*directory_name_length),
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };
        let directory_file_name_start = directory_name_end;
        let directory_file_name_end = match self.buffer.get(directory_file_name_start) {
            Some(directory_file_name_length) => directory_file_name_start + 1 + usize::from(*directory_file_name_length),
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };

        let directory_file_name_buffer = match self.buffer.get(directory_file_name_start..directory_file_name_end) {
            Some(directory_file_name_buffer) => directory_file_name_buffer,
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };

        match LengthValueObject::new(directory_file_name_buffer) {
            Ok(directory_file_name) => Ok(directory_file_name),
            Err(_) => Err(DirectoryListingRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
    pub fn directory_file_name_mut(&mut self) -> Result<LengthValueObjectMut<'_>, DirectoryListingRequestError> {
        let directory_name_start = 0;
        let directory_name_end = match self.buffer.get(directory_name_start) {
            Some(directory_name_length) => directory_name_start + 1 + usize::from(*directory_name_length),
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };
        let directory_file_name_start = directory_name_end;
        let directory_file_name_end = match self.buffer.get(directory_file_name_start) {
            Some(directory_file_name_length) => directory_file_name_start + 1 + usize::from(*directory_file_name_length),
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };

        let directory_file_name_buffer = match self.buffer.get_mut(directory_file_name_start..directory_file_name_end) {
            Some(directory_file_name_buffer) => directory_file_name_buffer,
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };

        match LengthValueObjectMut::new(directory_file_name_buffer) {
            Ok(directory_file_name) => Ok(directory_file_name),
            Err(_) => Err(DirectoryListingRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
    pub fn set_directory_file_name(&mut self, directory_file_name: &[u8]) -> Result<(), DirectoryListingRequestError> {
        let directory_file_name_length = match u8::try_from(directory_file_name.len()) {
            Ok(directory_file_name_length) => directory_file_name_length,
            Err(_) => return Err(DirectoryListingRequestError::InvalidLength),
        };

        let directory_name_start = 0;
        let directory_name_end = match self.buffer.get(directory_name_start) {
            Some(directory_name_length) => directory_name_start + 1 + usize::from(*directory_name_length),
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };
        let directory_file_name_start = directory_name_end;
        let value_start = directory_file_name_start + 1;
        let value_end = value_start + directory_file_name.len();

        match self.buffer.get_mut(value_start..value_end) {
            Some(value) => value.copy_from_slice(directory_file_name),
            None => return Err(DirectoryListingRequestError::InvalidLength),
        }

        self.buffer[directory_file_name_start] = directory_file_name_length;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
    pub fn into_directory_name_mut(self) -> Result<LengthValueObjectMut<'a>, DirectoryListingRequestError> {
        let directory_name_start = 0;
        let directory_name_end = match self.buffer.get(directory_name_start) {
            Some(directory_name_length) => directory_name_start + 1 + usize::from(*directory_name_length),
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };

        let buffer = self.buffer;

        let directory_name_buffer = match buffer.get_mut(directory_name_start..directory_name_end) {
            Some(directory_name_buffer) => directory_name_buffer,
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };

        match LengthValueObjectMut::new(directory_name_buffer) {
            Ok(directory_name) => Ok(directory_name),
            Err(_) => Err(DirectoryListingRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
    pub fn into_directory_file_name_mut(self) -> Result<LengthValueObjectMut<'a>, DirectoryListingRequestError> {
        let directory_name_start = 0;
        let directory_name_end = match self.buffer.get(directory_name_start) {
            Some(directory_name_length) => directory_name_start + 1 + usize::from(*directory_name_length),
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };
        let directory_file_name_start = directory_name_end;
        let directory_file_name_end = match self.buffer.get(directory_file_name_start) {
            Some(directory_file_name_length) => directory_file_name_start + 1 + usize::from(*directory_file_name_length),
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };

        let buffer = self.buffer;

        let directory_file_name_buffer = match buffer.get_mut(directory_file_name_start..directory_file_name_end) {
            Some(directory_file_name_buffer) => directory_file_name_buffer,
            None => return Err(DirectoryListingRequestError::InvalidLength),
        };

        match LengthValueObjectMut::new(directory_file_name_buffer) {
            Ok(directory_file_name) => Ok(directory_file_name),
            Err(_) => Err(DirectoryListingRequestError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_request::DirectoryListingRequestError;
    use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_request::directory_listing_request_mut::DirectoryListingRequestMut;

    const OCTETS: [u8; 5] = [0x01, 0x61, 0x02, 0x62, 0x63];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let directory_listing_request = DirectoryListingRequestMut::new(&mut buffer).unwrap();

        assert_eq!(directory_listing_request.buffer(), &OCTETS);
        assert_eq!(directory_listing_request.directory_name().unwrap().value(), b"a");
        assert_eq!(directory_listing_request.directory_file_name().unwrap().value(), b"bc");
        assert_eq!(directory_listing_request.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&mut [u8], DirectoryListingRequestError); 2] = [
            (&mut [0, 1], DirectoryListingRequestError::InvalidLength),
            (&mut [0, 0, 0], DirectoryListingRequestError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(DirectoryListingRequestMut::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(DirectoryListingRequestMut::new(&mut [0u8; 0]).err(), Some(DirectoryListingRequestError::InvalidLength));
        assert_eq!(DirectoryListingRequestMut::new(&mut [0u8; 1]).err(), Some(DirectoryListingRequestError::InvalidLength));
        assert_eq!(DirectoryListingRequestMut::new(&mut [0u8; 251]).err(), Some(DirectoryListingRequestError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 5];
        let mut directory_listing_request = DirectoryListingRequestMut::new(&mut buffer).unwrap();

        directory_listing_request.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(directory_listing_request.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 5];
        let mut directory_listing_request = DirectoryListingRequestMut::new(&mut buffer).unwrap();

        assert_eq!(directory_listing_request.set_directory_name(b"a"), Ok(()));
        assert_eq!(directory_listing_request.set_directory_file_name(b"bc"), Ok(()));
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let directory_name = DirectoryListingRequestMut::new(&mut buffer).unwrap().into_directory_name_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(directory_name.buffer(), DirectoryListingRequestMut::new(&mut expected_buffer).unwrap().directory_name().unwrap().buffer());
        }

        {
            let mut buffer = OCTETS;
            let directory_file_name = DirectoryListingRequestMut::new(&mut buffer).unwrap().into_directory_file_name_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(directory_file_name.buffer(), DirectoryListingRequestMut::new(&mut expected_buffer).unwrap().directory_file_name().unwrap().buffer());
        }
    }
}
