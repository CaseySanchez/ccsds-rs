use crate::protocol_data_unit::custody_transfer_enhancement_block::CustodyTransferEnhancementBlockError;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// CCSDS 734.2-B-1 - D3.3 Custody Transfer Enhancement Block
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustodyTransferEnhancementBlock<'a> {
    pub custody_identifier: u64,
    pub creator_custodian_endpoint_identifier: EndpointIdentifier<'a>,
}

impl<'a> CustodyTransferEnhancementBlock<'a> {
    /// CCSDS 734.2-B-1 - D3.3 Custody Transfer Enhancement Block
    pub fn new(custody_identifier: u64, creator_custodian_endpoint_identifier: EndpointIdentifier<'a>) -> Self {
        Self {
            custody_identifier,
            creator_custodian_endpoint_identifier,
        }
    }

    /// CCSDS 734.2-B-1 - D3.3 Custody Transfer Enhancement Block
    pub fn decode(block_type_specific_data: &'a [u8]) -> Result<Self, CustodyTransferEnhancementBlockError> {
        let custody_identifier_start = 0;

        let (custody_identifier, custody_identifier_length) = match SelfDelimitingNumericValue::decode(&block_type_specific_data[custody_identifier_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(CustodyTransferEnhancementBlockError::SelfDelimitingNumericValueError(error)),
        };

        let custody_identifier_end = custody_identifier_start + custody_identifier_length;

        let creator_custodian_endpoint_identifier_start = custody_identifier_end;

        match EndpointIdentifier::decode(&block_type_specific_data[creator_custodian_endpoint_identifier_start..]) {
            Ok(creator_custodian_endpoint_identifier) => Ok(Self::new(custody_identifier.value, creator_custodian_endpoint_identifier)),
            Err(error) => Err(CustodyTransferEnhancementBlockError::EndpointIdentifierError(error)),
        }
    }

    /// CCSDS 734.2-B-1 - D3.3 Custody Transfer Enhancement Block
    pub fn encoded_length(&self) -> usize {
        SelfDelimitingNumericValue::new(self.custody_identifier).encoded_length() + self.creator_custodian_endpoint_identifier.encoded_length()
    }

    /// CCSDS 734.2-B-1 - D3.3 Custody Transfer Enhancement Block
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, CustodyTransferEnhancementBlockError> {
        if buffer.len() < self.encoded_length() {
            return Err(CustodyTransferEnhancementBlockError::InvalidLength);
        }

        let custody_identifier_start = 0;

        let custody_identifier_end = match SelfDelimitingNumericValue::new(self.custody_identifier).encode(&mut buffer[custody_identifier_start..]) {
            Ok(custody_identifier_length) => custody_identifier_start + custody_identifier_length,
            Err(error) => return Err(CustodyTransferEnhancementBlockError::SelfDelimitingNumericValueError(error)),
        };

        let creator_custodian_endpoint_identifier_start = custody_identifier_end;

        match self.creator_custodian_endpoint_identifier.encode(&mut buffer[creator_custodian_endpoint_identifier_start..]) {
            Ok(creator_custodian_endpoint_identifier_length) => Ok(creator_custodian_endpoint_identifier_start + creator_custodian_endpoint_identifier_length),
            Err(error) => Err(CustodyTransferEnhancementBlockError::EndpointIdentifierError(error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::custody_transfer_enhancement_block::CustodyTransferEnhancementBlockError;
    use crate::protocol_data_unit::custody_transfer_enhancement_block::custody_transfer_enhancement_block::CustodyTransferEnhancementBlock;
    use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

    #[test]
    fn encodes_and_decodes_a_custody_transfer_enhancement_block() {
        let custody_transfer_enhancement_block = CustodyTransferEnhancementBlock::new(0x80, EndpointIdentifier::new(b"ipn", b"2.0").unwrap());
        let mut buffer = [0u8; 16];

        assert_eq!(custody_transfer_enhancement_block.encoded_length(), 9);
        assert_eq!(custody_transfer_enhancement_block.encode(&mut buffer), Ok(9));
        assert_eq!(&buffer[..9], b"\x81\x00ipn:2.0");
        assert_eq!(CustodyTransferEnhancementBlock::decode(&buffer[..9]), Ok(custody_transfer_enhancement_block));
    }

    #[test]
    fn rejects_malformed_block_data() {
        assert_eq!(
            CustodyTransferEnhancementBlock::decode(&[]),
            Err(CustodyTransferEnhancementBlockError::SelfDelimitingNumericValueError(SelfDelimitingNumericValueError::InvalidLength))
        );
        assert_eq!(
            CustodyTransferEnhancementBlock::decode(b"\x01none"),
            Err(CustodyTransferEnhancementBlockError::EndpointIdentifierError(EndpointIdentifierError::InvalidSchemeName))
        );
    }

    #[test]
    fn rejects_a_short_buffer() {
        let mut buffer = [0u8; 4];

        assert_eq!(
            CustodyTransferEnhancementBlock::new(1, EndpointIdentifier::null()).encode(&mut buffer),
            Err(CustodyTransferEnhancementBlockError::InvalidLength)
        );
    }
}
