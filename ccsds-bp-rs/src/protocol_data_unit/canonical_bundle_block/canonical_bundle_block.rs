use crate::protocol_data_unit::block_processing_control_flags::block_processing_control_flags::BlockProcessingControlFlags;
use crate::protocol_data_unit::canonical_bundle_block::BLOCK_TYPE_CODE_BUNDLE_PAYLOAD_BLOCK;
use crate::protocol_data_unit::canonical_bundle_block::BLOCK_TYPE_CODE_LENGTH;
use crate::protocol_data_unit::canonical_bundle_block::CanonicalBundleBlockError;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_references::EndpointIdentifierReferences;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5050 - 4.5.2 Canonical Bundle Block Format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanonicalBundleBlock<'a> {
    pub block_type_code: u8,
    pub block_processing_control_flags: BlockProcessingControlFlags,
    pub endpoint_identifier_references: Option<EndpointIdentifierReferences<'a>>,
    pub block_type_specific_data: &'a [u8],
}

impl<'a> CanonicalBundleBlock<'a> {
    /// RFC 5050 - 4.5.2 Canonical Bundle Block Format
    pub fn new(
        block_type_code: u8,
        block_processing_control_flags: BlockProcessingControlFlags,
        endpoint_identifier_references: Option<EndpointIdentifierReferences<'a>>,
        block_type_specific_data: &'a [u8],
    ) -> Self {
        Self {
            block_type_code,
            block_processing_control_flags,
            endpoint_identifier_references,
            block_type_specific_data,
        }
    }

    /// RFC 5050 - 4.5.3 Bundle Payload Block
    pub fn bundle_payload_block(block_processing_control_flags: BlockProcessingControlFlags, payload: &'a [u8]) -> Self {
        Self::new(BLOCK_TYPE_CODE_BUNDLE_PAYLOAD_BLOCK, block_processing_control_flags, None, payload)
    }

    /// RFC 5050 - 4.5.3 Bundle Payload Block
    pub fn is_bundle_payload_block(&self) -> bool {
        self.block_type_code == BLOCK_TYPE_CODE_BUNDLE_PAYLOAD_BLOCK
    }

    /// RFC 5050 - 4.5.2 Canonical Bundle Block Format
    pub fn decode(buffer: &'a [u8]) -> Result<(Self, usize), CanonicalBundleBlockError> {
        if buffer.len() < BLOCK_TYPE_CODE_LENGTH {
            return Err(CanonicalBundleBlockError::InvalidLength);
        }

        let block_type_code = buffer[0];

        let block_processing_control_flags_start = BLOCK_TYPE_CODE_LENGTH;

        let (block_processing_control_flags, block_processing_control_flags_length) = match SelfDelimitingNumericValue::decode(&buffer[block_processing_control_flags_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(CanonicalBundleBlockError::SelfDelimitingNumericValueError(error)),
        };

        let block_processing_control_flags_end = block_processing_control_flags_start + block_processing_control_flags_length;

        let block_processing_control_flags = BlockProcessingControlFlags::new(block_processing_control_flags.value);
        let mut endpoint_identifier_references = None;
        let mut block_data_length_start = block_processing_control_flags_end;

        if block_processing_control_flags.block_contains_an_endpoint_identifier_reference_field() {
            let endpoint_identifier_references_start = block_processing_control_flags_end;

            match EndpointIdentifierReferences::decode(&buffer[endpoint_identifier_references_start..]) {
                Ok((decoded, endpoint_identifier_references_length)) => {
                    endpoint_identifier_references = Some(decoded);
                    block_data_length_start = endpoint_identifier_references_start + endpoint_identifier_references_length;
                },
                Err(error) => return Err(CanonicalBundleBlockError::EndpointIdentifierError(error)),
            }
        }

        let (block_data_length, block_data_length_length) = match SelfDelimitingNumericValue::decode(&buffer[block_data_length_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(CanonicalBundleBlockError::SelfDelimitingNumericValueError(error)),
        };

        let block_data_length_end = block_data_length_start + block_data_length_length;

        let block_type_specific_data_start = block_data_length_end;

        let block_type_specific_data_end = match usize::try_from(block_data_length.value) {
            Ok(block_data_length) => match block_type_specific_data_start.checked_add(block_data_length) {
                Some(block_type_specific_data_end) if block_type_specific_data_end <= buffer.len() => block_type_specific_data_end,
                _ => return Err(CanonicalBundleBlockError::InvalidLength),
            },
            Err(_) => return Err(CanonicalBundleBlockError::InvalidLength),
        };

        Ok((
            Self::new(
                block_type_code,
                block_processing_control_flags,
                endpoint_identifier_references,
                &buffer[block_type_specific_data_start..block_type_specific_data_end],
            ),
            block_type_specific_data_end,
        ))
    }

    /// RFC 5050 - 4.5.2 Canonical Bundle Block Format
    pub fn validate(&self) -> Result<(), CanonicalBundleBlockError> {
        if self.block_processing_control_flags.block_contains_an_endpoint_identifier_reference_field() != self.endpoint_identifier_references.is_some() {
            return Err(CanonicalBundleBlockError::InconsistentEndpointIdentifierReferences);
        }

        if self.is_bundle_payload_block() && self.block_processing_control_flags.block_contains_an_endpoint_identifier_reference_field() {
            return Err(CanonicalBundleBlockError::BundlePayloadBlockContainsEndpointIdentifierReferences);
        }

        Ok(())
    }

    /// RFC 5050 - 4.5.2 Canonical Bundle Block Format
    pub fn block_data_length(&self) -> u64 {
        self.block_type_specific_data.len() as u64
    }

    /// RFC 5050 - 4.5.2 Canonical Bundle Block Format
    pub fn encoded_length(&self) -> usize {
        let mut encoded_length = BLOCK_TYPE_CODE_LENGTH
            + SelfDelimitingNumericValue::new(self.block_processing_control_flags.value).encoded_length()
            + SelfDelimitingNumericValue::new(self.block_data_length()).encoded_length()
            + self.block_type_specific_data.len();

        if let Some(endpoint_identifier_references) = &self.endpoint_identifier_references {
            encoded_length += endpoint_identifier_references.encoded_length();
        }

        encoded_length
    }

    /// RFC 5050 - 4.5.2 Canonical Bundle Block Format
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, CanonicalBundleBlockError> {
        if self.block_processing_control_flags.block_contains_an_endpoint_identifier_reference_field() != self.endpoint_identifier_references.is_some() {
            return Err(CanonicalBundleBlockError::InconsistentEndpointIdentifierReferences);
        }

        if buffer.len() < self.encoded_length() {
            return Err(CanonicalBundleBlockError::InvalidLength);
        }

        buffer[0] = self.block_type_code;

        let block_processing_control_flags_start = BLOCK_TYPE_CODE_LENGTH;

        let mut position = match SelfDelimitingNumericValue::new(self.block_processing_control_flags.value).encode(&mut buffer[block_processing_control_flags_start..]) {
            Ok(block_processing_control_flags_length) => block_processing_control_flags_start + block_processing_control_flags_length,
            Err(error) => return Err(CanonicalBundleBlockError::SelfDelimitingNumericValueError(error)),
        };

        if let Some(endpoint_identifier_references) = &self.endpoint_identifier_references {
            let endpoint_identifier_references_start = position;

            position = match endpoint_identifier_references.encode(&mut buffer[endpoint_identifier_references_start..]) {
                Ok(endpoint_identifier_references_length) => endpoint_identifier_references_start + endpoint_identifier_references_length,
                Err(error) => return Err(CanonicalBundleBlockError::EndpointIdentifierError(error)),
            };
        }

        let block_data_length_start = position;

        let block_type_specific_data_start = match SelfDelimitingNumericValue::new(self.block_data_length()).encode(&mut buffer[block_data_length_start..]) {
            Ok(block_data_length_length) => block_data_length_start + block_data_length_length,
            Err(error) => return Err(CanonicalBundleBlockError::SelfDelimitingNumericValueError(error)),
        };

        let block_type_specific_data_end = block_type_specific_data_start + self.block_type_specific_data.len();

        buffer[block_type_specific_data_start..block_type_specific_data_end].copy_from_slice(self.block_type_specific_data);

        Ok(block_type_specific_data_end)
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::block_processing_control_flags::block_processing_control_flags::BlockProcessingControlFlags;
    use crate::protocol_data_unit::canonical_bundle_block::CanonicalBundleBlockError;
    use crate::protocol_data_unit::canonical_bundle_block::canonical_bundle_block::CanonicalBundleBlock;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_references::EndpointIdentifierReferences;

    #[test]
    fn encodes_and_decodes_a_bundle_payload_block() {
        let bundle_payload_block = CanonicalBundleBlock::bundle_payload_block(BlockProcessingControlFlags::new(1 << 3), &[0xAA, 0xBB]);
        let mut buffer = [0u8; 8];

        assert!(bundle_payload_block.is_bundle_payload_block());
        assert_eq!(bundle_payload_block.encode(&mut buffer), Ok(5));
        assert_eq!(&buffer[..5], &[0x01, 0x08, 0x02, 0xAA, 0xBB]);
        assert_eq!(CanonicalBundleBlock::decode(&buffer[..5]), Ok((bundle_payload_block, 5)));
        assert_eq!(bundle_payload_block.validate(), Ok(()));
    }

    #[test]
    fn encodes_and_decodes_endpoint_identifier_references() {
        let references = [EndpointIdentifierReference::new(0, 4), EndpointIdentifierReference::new(9, 13)];
        let block = CanonicalBundleBlock::new(192, BlockProcessingControlFlags::new(1 << 6), Some(EndpointIdentifierReferences::Decoded(&references)), &[0xCC]);
        let mut buffer = [0u8; 16];

        assert_eq!(block.encoded_length(), 9);
        assert_eq!(block.encode(&mut buffer), Ok(9));
        assert_eq!(&buffer[..9], &[0xC0, 0x40, 0x02, 0x00, 0x04, 0x09, 0x0D, 0x01, 0xCC]);
        assert_eq!(CanonicalBundleBlock::decode(&buffer[..9]), Ok((block, 9)));
        assert_eq!(block.validate(), Ok(()));
    }

    #[test]
    fn rejects_inconsistent_endpoint_identifier_references() {
        let mut buffer = [0u8; 16];
        let block = CanonicalBundleBlock::new(192, BlockProcessingControlFlags::new(1 << 6), None, &[]);

        assert_eq!(block.validate(), Err(CanonicalBundleBlockError::InconsistentEndpointIdentifierReferences));
        assert_eq!(block.encode(&mut buffer), Err(CanonicalBundleBlockError::InconsistentEndpointIdentifierReferences));
    }

    #[test]
    fn rejects_a_bundle_payload_block_with_endpoint_identifier_references() {
        let references = [EndpointIdentifierReference::new(0, 4)];
        let block = CanonicalBundleBlock::new(1, BlockProcessingControlFlags::new(1 << 6), Some(EndpointIdentifierReferences::Decoded(&references)), &[]);

        assert_eq!(block.validate(), Err(CanonicalBundleBlockError::BundlePayloadBlockContainsEndpointIdentifierReferences));
    }

    #[test]
    fn rejects_truncated_block_type_specific_data() {
        assert_eq!(CanonicalBundleBlock::decode(&[0x01, 0x08, 0x03, 0xAA]), Err(CanonicalBundleBlockError::InvalidLength));
        assert_eq!(CanonicalBundleBlock::decode(&[]), Err(CanonicalBundleBlockError::InvalidLength));
    }
}
