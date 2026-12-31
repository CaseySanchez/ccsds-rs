pub use crate::protocol_data_unit::type_length_value_parameter::filestore_request::FilestoreRequestError;

use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::length_value_object::length_value_object_mut::LengthValueObjectMut;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::FILESTORE_REQUEST_MAXIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::FILESTORE_REQUEST_MINIMUM_LENGTH;

/// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
pub struct FilestoreRequestMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> FilestoreRequestMut<'a> {
    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, FilestoreRequestError> {
        if buffer.len() < FILESTORE_REQUEST_MINIMUM_LENGTH || buffer.len() > FILESTORE_REQUEST_MAXIMUM_LENGTH {
            return Err(FilestoreRequestError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn validate(&self) -> Result<(), FilestoreRequestError> {
        if self.spare() != 0 {
            return Err(FilestoreRequestError::InvalidSpare);
        }

        let mut filestore_request_length = 1;

        match self.first_file_name() {
            Ok(first_file_name) => filestore_request_length += first_file_name.buffer().len(),
            Err(filestore_request_error) => return Err(filestore_request_error),
        }

        match self.second_file_name() {
            Ok(Some(second_file_name)) => filestore_request_length += second_file_name.buffer().len(),
            Ok(None) => {},
            Err(filestore_request_error) => return Err(filestore_request_error),
        }

        if filestore_request_length != self.buffer.len() {
            return Err(FilestoreRequestError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn action_code(&self) -> Result<ActionCode, FilestoreRequestError> {
        let mut action_code = 0u8;

        action_code |= (self.buffer[0] & 0b1111_0000) >> 4;

        match ActionCode::try_from(action_code) {
            Ok(action_code) => Ok(action_code),
            Err(_) => Err(FilestoreRequestError::InvalidActionCode),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn set_action_code(&mut self, action_code: ActionCode) {
        self.buffer[0] = (self.buffer[0] & 0b0000_1111) | (u8::from(action_code) << 4);
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn spare(&self) -> u8 {
        let mut spare = 0u8;

        spare |= self.buffer[0] & 0b0000_1111;

        spare
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn first_file_name(&self) -> Result<LengthValueObject<'_>, FilestoreRequestError> {
        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreRequestError::InvalidLength),
        };

        let first_file_name_buffer = match self.buffer.get(first_file_name_start..first_file_name_end) {
            Some(first_file_name_buffer) => first_file_name_buffer,
            None => return Err(FilestoreRequestError::InvalidLength),
        };

        match LengthValueObject::new(first_file_name_buffer) {
            Ok(first_file_name) => Ok(first_file_name),
            Err(_) => Err(FilestoreRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn first_file_name_mut(&mut self) -> Result<LengthValueObjectMut<'_>, FilestoreRequestError> {
        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreRequestError::InvalidLength),
        };

        let first_file_name_buffer = match self.buffer.get_mut(first_file_name_start..first_file_name_end) {
            Some(first_file_name_buffer) => first_file_name_buffer,
            None => return Err(FilestoreRequestError::InvalidLength),
        };

        match LengthValueObjectMut::new(first_file_name_buffer) {
            Ok(first_file_name) => Ok(first_file_name),
            Err(_) => Err(FilestoreRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn set_first_file_name(&mut self, first_file_name: &[u8]) -> Result<(), FilestoreRequestError> {
        let first_file_name_length = match u8::try_from(first_file_name.len()) {
            Ok(first_file_name_length) => first_file_name_length,
            Err(_) => return Err(FilestoreRequestError::InvalidLength),
        };

        let first_file_name_start = 1;
        let value_start = first_file_name_start + 1;
        let value_end = value_start + first_file_name.len();

        match self.buffer.get_mut(value_start..value_end) {
            Some(value) => value.copy_from_slice(first_file_name),
            None => return Err(FilestoreRequestError::InvalidLength),
        }

        self.buffer[first_file_name_start] = first_file_name_length;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn second_file_name(&self) -> Result<Option<LengthValueObject<'_>>, FilestoreRequestError> {
        match self.action_code() {
            Ok(action_code) if action_code.second_file_name_present() => {},
            Ok(_) => return Ok(None),
            Err(filestore_request_error) => return Err(filestore_request_error),
        }

        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreRequestError::InvalidLength),
        };
        let second_file_name_start = first_file_name_end;
        let second_file_name_end = match self.buffer.get(second_file_name_start) {
            Some(second_file_name_length) => second_file_name_start + 1 + usize::from(*second_file_name_length),
            None => return Err(FilestoreRequestError::InvalidLength),
        };

        let second_file_name_buffer = match self.buffer.get(second_file_name_start..second_file_name_end) {
            Some(second_file_name_buffer) => second_file_name_buffer,
            None => return Err(FilestoreRequestError::InvalidLength),
        };

        match LengthValueObject::new(second_file_name_buffer) {
            Ok(second_file_name) => Ok(Some(second_file_name)),
            Err(_) => Err(FilestoreRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn second_file_name_mut(&mut self) -> Result<Option<LengthValueObjectMut<'_>>, FilestoreRequestError> {
        match self.action_code() {
            Ok(action_code) if action_code.second_file_name_present() => {},
            Ok(_) => return Ok(None),
            Err(filestore_request_error) => return Err(filestore_request_error),
        }

        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreRequestError::InvalidLength),
        };
        let second_file_name_start = first_file_name_end;
        let second_file_name_end = match self.buffer.get(second_file_name_start) {
            Some(second_file_name_length) => second_file_name_start + 1 + usize::from(*second_file_name_length),
            None => return Err(FilestoreRequestError::InvalidLength),
        };

        let second_file_name_buffer = match self.buffer.get_mut(second_file_name_start..second_file_name_end) {
            Some(second_file_name_buffer) => second_file_name_buffer,
            None => return Err(FilestoreRequestError::InvalidLength),
        };

        match LengthValueObjectMut::new(second_file_name_buffer) {
            Ok(second_file_name) => Ok(Some(second_file_name)),
            Err(_) => Err(FilestoreRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn set_second_file_name(&mut self, second_file_name: &[u8]) -> Result<(), FilestoreRequestError> {
        let second_file_name_length = match u8::try_from(second_file_name.len()) {
            Ok(second_file_name_length) => second_file_name_length,
            Err(_) => return Err(FilestoreRequestError::InvalidLength),
        };

        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreRequestError::InvalidLength),
        };
        let second_file_name_start = first_file_name_end;
        let value_start = second_file_name_start + 1;
        let value_end = value_start + second_file_name.len();

        match self.buffer.get_mut(value_start..value_end) {
            Some(value) => value.copy_from_slice(second_file_name),
            None => return Err(FilestoreRequestError::InvalidLength),
        }

        self.buffer[second_file_name_start] = second_file_name_length;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn into_first_file_name_mut(self) -> Result<LengthValueObjectMut<'a>, FilestoreRequestError> {
        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreRequestError::InvalidLength),
        };

        let buffer = self.buffer;

        let first_file_name_buffer = match buffer.get_mut(first_file_name_start..first_file_name_end) {
            Some(first_file_name_buffer) => first_file_name_buffer,
            None => return Err(FilestoreRequestError::InvalidLength),
        };

        match LengthValueObjectMut::new(first_file_name_buffer) {
            Ok(first_file_name) => Ok(first_file_name),
            Err(_) => Err(FilestoreRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.1.2 Filestore Request TLV
    pub fn into_second_file_name_mut(self) -> Result<Option<LengthValueObjectMut<'a>>, FilestoreRequestError> {
        match self.action_code() {
            Ok(action_code) if action_code.second_file_name_present() => {},
            Ok(_) => return Ok(None),
            Err(filestore_request_error) => return Err(filestore_request_error),
        }

        let first_file_name_start = 1;
        let first_file_name_end = match self.buffer.get(first_file_name_start) {
            Some(first_file_name_length) => first_file_name_start + 1 + usize::from(*first_file_name_length),
            None => return Err(FilestoreRequestError::InvalidLength),
        };
        let second_file_name_start = first_file_name_end;
        let second_file_name_end = match self.buffer.get(second_file_name_start) {
            Some(second_file_name_length) => second_file_name_start + 1 + usize::from(*second_file_name_length),
            None => return Err(FilestoreRequestError::InvalidLength),
        };

        let buffer = self.buffer;

        let second_file_name_buffer = match buffer.get_mut(second_file_name_start..second_file_name_end) {
            Some(second_file_name_buffer) => second_file_name_buffer,
            None => return Err(FilestoreRequestError::InvalidLength),
        };

        match LengthValueObjectMut::new(second_file_name_buffer) {
            Ok(second_file_name) => Ok(Some(second_file_name)),
            Err(_) => Err(FilestoreRequestError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;
    use crate::protocol_data_unit::type_length_value_parameter::filestore_request::FilestoreRequestError;
    use crate::protocol_data_unit::type_length_value_parameter::filestore_request::filestore_request_mut::FilestoreRequestMut;

    const OCTETS: [u8; 6] = [0x20, 0x01, 0x61, 0x02, 0x62, 0x63];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let filestore_request = FilestoreRequestMut::new(&mut buffer).unwrap();

        assert_eq!(filestore_request.buffer(), &OCTETS);
        assert_eq!(filestore_request.action_code(), Ok(ActionCode::RenameFile));
        assert_eq!(filestore_request.spare(), 0);
        assert_eq!(filestore_request.first_file_name().unwrap().value(), b"a");
        assert_eq!(filestore_request.second_file_name().unwrap().unwrap().value(), b"bc");
        assert_eq!(filestore_request.validate(), Ok(()));
    }

    #[test]
    fn omits_second_file_name() {
        let mut buffer = [0x10, 1, 0x61];
        let filestore_request = FilestoreRequestMut::new(&mut buffer).unwrap();

        assert!(filestore_request.second_file_name().unwrap().is_none());
        assert_eq!(filestore_request.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&mut [u8], FilestoreRequestError); 5] = [
            (&mut [0x90, 0], FilestoreRequestError::InvalidActionCode),
            (&mut [0x01, 0], FilestoreRequestError::InvalidSpare),
            (&mut [0x00, 2, 0], FilestoreRequestError::InvalidLength),
            (&mut [0x20, 0], FilestoreRequestError::InvalidLength),
            (&mut [0x00, 0, 0], FilestoreRequestError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(FilestoreRequestMut::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(FilestoreRequestMut::new(&mut [0u8; 0]).err(), Some(FilestoreRequestError::InvalidLength));
        assert_eq!(FilestoreRequestMut::new(&mut [0u8; 1]).err(), Some(FilestoreRequestError::InvalidLength));
        assert_eq!(FilestoreRequestMut::new(&mut [0u8; 256]).err(), Some(FilestoreRequestError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 6];
        let mut filestore_request = FilestoreRequestMut::new(&mut buffer).unwrap();

        filestore_request.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(filestore_request.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 6];
        let mut filestore_request = FilestoreRequestMut::new(&mut buffer).unwrap();

        filestore_request.set_action_code(ActionCode::RenameFile);
        assert_eq!(filestore_request.set_first_file_name(&[0; 6]), Err(FilestoreRequestError::InvalidLength));
        assert_eq!(filestore_request.set_first_file_name(b"x"), Ok(()));
        filestore_request.first_file_name_mut().unwrap().value_mut().copy_from_slice(b"a");
        assert_eq!(filestore_request.set_second_file_name(b"xx"), Ok(()));
        filestore_request.second_file_name_mut().unwrap().unwrap().value_mut().copy_from_slice(b"bc");
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let first_file_name = FilestoreRequestMut::new(&mut buffer).unwrap().into_first_file_name_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(first_file_name.buffer(), FilestoreRequestMut::new(&mut expected_buffer).unwrap().first_file_name().unwrap().buffer());
        }

        {
            let mut buffer = OCTETS;
            let second_file_name = FilestoreRequestMut::new(&mut buffer).unwrap().into_second_file_name_mut().unwrap().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(second_file_name.buffer(), FilestoreRequestMut::new(&mut expected_buffer).unwrap().second_file_name().unwrap().unwrap().buffer());
        }
    }
}
