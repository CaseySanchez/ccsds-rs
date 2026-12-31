pub use crate::protocol_data_unit::type_length_value_parameter::filestore_response::FilestoreResponseError;

use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;
use crate::protocol_data_unit::type_length_value_parameter::filestore_response::FILESTORE_RESPONSE_MAXIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_parameter::filestore_response::FILESTORE_RESPONSE_MINIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_parameter::filestore_response::StatusCode;

/// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
pub struct FilestoreResponse<'a> {
    buffer: &'a [u8],
}

impl<'a> FilestoreResponse<'a> {
    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn new(buffer: &'a [u8]) -> Result<Self, FilestoreResponseError> {
        if buffer.len() < FILESTORE_RESPONSE_MINIMUM_LENGTH || buffer.len() > FILESTORE_RESPONSE_MAXIMUM_LENGTH {
            return Err(FilestoreResponseError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn validate(&self) -> Result<(), FilestoreResponseError> {
        if let Err(filestore_response_error) = self.status_code() {
            return Err(filestore_response_error);
        }

        let mut filestore_response_length = 1;

        match self.first_file_name() {
            Ok(first_file_name) => filestore_response_length += first_file_name.buffer().len(),
            Err(filestore_response_error) => return Err(filestore_response_error),
        }

        match self.second_file_name() {
            Ok(Some(second_file_name)) => filestore_response_length += second_file_name.buffer().len(),
            Ok(None) => {},
            Err(filestore_response_error) => return Err(filestore_response_error),
        }

        match self.filestore_message() {
            Ok(filestore_message) => filestore_response_length += filestore_message.buffer().len(),
            Err(filestore_response_error) => return Err(filestore_response_error),
        }

        if filestore_response_length != self.buffer.len() {
            return Err(FilestoreResponseError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn action_code(&self) -> Result<ActionCode, FilestoreResponseError> {
        let mut action_code = 0u8;

        action_code |= (self.buffer[0] & 0b1111_0000) >> 4;

        match ActionCode::try_from(action_code) {
            Ok(action_code) => Ok(action_code),
            Err(_) => Err(FilestoreResponseError::InvalidActionCode),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn status_code(&self) -> Result<StatusCode, FilestoreResponseError> {
        let action_code = match self.action_code() {
            Ok(action_code) => action_code,
            Err(filestore_response_error) => return Err(filestore_response_error),
        };

        let mut status_code = 0u8;

        status_code |= self.buffer[0] & 0b0000_1111;

        match StatusCode::decode(action_code, status_code) {
            Ok(status_code) => Ok(status_code),
            Err(_) => Err(FilestoreResponseError::InvalidStatusCode),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn first_file_name(&self) -> Result<LengthValueObject<'a>, FilestoreResponseError> {
        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        let first_file_name_buffer = match self.buffer.get(first_file_name_start..first_file_name_end) {
            Some(first_file_name_buffer) => first_file_name_buffer,
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        match LengthValueObject::new(first_file_name_buffer) {
            Ok(first_file_name) => Ok(first_file_name),
            Err(_) => Err(FilestoreResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn second_file_name(&self) -> Result<Option<LengthValueObject<'a>>, FilestoreResponseError> {
        match self.action_code() {
            Ok(action_code) if action_code.second_file_name_present() => {},
            Ok(_) => return Ok(None),
            Err(filestore_response_error) => return Err(filestore_response_error),
        }

        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreResponseError::InvalidLength),
        };
        let second_file_name_start = first_file_name_end;
        let second_file_name_end = match self.buffer.get(second_file_name_start) {
            Some(second_file_name_length) => second_file_name_start + 1 + usize::from(*second_file_name_length),
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        let second_file_name_buffer = match self.buffer.get(second_file_name_start..second_file_name_end) {
            Some(second_file_name_buffer) => second_file_name_buffer,
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        match LengthValueObject::new(second_file_name_buffer) {
            Ok(second_file_name) => Ok(Some(second_file_name)),
            Err(_) => Err(FilestoreResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn filestore_message(&self) -> Result<LengthValueObject<'a>, FilestoreResponseError> {
        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreResponseError::InvalidLength),
        };
        let second_file_name_start = first_file_name_end;
        let second_file_name_end = match self.second_file_name() {
            Ok(Some(second_file_name)) => second_file_name_start + second_file_name.buffer().len(),
            Ok(None) => second_file_name_start,
            Err(filestore_response_error) => return Err(filestore_response_error),
        };
        let filestore_message_start = second_file_name_end;
        let filestore_message_end = match self.buffer.get(filestore_message_start) {
            Some(filestore_message_length) => filestore_message_start + 1 + usize::from(*filestore_message_length),
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        let filestore_message_buffer = match self.buffer.get(filestore_message_start..filestore_message_end) {
            Some(filestore_message_buffer) => filestore_message_buffer,
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        match LengthValueObject::new(filestore_message_buffer) {
            Ok(filestore_message) => Ok(filestore_message),
            Err(_) => Err(FilestoreResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn into_first_file_name(self) -> Result<LengthValueObject<'a>, FilestoreResponseError> {
        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        let first_file_name_buffer = match self.buffer.get(first_file_name_start..first_file_name_end) {
            Some(first_file_name_buffer) => first_file_name_buffer,
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        match LengthValueObject::new(first_file_name_buffer) {
            Ok(first_file_name) => Ok(first_file_name),
            Err(_) => Err(FilestoreResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn into_second_file_name(self) -> Result<Option<LengthValueObject<'a>>, FilestoreResponseError> {
        match self.action_code() {
            Ok(action_code) if action_code.second_file_name_present() => {},
            Ok(_) => return Ok(None),
            Err(filestore_response_error) => return Err(filestore_response_error),
        }

        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreResponseError::InvalidLength),
        };
        let second_file_name_start = first_file_name_end;
        let second_file_name_end = match self.buffer.get(second_file_name_start) {
            Some(second_file_name_length) => second_file_name_start + 1 + usize::from(*second_file_name_length),
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        let second_file_name_buffer = match self.buffer.get(second_file_name_start..second_file_name_end) {
            Some(second_file_name_buffer) => second_file_name_buffer,
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        match LengthValueObject::new(second_file_name_buffer) {
            Ok(second_file_name) => Ok(Some(second_file_name)),
            Err(_) => Err(FilestoreResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn into_filestore_message(self) -> Result<LengthValueObject<'a>, FilestoreResponseError> {
        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreResponseError::InvalidLength),
        };
        let second_file_name_start = first_file_name_end;
        let second_file_name_end = match self.second_file_name() {
            Ok(Some(second_file_name)) => second_file_name_start + second_file_name.buffer().len(),
            Ok(None) => second_file_name_start,
            Err(filestore_response_error) => return Err(filestore_response_error),
        };
        let filestore_message_start = second_file_name_end;
        let filestore_message_end = match self.buffer.get(filestore_message_start) {
            Some(filestore_message_length) => filestore_message_start + 1 + usize::from(*filestore_message_length),
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        let filestore_message_buffer = match self.buffer.get(filestore_message_start..filestore_message_end) {
            Some(filestore_message_buffer) => filestore_message_buffer,
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        match LengthValueObject::new(filestore_message_buffer) {
            Ok(filestore_message) => Ok(filestore_message),
            Err(_) => Err(FilestoreResponseError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;
    use crate::protocol_data_unit::type_length_value_parameter::filestore_response::FilestoreResponseError;
    use crate::protocol_data_unit::type_length_value_parameter::filestore_response::StatusCode;
    use crate::protocol_data_unit::type_length_value_parameter::filestore_response::filestore_response::FilestoreResponse;

    const OCTETS: [u8; 7] = [0x22, 0x01, 0x61, 0x01, 0x62, 0x01, 0x63];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let filestore_response = FilestoreResponse::new(&buffer).unwrap();

        assert_eq!(filestore_response.buffer(), &OCTETS);
        assert_eq!(filestore_response.action_code(), Ok(ActionCode::RenameFile));
        assert_eq!(filestore_response.status_code(), Ok(StatusCode::NewFileNameAlreadyExists));
        assert_eq!(filestore_response.first_file_name().unwrap().value(), b"a");
        assert_eq!(filestore_response.second_file_name().unwrap().unwrap().value(), b"b");
        assert_eq!(filestore_response.filestore_message().unwrap().value(), b"c");
        assert_eq!(filestore_response.validate(), Ok(()));
    }

    #[test]
    fn reads_every_status_code() {
        for action_code in 0..=8u8 {
            for status_code in 0..=15u8 {
                let filestore_response = FilestoreResponse::new(&[(action_code << 4) | status_code, 0, 0, 0]).unwrap().status_code();

                if let Ok(filestore_response) = filestore_response {
                    assert_eq!(filestore_response.encode(ActionCode::try_from(action_code).unwrap()), Some(status_code));
                }
            }
        }

        assert_eq!(FilestoreResponse::new(&[0x71, 0, 0]).unwrap().status_code(), Err(FilestoreResponseError::InvalidStatusCode));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], FilestoreResponseError); 5] = [
            (&[0x90, 0, 0], FilestoreResponseError::InvalidActionCode),
            (&[0x04, 0, 0], FilestoreResponseError::InvalidStatusCode),
            (&[0x00, 1, 0], FilestoreResponseError::InvalidLength),
            (&[0x20, 0, 0], FilestoreResponseError::InvalidLength),
            (&[0x00, 0, 0, 0], FilestoreResponseError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(FilestoreResponse::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(FilestoreResponse::new(&[0u8; 0]).err(), Some(FilestoreResponseError::InvalidLength));
        assert_eq!(FilestoreResponse::new(&[0u8; 2]).err(), Some(FilestoreResponseError::InvalidLength));
        assert_eq!(FilestoreResponse::new(&[0u8; 256]).err(), Some(FilestoreResponseError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let first_file_name = FilestoreResponse::new(&buffer).unwrap().into_first_file_name().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(first_file_name.buffer(), FilestoreResponse::new(&expected_buffer).unwrap().first_file_name().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let second_file_name = FilestoreResponse::new(&buffer).unwrap().into_second_file_name().unwrap().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(second_file_name.buffer(), FilestoreResponse::new(&expected_buffer).unwrap().second_file_name().unwrap().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let filestore_message = FilestoreResponse::new(&buffer).unwrap().into_filestore_message().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(filestore_message.buffer(), FilestoreResponse::new(&expected_buffer).unwrap().filestore_message().unwrap().buffer());
        }
    }
}
