pub use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_response::DirectoryListingResponseError;

use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::length_value_object::length_value_object_mut::LengthValueObjectMut;
use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_response::DIRECTORY_LISTING_RESPONSE_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_response::DIRECTORY_LISTING_RESPONSE_MINIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_response::ListingResponseCode;

/// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
pub struct DirectoryListingResponseMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> DirectoryListingResponseMut<'a> {
    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, DirectoryListingResponseError> {
        if buffer.len() < DIRECTORY_LISTING_RESPONSE_MINIMUM_LENGTH || buffer.len() > DIRECTORY_LISTING_RESPONSE_MAXIMUM_LENGTH {
            return Err(DirectoryListingResponseError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn validate(&self) -> Result<(), DirectoryListingResponseError> {
        if self.spare() != 0 {
            return Err(DirectoryListingResponseError::InvalidSpare);
        }

        let mut directory_listing_response_length = 1;

        match self.directory_name() {
            Ok(directory_name) => directory_listing_response_length += directory_name.buffer().len(),
            Err(directory_listing_response_error) => return Err(directory_listing_response_error),
        }

        match self.directory_file_name() {
            Ok(directory_file_name) => directory_listing_response_length += directory_file_name.buffer().len(),
            Err(directory_listing_response_error) => return Err(directory_listing_response_error),
        }

        if directory_listing_response_length != self.buffer.len() {
            return Err(DirectoryListingResponseError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn listing_response_code(&self) -> ListingResponseCode {
        let mut listing_response_code = 0u8;

        listing_response_code |= (self.buffer[0] & 0b1000_0000) >> 7;

        match ListingResponseCode::try_from(listing_response_code) {
            Ok(listing_response_code) => listing_response_code,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn set_listing_response_code(&mut self, listing_response_code: ListingResponseCode) {
        self.buffer[0] = (self.buffer[0] & 0b0111_1111) | (u8::from(listing_response_code) << 7);
    }

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn spare(&self) -> u8 {
        let mut spare = 0u8;

        spare |= self.buffer[0] & 0b0111_1111;

        spare
    }

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn directory_name(&self) -> Result<LengthValueObject<'_>, DirectoryListingResponseError> {
        let directory_name_start = 1;
        let directory_name_end = match self.buffer.get(directory_name_start) {
            Some(directory_name_length) => directory_name_start + 1 + usize::from(*directory_name_length),
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };

        let directory_name_buffer = match self.buffer.get(directory_name_start..directory_name_end) {
            Some(directory_name_buffer) => directory_name_buffer,
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };

        match LengthValueObject::new(directory_name_buffer) {
            Ok(directory_name) => Ok(directory_name),
            Err(_) => Err(DirectoryListingResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn directory_name_mut(&mut self) -> Result<LengthValueObjectMut<'_>, DirectoryListingResponseError> {
        let directory_name_start = 1;
        let directory_name_end = match self.buffer.get(directory_name_start) {
            Some(directory_name_length) => directory_name_start + 1 + usize::from(*directory_name_length),
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };

        let directory_name_buffer = match self.buffer.get_mut(directory_name_start..directory_name_end) {
            Some(directory_name_buffer) => directory_name_buffer,
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };

        match LengthValueObjectMut::new(directory_name_buffer) {
            Ok(directory_name) => Ok(directory_name),
            Err(_) => Err(DirectoryListingResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn set_directory_name(&mut self, directory_name: &[u8]) -> Result<(), DirectoryListingResponseError> {
        let directory_name_length = match u8::try_from(directory_name.len()) {
            Ok(directory_name_length) => directory_name_length,
            Err(_) => return Err(DirectoryListingResponseError::InvalidLength),
        };

        let directory_name_start = 1;
        let value_start = directory_name_start + 1;
        let value_end = value_start + directory_name.len();

        match self.buffer.get_mut(value_start..value_end) {
            Some(value) => value.copy_from_slice(directory_name),
            None => return Err(DirectoryListingResponseError::InvalidLength),
        }

        self.buffer[directory_name_start] = directory_name_length;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn directory_file_name(&self) -> Result<LengthValueObject<'_>, DirectoryListingResponseError> {
        let directory_name_start = 1;
        let directory_name_end = match self.buffer.get(directory_name_start) {
            Some(directory_name_length) => directory_name_start + 1 + usize::from(*directory_name_length),
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };
        let directory_file_name_start = directory_name_end;
        let directory_file_name_end = match self.buffer.get(directory_file_name_start) {
            Some(directory_file_name_length) => directory_file_name_start + 1 + usize::from(*directory_file_name_length),
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };

        let directory_file_name_buffer = match self.buffer.get(directory_file_name_start..directory_file_name_end) {
            Some(directory_file_name_buffer) => directory_file_name_buffer,
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };

        match LengthValueObject::new(directory_file_name_buffer) {
            Ok(directory_file_name) => Ok(directory_file_name),
            Err(_) => Err(DirectoryListingResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn directory_file_name_mut(&mut self) -> Result<LengthValueObjectMut<'_>, DirectoryListingResponseError> {
        let directory_name_start = 1;
        let directory_name_end = match self.buffer.get(directory_name_start) {
            Some(directory_name_length) => directory_name_start + 1 + usize::from(*directory_name_length),
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };
        let directory_file_name_start = directory_name_end;
        let directory_file_name_end = match self.buffer.get(directory_file_name_start) {
            Some(directory_file_name_length) => directory_file_name_start + 1 + usize::from(*directory_file_name_length),
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };

        let directory_file_name_buffer = match self.buffer.get_mut(directory_file_name_start..directory_file_name_end) {
            Some(directory_file_name_buffer) => directory_file_name_buffer,
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };

        match LengthValueObjectMut::new(directory_file_name_buffer) {
            Ok(directory_file_name) => Ok(directory_file_name),
            Err(_) => Err(DirectoryListingResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn set_directory_file_name(&mut self, directory_file_name: &[u8]) -> Result<(), DirectoryListingResponseError> {
        let directory_file_name_length = match u8::try_from(directory_file_name.len()) {
            Ok(directory_file_name_length) => directory_file_name_length,
            Err(_) => return Err(DirectoryListingResponseError::InvalidLength),
        };

        let directory_name_start = 1;
        let directory_name_end = match self.buffer.get(directory_name_start) {
            Some(directory_name_length) => directory_name_start + 1 + usize::from(*directory_name_length),
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };
        let directory_file_name_start = directory_name_end;
        let value_start = directory_file_name_start + 1;
        let value_end = value_start + directory_file_name.len();

        match self.buffer.get_mut(value_start..value_end) {
            Some(value) => value.copy_from_slice(directory_file_name),
            None => return Err(DirectoryListingResponseError::InvalidLength),
        }

        self.buffer[directory_file_name_start] = directory_file_name_length;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn into_directory_name_mut(self) -> Result<LengthValueObjectMut<'a>, DirectoryListingResponseError> {
        let directory_name_start = 1;
        let directory_name_end = match self.buffer.get(directory_name_start) {
            Some(directory_name_length) => directory_name_start + 1 + usize::from(*directory_name_length),
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };

        let buffer = self.buffer;

        let directory_name_buffer = match buffer.get_mut(directory_name_start..directory_name_end) {
            Some(directory_name_buffer) => directory_name_buffer,
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };

        match LengthValueObjectMut::new(directory_name_buffer) {
            Ok(directory_name) => Ok(directory_name),
            Err(_) => Err(DirectoryListingResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    pub fn into_directory_file_name_mut(self) -> Result<LengthValueObjectMut<'a>, DirectoryListingResponseError> {
        let directory_name_start = 1;
        let directory_name_end = match self.buffer.get(directory_name_start) {
            Some(directory_name_length) => directory_name_start + 1 + usize::from(*directory_name_length),
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };
        let directory_file_name_start = directory_name_end;
        let directory_file_name_end = match self.buffer.get(directory_file_name_start) {
            Some(directory_file_name_length) => directory_file_name_start + 1 + usize::from(*directory_file_name_length),
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };

        let buffer = self.buffer;

        let directory_file_name_buffer = match buffer.get_mut(directory_file_name_start..directory_file_name_end) {
            Some(directory_file_name_buffer) => directory_file_name_buffer,
            None => return Err(DirectoryListingResponseError::InvalidLength),
        };

        match LengthValueObjectMut::new(directory_file_name_buffer) {
            Ok(directory_file_name) => Ok(directory_file_name),
            Err(_) => Err(DirectoryListingResponseError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_response::DirectoryListingResponseError;
    use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_response::ListingResponseCode;
    use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_response::directory_listing_response_mut::DirectoryListingResponseMut;

    const OCTETS: [u8; 6] = [0x80, 0x01, 0x61, 0x02, 0x62, 0x63];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let directory_listing_response = DirectoryListingResponseMut::new(&mut buffer).unwrap();

        assert_eq!(directory_listing_response.buffer(), &OCTETS);
        assert_eq!(directory_listing_response.listing_response_code(), ListingResponseCode::Unsuccessful);
        assert_eq!(directory_listing_response.spare(), 0);
        assert_eq!(directory_listing_response.directory_name().unwrap().value(), b"a");
        assert_eq!(directory_listing_response.directory_file_name().unwrap().value(), b"bc");
        assert_eq!(directory_listing_response.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&mut [u8], DirectoryListingResponseError); 3] = [
            (&mut [1, 0, 0], DirectoryListingResponseError::InvalidSpare),
            (&mut [0, 0, 1], DirectoryListingResponseError::InvalidLength),
            (&mut [0, 0, 0, 0], DirectoryListingResponseError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(DirectoryListingResponseMut::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(DirectoryListingResponseMut::new(&mut [0u8; 0]).err(), Some(DirectoryListingResponseError::InvalidLength));
        assert_eq!(DirectoryListingResponseMut::new(&mut [0u8; 2]).err(), Some(DirectoryListingResponseError::InvalidLength));
        assert_eq!(DirectoryListingResponseMut::new(&mut [0u8; 251]).err(), Some(DirectoryListingResponseError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 6];
        let mut directory_listing_response = DirectoryListingResponseMut::new(&mut buffer).unwrap();

        directory_listing_response.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(directory_listing_response.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 6];
        let mut directory_listing_response = DirectoryListingResponseMut::new(&mut buffer).unwrap();

        directory_listing_response.set_listing_response_code(ListingResponseCode::Unsuccessful);
        assert_eq!(directory_listing_response.set_directory_name(b"a"), Ok(()));
        assert_eq!(directory_listing_response.set_directory_file_name(b"bc"), Ok(()));
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let directory_name = DirectoryListingResponseMut::new(&mut buffer).unwrap().into_directory_name_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(directory_name.buffer(), DirectoryListingResponseMut::new(&mut expected_buffer).unwrap().directory_name().unwrap().buffer());
        }

        {
            let mut buffer = OCTETS;
            let directory_file_name = DirectoryListingResponseMut::new(&mut buffer).unwrap().into_directory_file_name_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(directory_file_name.buffer(), DirectoryListingResponseMut::new(&mut expected_buffer).unwrap().directory_file_name().unwrap().buffer());
        }
    }
}
