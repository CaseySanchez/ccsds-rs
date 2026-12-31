pub use crate::protocol_data_unit::type_length_value_parameter::filestore_response::FilestoreResponseError;

use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::length_value_object::length_value_object_mut::LengthValueObjectMut;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;
use crate::protocol_data_unit::type_length_value_parameter::filestore_response::FILESTORE_RESPONSE_MAXIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_parameter::filestore_response::FILESTORE_RESPONSE_MINIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_parameter::filestore_response::StatusCode;

/// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
pub struct FilestoreResponseMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> FilestoreResponseMut<'a> {
    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, FilestoreResponseError> {
        if buffer.len() < FILESTORE_RESPONSE_MINIMUM_LENGTH || buffer.len() > FILESTORE_RESPONSE_MAXIMUM_LENGTH {
            return Err(FilestoreResponseError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_action_code(&mut self, action_code: ActionCode) {
        self.buffer[0] = (self.buffer[0] & 0b0000_1111) | (u8::from(action_code) << 4);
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
    pub fn set_status_code(&mut self, status_code: StatusCode) -> Result<(), FilestoreResponseError> {
        let action_code = match self.action_code() {
            Ok(action_code) => action_code,
            Err(filestore_response_error) => return Err(filestore_response_error),
        };

        match status_code.encode(action_code) {
            Some(status_code) => {
                self.buffer[0] = (self.buffer[0] & 0b1111_0000) | status_code;

                Ok(())
            },
            None => Err(FilestoreResponseError::InvalidStatusCode),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn first_file_name(&self) -> Result<LengthValueObject<'_>, FilestoreResponseError> {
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
    pub fn first_file_name_mut(&mut self) -> Result<LengthValueObjectMut<'_>, FilestoreResponseError> {
        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        let first_file_name_buffer = match self.buffer.get_mut(first_file_name_start..first_file_name_end) {
            Some(first_file_name_buffer) => first_file_name_buffer,
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        match LengthValueObjectMut::new(first_file_name_buffer) {
            Ok(first_file_name) => Ok(first_file_name),
            Err(_) => Err(FilestoreResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn set_first_file_name(&mut self, first_file_name: &[u8]) -> Result<(), FilestoreResponseError> {
        let first_file_name_length = match u8::try_from(first_file_name.len()) {
            Ok(first_file_name_length) => first_file_name_length,
            Err(_) => return Err(FilestoreResponseError::InvalidLength),
        };

        let first_file_name_start = 1;
        let value_start = first_file_name_start + 1;
        let value_end = value_start + first_file_name.len();

        match self.buffer.get_mut(value_start..value_end) {
            Some(value) => value.copy_from_slice(first_file_name),
            None => return Err(FilestoreResponseError::InvalidLength),
        }

        self.buffer[first_file_name_start] = first_file_name_length;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn second_file_name(&self) -> Result<Option<LengthValueObject<'_>>, FilestoreResponseError> {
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
    pub fn second_file_name_mut(&mut self) -> Result<Option<LengthValueObjectMut<'_>>, FilestoreResponseError> {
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

        let second_file_name_buffer = match self.buffer.get_mut(second_file_name_start..second_file_name_end) {
            Some(second_file_name_buffer) => second_file_name_buffer,
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        match LengthValueObjectMut::new(second_file_name_buffer) {
            Ok(second_file_name) => Ok(Some(second_file_name)),
            Err(_) => Err(FilestoreResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn set_second_file_name(&mut self, second_file_name: &[u8]) -> Result<(), FilestoreResponseError> {
        let second_file_name_length = match u8::try_from(second_file_name.len()) {
            Ok(second_file_name_length) => second_file_name_length,
            Err(_) => return Err(FilestoreResponseError::InvalidLength),
        };

        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreResponseError::InvalidLength),
        };
        let second_file_name_start = first_file_name_end;
        let value_start = second_file_name_start + 1;
        let value_end = value_start + second_file_name.len();

        match self.buffer.get_mut(value_start..value_end) {
            Some(value) => value.copy_from_slice(second_file_name),
            None => return Err(FilestoreResponseError::InvalidLength),
        }

        self.buffer[second_file_name_start] = second_file_name_length;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn filestore_message(&self) -> Result<LengthValueObject<'_>, FilestoreResponseError> {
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
    pub fn filestore_message_mut(&mut self) -> Result<LengthValueObjectMut<'_>, FilestoreResponseError> {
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

        let filestore_message_buffer = match self.buffer.get_mut(filestore_message_start..filestore_message_end) {
            Some(filestore_message_buffer) => filestore_message_buffer,
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        match LengthValueObjectMut::new(filestore_message_buffer) {
            Ok(filestore_message) => Ok(filestore_message),
            Err(_) => Err(FilestoreResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn set_filestore_message(&mut self, filestore_message: &[u8]) -> Result<(), FilestoreResponseError> {
        let filestore_message_length = match u8::try_from(filestore_message.len()) {
            Ok(filestore_message_length) => filestore_message_length,
            Err(_) => return Err(FilestoreResponseError::InvalidLength),
        };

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
        let value_start = filestore_message_start + 1;
        let value_end = value_start + filestore_message.len();

        match self.buffer.get_mut(value_start..value_end) {
            Some(value) => value.copy_from_slice(filestore_message),
            None => return Err(FilestoreResponseError::InvalidLength),
        }

        self.buffer[filestore_message_start] = filestore_message_length;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn into_first_file_name_mut(self) -> Result<LengthValueObjectMut<'a>, FilestoreResponseError> {
        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        let buffer = self.buffer;

        let first_file_name_buffer = match buffer.get_mut(first_file_name_start..first_file_name_end) {
            Some(first_file_name_buffer) => first_file_name_buffer,
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        match LengthValueObjectMut::new(first_file_name_buffer) {
            Ok(first_file_name) => Ok(first_file_name),
            Err(_) => Err(FilestoreResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn into_second_file_name_mut(self) -> Result<Option<LengthValueObjectMut<'a>>, FilestoreResponseError> {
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

        let buffer = self.buffer;

        let second_file_name_buffer = match buffer.get_mut(second_file_name_start..second_file_name_end) {
            Some(second_file_name_buffer) => second_file_name_buffer,
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        match LengthValueObjectMut::new(second_file_name_buffer) {
            Ok(second_file_name) => Ok(Some(second_file_name)),
            Err(_) => Err(FilestoreResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn into_filestore_message_mut(self) -> Result<LengthValueObjectMut<'a>, FilestoreResponseError> {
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

        let buffer = self.buffer;

        let filestore_message_buffer = match buffer.get_mut(filestore_message_start..filestore_message_end) {
            Some(filestore_message_buffer) => filestore_message_buffer,
            None => return Err(FilestoreResponseError::InvalidLength),
        };

        match LengthValueObjectMut::new(filestore_message_buffer) {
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
    use crate::protocol_data_unit::type_length_value_parameter::filestore_response::filestore_response_mut::FilestoreResponseMut;

    const OCTETS: [u8; 7] = [0x22, 0x01, 0x61, 0x01, 0x62, 0x01, 0x63];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let filestore_response = FilestoreResponseMut::new(&mut buffer).unwrap();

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
                let filestore_response = FilestoreResponseMut::new(&mut [(action_code << 4) | status_code, 0, 0, 0]).unwrap().status_code();

                if let Ok(filestore_response) = filestore_response {
                    assert_eq!(filestore_response.encode(ActionCode::try_from(action_code).unwrap()), Some(status_code));
                }
            }
        }

        assert_eq!(FilestoreResponseMut::new(&mut [0x71, 0, 0]).unwrap().status_code(), Err(FilestoreResponseError::InvalidStatusCode));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&mut [u8], FilestoreResponseError); 5] = [
            (&mut [0x90, 0, 0], FilestoreResponseError::InvalidActionCode),
            (&mut [0x04, 0, 0], FilestoreResponseError::InvalidStatusCode),
            (&mut [0x00, 1, 0], FilestoreResponseError::InvalidLength),
            (&mut [0x20, 0, 0], FilestoreResponseError::InvalidLength),
            (&mut [0x00, 0, 0, 0], FilestoreResponseError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(FilestoreResponseMut::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(FilestoreResponseMut::new(&mut [0u8; 0]).err(), Some(FilestoreResponseError::InvalidLength));
        assert_eq!(FilestoreResponseMut::new(&mut [0u8; 2]).err(), Some(FilestoreResponseError::InvalidLength));
        assert_eq!(FilestoreResponseMut::new(&mut [0u8; 256]).err(), Some(FilestoreResponseError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 7];
        let mut filestore_response = FilestoreResponseMut::new(&mut buffer).unwrap();

        filestore_response.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(filestore_response.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 7];
        let mut filestore_response = FilestoreResponseMut::new(&mut buffer).unwrap();

        filestore_response.set_action_code(ActionCode::RenameFile);
        assert_eq!(filestore_response.set_status_code(StatusCode::AppendNotAllowed), Err(FilestoreResponseError::InvalidStatusCode));
        assert_eq!(filestore_response.set_status_code(StatusCode::NewFileNameAlreadyExists), Ok(()));
        assert_eq!(filestore_response.set_first_file_name(b"a"), Ok(()));
        assert_eq!(filestore_response.set_second_file_name(b"b"), Ok(()));
        assert_eq!(filestore_response.set_filestore_message(b"xx"), Err(FilestoreResponseError::InvalidLength));
        assert_eq!(filestore_response.set_filestore_message(b"x"), Ok(()));
        filestore_response.filestore_message_mut().unwrap().value_mut().copy_from_slice(b"c");
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let first_file_name = FilestoreResponseMut::new(&mut buffer).unwrap().into_first_file_name_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(first_file_name.buffer(), FilestoreResponseMut::new(&mut expected_buffer).unwrap().first_file_name().unwrap().buffer());
        }

        {
            let mut buffer = OCTETS;
            let second_file_name = FilestoreResponseMut::new(&mut buffer).unwrap().into_second_file_name_mut().unwrap().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(second_file_name.buffer(), FilestoreResponseMut::new(&mut expected_buffer).unwrap().second_file_name().unwrap().unwrap().buffer());
        }

        {
            let mut buffer = OCTETS;
            let filestore_message = FilestoreResponseMut::new(&mut buffer).unwrap().into_filestore_message_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(filestore_message.buffer(), FilestoreResponseMut::new(&mut expected_buffer).unwrap().filestore_message().unwrap().buffer());
        }
    }
}
