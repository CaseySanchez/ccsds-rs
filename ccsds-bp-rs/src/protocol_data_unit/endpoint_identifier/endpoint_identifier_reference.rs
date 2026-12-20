use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5050 - 4.4 Endpoint IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndpointIdentifierReference {
    pub scheme_offset: u64,
    pub scheme_specific_part_offset: u64,
}

impl EndpointIdentifierReference {
    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn new(scheme_offset: u64, scheme_specific_part_offset: u64) -> Self {
        Self {
            scheme_offset,
            scheme_specific_part_offset,
        }
    }

    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn decode(buffer: &[u8]) -> Result<(Self, usize), EndpointIdentifierError> {
        let scheme_offset_start = 0;

        let (scheme_offset, scheme_offset_length) = match SelfDelimitingNumericValue::decode(&buffer[scheme_offset_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(EndpointIdentifierError::SelfDelimitingNumericValueError(error)),
        };

        let scheme_offset_end = scheme_offset_start + scheme_offset_length;

        let scheme_specific_part_offset_start = scheme_offset_end;

        let (scheme_specific_part_offset, scheme_specific_part_offset_length) = match SelfDelimitingNumericValue::decode(&buffer[scheme_specific_part_offset_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(EndpointIdentifierError::SelfDelimitingNumericValueError(error)),
        };

        let scheme_specific_part_offset_end = scheme_specific_part_offset_start + scheme_specific_part_offset_length;

        Ok((Self::new(scheme_offset.value, scheme_specific_part_offset.value), scheme_specific_part_offset_end))
    }

    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn encoded_length(&self) -> usize {
        SelfDelimitingNumericValue::new(self.scheme_offset).encoded_length() + SelfDelimitingNumericValue::new(self.scheme_specific_part_offset).encoded_length()
    }

    /// RFC 5050 - 4.4 Endpoint IDs
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, EndpointIdentifierError> {
        if buffer.len() < self.encoded_length() {
            return Err(EndpointIdentifierError::InvalidLength);
        }

        let scheme_offset_start = 0;

        let scheme_offset_end = match SelfDelimitingNumericValue::new(self.scheme_offset).encode(&mut buffer[scheme_offset_start..]) {
            Ok(scheme_offset_length) => scheme_offset_start + scheme_offset_length,
            Err(error) => return Err(EndpointIdentifierError::SelfDelimitingNumericValueError(error)),
        };

        let scheme_specific_part_offset_start = scheme_offset_end;

        match SelfDelimitingNumericValue::new(self.scheme_specific_part_offset).encode(&mut buffer[scheme_specific_part_offset_start..]) {
            Ok(scheme_specific_part_offset_length) => Ok(scheme_specific_part_offset_start + scheme_specific_part_offset_length),
            Err(error) => Err(EndpointIdentifierError::SelfDelimitingNumericValueError(error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;
    use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

    #[test]
    fn encodes_and_decodes_a_reference() {
        let endpoint_identifier_reference = EndpointIdentifierReference::new(0, 200);
        let mut buffer = [0u8; 8];

        assert_eq!(endpoint_identifier_reference.encode(&mut buffer), Ok(3));
        assert_eq!(&buffer[..3], &[0x00, 0x81, 0x48]);
        assert_eq!(EndpointIdentifierReference::decode(&buffer[..3]), Ok((endpoint_identifier_reference, 3)));
    }

    #[test]
    fn rejects_a_truncated_reference() {
        assert_eq!(
            EndpointIdentifierReference::decode(&[0x00]),
            Err(EndpointIdentifierError::SelfDelimitingNumericValueError(SelfDelimitingNumericValueError::InvalidLength))
        );
    }

    #[test]
    fn rejects_a_short_buffer() {
        let mut buffer = [0u8; 2];

        assert_eq!(EndpointIdentifierReference::new(0, 200).encode(&mut buffer), Err(EndpointIdentifierError::InvalidLength));
    }
}
