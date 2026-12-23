use crate::protocol_data_unit::endpoint_identifier::DICTIONARY_STRING_TERMINATOR;
use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;

/// RFC 5050 - 4.5.1 Primary Bundle Block
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dictionary<'a> {
    buffer: &'a [u8],
}

impl<'a> Dictionary<'a> {
    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn string(&self, offset: u64) -> Result<&'a [u8], EndpointIdentifierError> {
        let string_start = match usize::try_from(offset) {
            Ok(string_start) if string_start < self.buffer.len() => string_start,
            _ => return Err(EndpointIdentifierError::InvalidOffset),
        };

        match self.buffer[string_start..].iter().position(|octet| *octet == DICTIONARY_STRING_TERMINATOR) {
            Some(string_length) => {
                let string_end = string_start + string_length;

                Ok(&self.buffer[string_start..string_end])
            },
            None => Err(EndpointIdentifierError::InvalidOffset),
        }
    }

    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn endpoint_identifier(&self, endpoint_identifier_reference: &EndpointIdentifierReference) -> Result<EndpointIdentifier<'a>, EndpointIdentifierError> {
        let scheme_name = match self.string(endpoint_identifier_reference.scheme_offset) {
            Ok(scheme_name) => scheme_name,
            Err(error) => return Err(error),
        };

        let scheme_specific_part = match self.string(endpoint_identifier_reference.scheme_specific_part_offset) {
            Ok(scheme_specific_part) => scheme_specific_part,
            Err(error) => return Err(error),
        };

        EndpointIdentifier::new(scheme_name, scheme_specific_part)
    }

    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn into_string(self, offset: u64) -> Result<&'a [u8], EndpointIdentifierError> {
        let string_start = match usize::try_from(offset) {
            Ok(string_start) if string_start < self.buffer.len() => string_start,
            _ => return Err(EndpointIdentifierError::InvalidOffset),
        };

        match self.buffer[string_start..].iter().position(|octet| *octet == DICTIONARY_STRING_TERMINATOR) {
            Some(string_length) => {
                let string_end = string_start + string_length;

                Ok(&self.buffer[string_start..string_end])
            },
            None => Err(EndpointIdentifierError::InvalidOffset),
        }
    }

    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn into_endpoint_identifier(self, endpoint_identifier_reference: &EndpointIdentifierReference) -> Result<EndpointIdentifier<'a>, EndpointIdentifierError> {
        let scheme_name = match self.string(endpoint_identifier_reference.scheme_offset) {
            Ok(scheme_name) => scheme_name,
            Err(error) => return Err(error),
        };

        let scheme_specific_part = match self.string(endpoint_identifier_reference.scheme_specific_part_offset) {
            Ok(scheme_specific_part) => scheme_specific_part,
            Err(error) => return Err(error),
        };

        EndpointIdentifier::new(scheme_name, scheme_specific_part)
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
    use crate::protocol_data_unit::endpoint_identifier::dictionary::Dictionary;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;

    #[test]
    fn resolves_references() {
        let dictionary = Dictionary::new(b"ipn\x009.37\x00dtn\x00none\x00");

        assert_eq!(dictionary.endpoint_identifier(&EndpointIdentifierReference::new(0, 4)), Ok(EndpointIdentifier::new(b"ipn", b"9.37").unwrap()));
        assert_eq!(dictionary.endpoint_identifier(&EndpointIdentifierReference::new(9, 13)), Ok(EndpointIdentifier::null()));
        assert_eq!(dictionary.string(5), Ok(&b".37"[..]));
    }

    #[test]
    fn rejects_offsets_outside_the_dictionary() {
        let dictionary = Dictionary::new(b"ipn\x009.37\x00");

        assert_eq!(dictionary.string(9), Err(EndpointIdentifierError::InvalidOffset));
        assert_eq!(dictionary.string(u64::MAX), Err(EndpointIdentifierError::InvalidOffset));
    }

    #[test]
    fn rejects_an_unterminated_string() {
        assert_eq!(Dictionary::new(b"ipn\x009.37").string(4), Err(EndpointIdentifierError::InvalidOffset));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = *b"ipn\x009.37\x00";
        let octets = Dictionary::new(&buffer).buffer();

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_subfields_outlive_dictionary() {
        let buffer = *b"ipn\x009.37\x00dtn\x00none\x00";
        let string = Dictionary::new(&buffer).into_string(5);
        let endpoint_identifier = Dictionary::new(&buffer).into_endpoint_identifier(&EndpointIdentifierReference::new(0, 4));
        let null_endpoint_identifier = Dictionary::new(&buffer).into_endpoint_identifier(&EndpointIdentifierReference::new(9, 13));

        assert_eq!(string, Ok(&b".37"[..]));
        assert_eq!(endpoint_identifier, Ok(EndpointIdentifier::new(b"ipn", b"9.37").unwrap()));
        assert_eq!(null_endpoint_identifier, Ok(EndpointIdentifier::null()));
        assert_eq!(Dictionary::new(b"ipn\x009.37\x00").into_string(9), Err(EndpointIdentifierError::InvalidOffset));
        assert_eq!(Dictionary::new(b"ipn\x009.37\x00").into_string(u64::MAX), Err(EndpointIdentifierError::InvalidOffset));
        assert_eq!(Dictionary::new(b"ipn\x009.37").into_string(4), Err(EndpointIdentifierError::InvalidOffset));
        assert_eq!(Dictionary::new(b"ipn\x009.37\x00").into_endpoint_identifier(&EndpointIdentifierReference::new(9, 4)), Err(EndpointIdentifierError::InvalidOffset));
        assert_eq!(Dictionary::new(b"ipn\x009.37\x00").into_endpoint_identifier(&EndpointIdentifierReference::new(0, 9)), Err(EndpointIdentifierError::InvalidOffset));
        assert_eq!(Dictionary::new(b"ipn\x009.37").into_endpoint_identifier(&EndpointIdentifierReference::new(0, 4)), Err(EndpointIdentifierError::InvalidOffset));
    }
}
