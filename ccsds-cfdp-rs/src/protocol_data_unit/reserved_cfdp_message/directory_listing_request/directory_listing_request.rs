pub use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_request::DirectoryListingRequestError;

use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_request::DIRECTORY_LISTING_REQUEST_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_request::DIRECTORY_LISTING_REQUEST_MINIMUM_LENGTH;

/// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
pub struct DirectoryListingRequest<'a> {
    buffer: &'a [u8],
}

impl<'a> DirectoryListingRequest<'a> {
    /// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
    pub fn new(buffer: &'a [u8]) -> Result<Self, DirectoryListingRequestError> {
        if buffer.len() < DIRECTORY_LISTING_REQUEST_MINIMUM_LENGTH || buffer.len() > DIRECTORY_LISTING_REQUEST_MAXIMUM_LENGTH {
            return Err(DirectoryListingRequestError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.3.3.2 Directory Listing Request
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn directory_name(&self) -> Result<LengthValueObject<'a>, DirectoryListingRequestError> {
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
    pub fn directory_file_name(&self) -> Result<LengthValueObject<'a>, DirectoryListingRequestError> {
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
    pub fn into_directory_name(self) -> Result<LengthValueObject<'a>, DirectoryListingRequestError> {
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
    pub fn into_directory_file_name(self) -> Result<LengthValueObject<'a>, DirectoryListingRequestError> {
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
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_request::DirectoryListingRequestError;
    use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_request::directory_listing_request::DirectoryListingRequest;

    const OCTETS: [u8; 5] = [0x01, 0x61, 0x02, 0x62, 0x63];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let directory_listing_request = DirectoryListingRequest::new(&buffer).unwrap();

        assert_eq!(directory_listing_request.buffer(), &OCTETS);
        assert_eq!(directory_listing_request.directory_name().unwrap().value(), b"a");
        assert_eq!(directory_listing_request.directory_file_name().unwrap().value(), b"bc");
        assert_eq!(directory_listing_request.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], DirectoryListingRequestError); 2] = [
            (&[0, 1], DirectoryListingRequestError::InvalidLength),
            (&[0, 0, 0], DirectoryListingRequestError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(DirectoryListingRequest::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(DirectoryListingRequest::new(&[0u8; 0]).err(), Some(DirectoryListingRequestError::InvalidLength));
        assert_eq!(DirectoryListingRequest::new(&[0u8; 1]).err(), Some(DirectoryListingRequestError::InvalidLength));
        assert_eq!(DirectoryListingRequest::new(&[0u8; 251]).err(), Some(DirectoryListingRequestError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let directory_name = DirectoryListingRequest::new(&buffer).unwrap().into_directory_name().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(directory_name.buffer(), DirectoryListingRequest::new(&expected_buffer).unwrap().directory_name().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let directory_file_name = DirectoryListingRequest::new(&buffer).unwrap().into_directory_file_name().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(directory_file_name.buffer(), DirectoryListingRequest::new(&expected_buffer).unwrap().directory_file_name().unwrap().buffer());
        }
    }
}
