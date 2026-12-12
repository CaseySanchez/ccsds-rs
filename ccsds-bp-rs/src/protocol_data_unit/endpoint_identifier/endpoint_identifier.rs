use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::endpoint_identifier::SCHEME_NAME_DELIMITER;
use crate::protocol_data_unit::endpoint_identifier::SCHEME_NAME_DTN;
use crate::protocol_data_unit::endpoint_identifier::SCHEME_NAME_MAXIMUM_LENGTH;
use crate::protocol_data_unit::endpoint_identifier::SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH;
use crate::protocol_data_unit::endpoint_identifier::SCHEME_SPECIFIC_PART_NONE;

/// RFC 5050 - 4.4 Endpoint IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndpointIdentifier<'a> {
    pub scheme_name: &'a [u8],
    pub scheme_specific_part: &'a [u8],
}

impl<'a> EndpointIdentifier<'a> {
    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn new(scheme_name: &'a [u8], scheme_specific_part: &'a [u8]) -> Result<Self, EndpointIdentifierError> {
        if scheme_name.len() > SCHEME_NAME_MAXIMUM_LENGTH {
            return Err(EndpointIdentifierError::InvalidSchemeName);
        }

        if scheme_specific_part.len() > SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH {
            return Err(EndpointIdentifierError::InvalidSchemeSpecificPart);
        }

        Ok(Self { scheme_name, scheme_specific_part })
    }

    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn null() -> Self {
        Self {
            scheme_name: SCHEME_NAME_DTN,
            scheme_specific_part: SCHEME_SPECIFIC_PART_NONE,
        }
    }

    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn is_null(&self) -> bool {
        self.scheme_name == SCHEME_NAME_DTN && self.scheme_specific_part == SCHEME_SPECIFIC_PART_NONE
    }

    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn decode(buffer: &'a [u8]) -> Result<Self, EndpointIdentifierError> {
        match buffer.iter().position(|octet| *octet == SCHEME_NAME_DELIMITER) {
            Some(scheme_name_end) => {
                let scheme_specific_part_start = scheme_name_end + 1;

                Self::new(&buffer[..scheme_name_end], &buffer[scheme_specific_part_start..])
            },
            None => Err(EndpointIdentifierError::InvalidSchemeName),
        }
    }

    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn encoded_length(&self) -> usize {
        self.scheme_name.len() + 1 + self.scheme_specific_part.len()
    }

    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, EndpointIdentifierError> {
        if buffer.len() < self.encoded_length() {
            return Err(EndpointIdentifierError::InvalidLength);
        }

        let scheme_name_start = 0;
        let scheme_name_end = scheme_name_start + self.scheme_name.len();
        let scheme_specific_part_start = scheme_name_end + 1;
        let scheme_specific_part_end = scheme_specific_part_start + self.scheme_specific_part.len();

        buffer[scheme_name_start..scheme_name_end].copy_from_slice(self.scheme_name);
        buffer[scheme_name_end] = SCHEME_NAME_DELIMITER;
        buffer[scheme_specific_part_start..scheme_specific_part_end].copy_from_slice(self.scheme_specific_part);

        Ok(scheme_specific_part_end)
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
    use crate::protocol_data_unit::endpoint_identifier::SCHEME_NAME_MAXIMUM_LENGTH;
    use crate::protocol_data_unit::endpoint_identifier::SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;

    #[test]
    fn encodes_and_decodes_an_endpoint_identifier() {
        let endpoint_identifier = EndpointIdentifier::new(b"ipn", b"9.37").unwrap();
        let mut buffer = [0u8; 16];

        assert_eq!(endpoint_identifier.encoded_length(), 8);
        assert_eq!(endpoint_identifier.encode(&mut buffer), Ok(8));
        assert_eq!(&buffer[..8], b"ipn:9.37");
        assert_eq!(EndpointIdentifier::decode(&buffer[..8]), Ok(endpoint_identifier));
    }

    #[test]
    fn identifies_the_null_endpoint() {
        assert!(EndpointIdentifier::null().is_null());
        assert_eq!(EndpointIdentifier::decode(b"dtn:none"), Ok(EndpointIdentifier::null()));
        assert!(!EndpointIdentifier::new(b"dtn", b"other").unwrap().is_null());
    }

    #[test]
    fn rejects_overlong_strings() {
        let string = [b'a'; SCHEME_NAME_MAXIMUM_LENGTH + 1];

        assert!(EndpointIdentifier::new(&string[..SCHEME_NAME_MAXIMUM_LENGTH], &string[..SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH]).is_ok());
        assert_eq!(EndpointIdentifier::new(&string, b"a"), Err(EndpointIdentifierError::InvalidSchemeName));
        assert_eq!(EndpointIdentifier::new(b"a", &string), Err(EndpointIdentifierError::InvalidSchemeSpecificPart));
    }

    #[test]
    fn rejects_text_without_a_scheme_name() {
        assert_eq!(EndpointIdentifier::decode(b"none"), Err(EndpointIdentifierError::InvalidSchemeName));
    }

    #[test]
    fn rejects_a_short_buffer() {
        let mut buffer = [0u8; 7];

        assert_eq!(EndpointIdentifier::null().encode(&mut buffer), Err(EndpointIdentifierError::InvalidLength));
    }
}
