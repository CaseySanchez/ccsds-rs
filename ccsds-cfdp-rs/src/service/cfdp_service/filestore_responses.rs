use crate::protocol_data_unit::type_length_value_object::type_length_value_objects::TypeLengthValueObjects;
use crate::protocol_data_unit::type_length_value_parameter::TYPE_LENGTH_VALUE_PARAMETER_TYPE_FILESTORE_RESPONSE;
use crate::protocol_data_unit::type_length_value_parameter::filestore_response::filestore_response::FilestoreResponse;

/// CCSDS 727.0-B-5 - 5.4.2 Filestore Response TLV
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilestoreResponses<'a> {
    type_length_value_objects: TypeLengthValueObjects<'a>,
}

impl<'a> FilestoreResponses<'a> {
    /// CCSDS 727.0-B-5 - 5.4.2 Filestore Response TLV
    pub fn new(buffer: &'a [u8]) -> Self {
        Self {
            type_length_value_objects: TypeLengthValueObjects::new(buffer),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2 Filestore Response TLV
    pub fn buffer(&self) -> &'a [u8] {
        self.type_length_value_objects.buffer()
    }
}

impl<'a> Iterator for FilestoreResponses<'a> {
    type Item = FilestoreResponse<'a>;

    /// CCSDS 727.0-B-5 - 5.4.2 Filestore Response TLV
    fn next(&mut self) -> Option<Self::Item> {
        for type_length_value_object in self.type_length_value_objects.by_ref() {
            match type_length_value_object {
                Ok(type_length_value_object) if type_length_value_object.type_field() == TYPE_LENGTH_VALUE_PARAMETER_TYPE_FILESTORE_RESPONSE => match FilestoreResponse::new(type_length_value_object.value()) {
                    Ok(filestore_response) => return Some(filestore_response),
                    Err(_) => continue,
                },
                _ => continue,
            }
        }

        None
    }
}

#[cfg(test)]
mod test {
    use crate::service::cfdp_service::filestore_responses::FilestoreResponses;

    #[test]
    fn iterates_over_filestore_responses_only() {
        let mut filestore_responses = FilestoreResponses::new(&[1, 4, 0x01, 1, 0x61, 0, 6, 1, 9, 1, 0]);

        assert_eq!(filestore_responses.next().unwrap().first_file_name().unwrap().value(), b"a");
        assert!(filestore_responses.next().is_none());
    }

    #[test]
    fn returns_the_octets_not_yet_iterated_over() {
        assert_eq!(FilestoreResponses::new(&[2, 1, 7]).buffer(), &[2, 1, 7]);
    }
}
