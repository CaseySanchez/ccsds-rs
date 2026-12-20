use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5050 - 4.5.2 Canonical Bundle Block Format
#[derive(Debug, Clone, Copy)]
pub enum EndpointIdentifierReferences<'a> {
    Encoded { endpoint_identifier_reference_count: u64, buffer: &'a [u8] },
    Decoded(&'a [EndpointIdentifierReference]),
}

impl<'a> EndpointIdentifierReferences<'a> {
    /// RFC 5050 - 4.5.2 Canonical Bundle Block Format
    pub fn decode(buffer: &'a [u8]) -> Result<(Self, usize), EndpointIdentifierError> {
        let endpoint_identifier_reference_count_start = 0;

        let (endpoint_identifier_reference_count, endpoint_identifier_reference_count_length) = match SelfDelimitingNumericValue::decode(&buffer[endpoint_identifier_reference_count_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(EndpointIdentifierError::SelfDelimitingNumericValueError(error)),
        };

        let endpoint_identifier_reference_count_end = endpoint_identifier_reference_count_start + endpoint_identifier_reference_count_length;

        let endpoint_identifier_references_start = endpoint_identifier_reference_count_end;
        let mut endpoint_identifier_references_end = endpoint_identifier_references_start;

        for _ in 0..endpoint_identifier_reference_count.value {
            let endpoint_identifier_reference_start = endpoint_identifier_references_end;

            match EndpointIdentifierReference::decode(&buffer[endpoint_identifier_reference_start..]) {
                Ok((_, endpoint_identifier_reference_length)) => endpoint_identifier_references_end = endpoint_identifier_reference_start + endpoint_identifier_reference_length,
                Err(error) => return Err(error),
            }
        }

        Ok((
            EndpointIdentifierReferences::Encoded {
                endpoint_identifier_reference_count: endpoint_identifier_reference_count.value,
                buffer: &buffer[endpoint_identifier_references_start..endpoint_identifier_references_end],
            },
            endpoint_identifier_references_end,
        ))
    }

    /// RFC 5050 - 4.5.2 Canonical Bundle Block Format
    pub fn endpoint_identifier_reference_count(&self) -> u64 {
        match self {
            EndpointIdentifierReferences::Encoded { endpoint_identifier_reference_count, .. } => *endpoint_identifier_reference_count,
            EndpointIdentifierReferences::Decoded(endpoint_identifier_references) => endpoint_identifier_references.len() as u64,
        }
    }

    /// RFC 5050 - 4.5.2 Canonical Bundle Block Format
    pub fn iter(&self) -> EndpointIdentifierReferenceIterator<'a> {
        EndpointIdentifierReferenceIterator {
            endpoint_identifier_references: *self,
            index: 0,
            position: 0,
        }
    }

    /// RFC 5050 - 4.5.2 Canonical Bundle Block Format
    pub fn encoded_length(&self) -> usize {
        let endpoint_identifier_references_length: usize = self.iter().map(|endpoint_identifier_reference| endpoint_identifier_reference.encoded_length()).sum();

        SelfDelimitingNumericValue::new(self.endpoint_identifier_reference_count()).encoded_length() + endpoint_identifier_references_length
    }

    /// RFC 5050 - 4.5.2 Canonical Bundle Block Format
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, EndpointIdentifierError> {
        if buffer.len() < self.encoded_length() {
            return Err(EndpointIdentifierError::InvalidLength);
        }

        let endpoint_identifier_reference_count_start = 0;

        let mut endpoint_identifier_references_end = match SelfDelimitingNumericValue::new(self.endpoint_identifier_reference_count()).encode(&mut buffer[endpoint_identifier_reference_count_start..]) {
            Ok(endpoint_identifier_reference_count_length) => endpoint_identifier_reference_count_start + endpoint_identifier_reference_count_length,
            Err(error) => return Err(EndpointIdentifierError::SelfDelimitingNumericValueError(error)),
        };

        for endpoint_identifier_reference in self.iter() {
            let endpoint_identifier_reference_start = endpoint_identifier_references_end;

            match endpoint_identifier_reference.encode(&mut buffer[endpoint_identifier_reference_start..]) {
                Ok(endpoint_identifier_reference_length) => endpoint_identifier_references_end = endpoint_identifier_reference_start + endpoint_identifier_reference_length,
                Err(error) => return Err(error),
            }
        }

        Ok(endpoint_identifier_references_end)
    }
}

impl PartialEq for EndpointIdentifierReferences<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.endpoint_identifier_reference_count() == other.endpoint_identifier_reference_count() && self.iter().eq(other.iter())
    }
}

impl Eq for EndpointIdentifierReferences<'_> {}

/// RFC 5050 - 4.5.2 Canonical Bundle Block Format
#[derive(Debug, Clone)]
pub struct EndpointIdentifierReferenceIterator<'a> {
    endpoint_identifier_references: EndpointIdentifierReferences<'a>,
    index: usize,
    position: usize,
}

impl Iterator for EndpointIdentifierReferenceIterator<'_> {
    type Item = EndpointIdentifierReference;

    fn next(&mut self) -> Option<Self::Item> {
        match self.endpoint_identifier_references {
            EndpointIdentifierReferences::Encoded { endpoint_identifier_reference_count, buffer } => {
                if self.index as u64 >= endpoint_identifier_reference_count {
                    return None;
                }

                let endpoint_identifier_reference_start = self.position;

                match EndpointIdentifierReference::decode(&buffer[endpoint_identifier_reference_start..]) {
                    Ok((endpoint_identifier_reference, endpoint_identifier_reference_length)) => {
                        self.index += 1;
                        self.position = endpoint_identifier_reference_start + endpoint_identifier_reference_length;

                        Some(endpoint_identifier_reference)
                    },
                    Err(_) => None,
                }
            },
            EndpointIdentifierReferences::Decoded(endpoint_identifier_references) => {
                let endpoint_identifier_reference = endpoint_identifier_references.get(self.index).copied();

                self.index += 1;

                endpoint_identifier_reference
            },
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_references::EndpointIdentifierReferences;
    use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

    #[test]
    fn encodes_and_decodes_two_references() {
        let references = [EndpointIdentifierReference::new(0, 4), EndpointIdentifierReference::new(9, 13)];
        let endpoint_identifier_references = EndpointIdentifierReferences::Decoded(&references);
        let mut buffer = [0u8; 8];

        assert_eq!(endpoint_identifier_references.encoded_length(), 5);
        assert_eq!(endpoint_identifier_references.encode(&mut buffer), Ok(5));
        assert_eq!(&buffer[..5], &[0x02, 0x00, 0x04, 0x09, 0x0D]);

        let (decoded, decoded_length) = EndpointIdentifierReferences::decode(&buffer[..5]).unwrap();

        assert_eq!(decoded_length, 5);
        assert_eq!(decoded, endpoint_identifier_references);
    }

    #[test]
    fn rejects_a_missing_reference() {
        assert_eq!(
            EndpointIdentifierReferences::decode(&[0x02, 0x00, 0x04]),
            Err(EndpointIdentifierError::SelfDelimitingNumericValueError(SelfDelimitingNumericValueError::InvalidLength))
        );
    }

    #[test]
    fn rejects_a_short_buffer() {
        let references = [EndpointIdentifierReference::new(0, 4)];
        let mut buffer = [0u8; 2];

        assert_eq!(EndpointIdentifierReferences::Decoded(&references).encode(&mut buffer), Err(EndpointIdentifierError::InvalidLength));
    }
}
