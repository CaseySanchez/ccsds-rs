use crate::protocol_data_unit::endpoint_identifier::DICTIONARY_STRING_TERMINATOR;
use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::endpoint_identifier::dictionary::Dictionary;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;

/// RFC 5050 - 4.5.1 Primary Bundle Block
#[derive(Debug, PartialEq, Eq)]
pub struct DictionaryMut<'a> {
    pub buffer: &'a mut [u8],
    pub length: usize,
}

impl<'a> DictionaryMut<'a> {
    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer, length: 0 }
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn dictionary(&self) -> Dictionary<'_> {
        Dictionary::new(&self.buffer[..self.length])
    }

    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn insert(&mut self, endpoint_identifier: &EndpointIdentifier) -> Result<EndpointIdentifierReference, EndpointIdentifierError> {
        if endpoint_identifier.scheme_name.contains(&DICTIONARY_STRING_TERMINATOR) {
            return Err(EndpointIdentifierError::InvalidSchemeName);
        }

        if endpoint_identifier.scheme_specific_part.contains(&DICTIONARY_STRING_TERMINATOR) {
            return Err(EndpointIdentifierError::InvalidSchemeSpecificPart);
        }

        let scheme_offset = match self.insert_string(endpoint_identifier.scheme_name) {
            Ok(scheme_offset) => scheme_offset,
            Err(error) => return Err(error),
        };

        let scheme_specific_part_offset = match self.insert_string(endpoint_identifier.scheme_specific_part) {
            Ok(scheme_specific_part_offset) => scheme_specific_part_offset,
            Err(error) => return Err(error),
        };

        Ok(EndpointIdentifierReference::new(scheme_offset, scheme_specific_part_offset))
    }

    fn insert_string(&mut self, string: &[u8]) -> Result<u64, EndpointIdentifierError> {
        let mut string_start = 0;

        while string_start < self.length {
            let string_end = match self.buffer[string_start..self.length].iter().position(|octet| *octet == DICTIONARY_STRING_TERMINATOR) {
                Some(string_length) => string_start + string_length,
                None => return Err(EndpointIdentifierError::InvalidOffset),
            };

            if &self.buffer[string_start..string_end] == string {
                return Ok(string_start as u64);
            }

            string_start = string_end + 1;
        }

        let string_end = string_start + string.len();

        if self.buffer.len() <= string_end {
            return Err(EndpointIdentifierError::InvalidLength);
        }

        self.buffer[string_start..string_end].copy_from_slice(string);
        self.buffer[string_end] = DICTIONARY_STRING_TERMINATOR;
        self.length = string_end + 1;

        Ok(string_start as u64)
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
    use crate::protocol_data_unit::endpoint_identifier::dictionary_mut::DictionaryMut;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;

    #[test]
    fn inserts_each_string_once() {
        let mut buffer = [0u8; 32];
        let mut dictionary = DictionaryMut::new(&mut buffer);
        let destination = EndpointIdentifier::new(b"ipn", b"9.37").unwrap();
        let source = EndpointIdentifier::new(b"ipn", b"2.1").unwrap();

        assert_eq!(dictionary.insert(&destination), Ok(EndpointIdentifierReference::new(0, 4)));
        assert_eq!(dictionary.insert(&source), Ok(EndpointIdentifierReference::new(0, 9)));
        assert_eq!(dictionary.insert(&source), Ok(EndpointIdentifierReference::new(0, 9)));
        assert_eq!(dictionary.insert(&EndpointIdentifier::null()), Ok(EndpointIdentifierReference::new(13, 17)));
        assert_eq!(dictionary.dictionary().buffer, b"ipn\x009.37\x002.1\x00dtn\x00none\x00");
        assert_eq!(dictionary.dictionary().endpoint_identifier(&EndpointIdentifierReference::new(0, 9)), Ok(source));
    }

    #[test]
    fn rejects_strings_containing_the_terminator() {
        let mut buffer = [0u8; 32];
        let mut dictionary = DictionaryMut::new(&mut buffer);

        assert_eq!(dictionary.insert(&EndpointIdentifier::new(b"i\x00n", b"1.1").unwrap()), Err(EndpointIdentifierError::InvalidSchemeName));
        assert_eq!(dictionary.insert(&EndpointIdentifier::new(b"ipn", b"1\x001").unwrap()), Err(EndpointIdentifierError::InvalidSchemeSpecificPart));
    }

    #[test]
    fn rejects_a_full_buffer() {
        let mut buffer = [0u8; 8];
        let mut dictionary = DictionaryMut::new(&mut buffer);

        assert_eq!(dictionary.insert(&EndpointIdentifier::new(b"ipn", b"9.37").unwrap()), Err(EndpointIdentifierError::InvalidLength));
    }
}
