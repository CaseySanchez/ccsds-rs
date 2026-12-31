pub use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_request::ProxyPutRequestError;

use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_request::PROXY_PUT_REQUEST_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_request::PROXY_PUT_REQUEST_MINIMUM_LENGTH;

/// CCSDS 727.0-B-5 - 6.2.3.2 Proxy Put Request
pub struct ProxyPutRequest<'a> {
    buffer: &'a [u8],
}

impl<'a> ProxyPutRequest<'a> {
    /// CCSDS 727.0-B-5 - 6.2.3.2 Proxy Put Request
    pub fn new(buffer: &'a [u8]) -> Result<Self, ProxyPutRequestError> {
        if buffer.len() < PROXY_PUT_REQUEST_MINIMUM_LENGTH || buffer.len() > PROXY_PUT_REQUEST_MAXIMUM_LENGTH {
            return Err(ProxyPutRequestError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.2.3.2 Proxy Put Request
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.2.3.2 Proxy Put Request
    pub fn validate(&self) -> Result<(), ProxyPutRequestError> {
        let mut proxy_put_request_length = 0;

        match self.destination_entity_identifier() {
            Ok(destination_entity_identifier) if EntityIdentifier::new(destination_entity_identifier.value()).is_ok() => proxy_put_request_length += destination_entity_identifier.buffer().len(),
            Ok(_) => return Err(ProxyPutRequestError::InvalidLength),
            Err(proxy_put_request_error) => return Err(proxy_put_request_error),
        }

        match self.source_file_name() {
            Ok(source_file_name) => proxy_put_request_length += source_file_name.buffer().len(),
            Err(proxy_put_request_error) => return Err(proxy_put_request_error),
        }

        match self.destination_file_name() {
            Ok(destination_file_name) => proxy_put_request_length += destination_file_name.buffer().len(),
            Err(proxy_put_request_error) => return Err(proxy_put_request_error),
        }

        if proxy_put_request_length != self.buffer.len() {
            return Err(ProxyPutRequestError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.2.3.2 Proxy Put Request
    pub fn destination_entity_identifier(&self) -> Result<LengthValueObject<'a>, ProxyPutRequestError> {
        let destination_entity_identifier_start = 0;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(ProxyPutRequestError::InvalidLength),
        };

        let destination_entity_identifier_buffer = match self.buffer.get(destination_entity_identifier_start..destination_entity_identifier_end) {
            Some(destination_entity_identifier_buffer) => destination_entity_identifier_buffer,
            None => return Err(ProxyPutRequestError::InvalidLength),
        };

        match LengthValueObject::new(destination_entity_identifier_buffer) {
            Ok(destination_entity_identifier) => Ok(destination_entity_identifier),
            Err(_) => Err(ProxyPutRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.2.3.2 Proxy Put Request
    pub fn source_file_name(&self) -> Result<LengthValueObject<'a>, ProxyPutRequestError> {
        let destination_entity_identifier_start = 0;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(ProxyPutRequestError::InvalidLength),
        };
        let source_file_name_start = destination_entity_identifier_end;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(ProxyPutRequestError::InvalidLength),
        };

        let source_file_name_buffer = match self.buffer.get(source_file_name_start..source_file_name_end) {
            Some(source_file_name_buffer) => source_file_name_buffer,
            None => return Err(ProxyPutRequestError::InvalidLength),
        };

        match LengthValueObject::new(source_file_name_buffer) {
            Ok(source_file_name) => Ok(source_file_name),
            Err(_) => Err(ProxyPutRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.2.3.2 Proxy Put Request
    pub fn destination_file_name(&self) -> Result<LengthValueObject<'a>, ProxyPutRequestError> {
        let destination_entity_identifier_start = 0;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(ProxyPutRequestError::InvalidLength),
        };
        let source_file_name_start = destination_entity_identifier_end;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(ProxyPutRequestError::InvalidLength),
        };
        let destination_file_name_start = source_file_name_end;
        let destination_file_name_end = match self.buffer.get(destination_file_name_start) {
            Some(destination_file_name_length) => destination_file_name_start + 1 + usize::from(*destination_file_name_length),
            None => return Err(ProxyPutRequestError::InvalidLength),
        };

        let destination_file_name_buffer = match self.buffer.get(destination_file_name_start..destination_file_name_end) {
            Some(destination_file_name_buffer) => destination_file_name_buffer,
            None => return Err(ProxyPutRequestError::InvalidLength),
        };

        match LengthValueObject::new(destination_file_name_buffer) {
            Ok(destination_file_name) => Ok(destination_file_name),
            Err(_) => Err(ProxyPutRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.2.3.2 Proxy Put Request
    pub fn into_destination_entity_identifier(self) -> Result<LengthValueObject<'a>, ProxyPutRequestError> {
        let destination_entity_identifier_start = 0;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(ProxyPutRequestError::InvalidLength),
        };

        let destination_entity_identifier_buffer = match self.buffer.get(destination_entity_identifier_start..destination_entity_identifier_end) {
            Some(destination_entity_identifier_buffer) => destination_entity_identifier_buffer,
            None => return Err(ProxyPutRequestError::InvalidLength),
        };

        match LengthValueObject::new(destination_entity_identifier_buffer) {
            Ok(destination_entity_identifier) => Ok(destination_entity_identifier),
            Err(_) => Err(ProxyPutRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.2.3.2 Proxy Put Request
    pub fn into_source_file_name(self) -> Result<LengthValueObject<'a>, ProxyPutRequestError> {
        let destination_entity_identifier_start = 0;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(ProxyPutRequestError::InvalidLength),
        };
        let source_file_name_start = destination_entity_identifier_end;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(ProxyPutRequestError::InvalidLength),
        };

        let source_file_name_buffer = match self.buffer.get(source_file_name_start..source_file_name_end) {
            Some(source_file_name_buffer) => source_file_name_buffer,
            None => return Err(ProxyPutRequestError::InvalidLength),
        };

        match LengthValueObject::new(source_file_name_buffer) {
            Ok(source_file_name) => Ok(source_file_name),
            Err(_) => Err(ProxyPutRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.2.3.2 Proxy Put Request
    pub fn into_destination_file_name(self) -> Result<LengthValueObject<'a>, ProxyPutRequestError> {
        let destination_entity_identifier_start = 0;
        let destination_entity_identifier_end = match self.buffer.get(destination_entity_identifier_start) {
            Some(destination_entity_identifier_length) => destination_entity_identifier_start + 1 + usize::from(*destination_entity_identifier_length),
            None => return Err(ProxyPutRequestError::InvalidLength),
        };
        let source_file_name_start = destination_entity_identifier_end;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(ProxyPutRequestError::InvalidLength),
        };
        let destination_file_name_start = source_file_name_end;
        let destination_file_name_end = match self.buffer.get(destination_file_name_start) {
            Some(destination_file_name_length) => destination_file_name_start + 1 + usize::from(*destination_file_name_length),
            None => return Err(ProxyPutRequestError::InvalidLength),
        };

        let destination_file_name_buffer = match self.buffer.get(destination_file_name_start..destination_file_name_end) {
            Some(destination_file_name_buffer) => destination_file_name_buffer,
            None => return Err(ProxyPutRequestError::InvalidLength),
        };

        match LengthValueObject::new(destination_file_name_buffer) {
            Ok(destination_file_name) => Ok(destination_file_name),
            Err(_) => Err(ProxyPutRequestError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_request::ProxyPutRequestError;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_put_request::proxy_put_request::ProxyPutRequest;

    const OCTETS: [u8; 7] = [0x01, 0x03, 0x01, 0x61, 0x02, 0x62, 0x63];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let proxy_put_request = ProxyPutRequest::new(&buffer).unwrap();

        assert_eq!(proxy_put_request.buffer(), &OCTETS);
        assert_eq!(proxy_put_request.destination_entity_identifier().unwrap().value(), &[3]);
        assert_eq!(proxy_put_request.source_file_name().unwrap().value(), b"a");
        assert_eq!(proxy_put_request.destination_file_name().unwrap().value(), b"bc");
        assert_eq!(proxy_put_request.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], ProxyPutRequestError); 3] = [
            (&[0, 0, 0], ProxyPutRequestError::InvalidLength),
            (&[1, 3, 9], ProxyPutRequestError::InvalidLength),
            (&[1, 3, 0, 0, 0], ProxyPutRequestError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(ProxyPutRequest::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(ProxyPutRequest::new(&[0u8; 0]).err(), Some(ProxyPutRequestError::InvalidLength));
        assert_eq!(ProxyPutRequest::new(&[0u8; 2]).err(), Some(ProxyPutRequestError::InvalidLength));
        assert_eq!(ProxyPutRequest::new(&[0u8; 251]).err(), Some(ProxyPutRequestError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let destination_entity_identifier = ProxyPutRequest::new(&buffer).unwrap().into_destination_entity_identifier().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(destination_entity_identifier.buffer(), ProxyPutRequest::new(&expected_buffer).unwrap().destination_entity_identifier().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let source_file_name = ProxyPutRequest::new(&buffer).unwrap().into_source_file_name().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(source_file_name.buffer(), ProxyPutRequest::new(&expected_buffer).unwrap().source_file_name().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let destination_file_name = ProxyPutRequest::new(&buffer).unwrap().into_destination_file_name().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(destination_file_name.buffer(), ProxyPutRequest::new(&expected_buffer).unwrap().destination_file_name().unwrap().buffer());
        }
    }
}
