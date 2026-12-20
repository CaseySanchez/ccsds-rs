use crate::protocol_data_unit::administrative_record::RECORD_TYPE_CODE_AGGREGATE_CUSTODY_SIGNAL;
use crate::protocol_data_unit::administrative_record::RECORD_TYPE_CODE_CUSTODY_SIGNAL;
use crate::protocol_data_unit::administrative_record::RECORD_TYPE_CODE_MASK;
use crate::protocol_data_unit::administrative_record::RECORD_TYPE_CODE_SHIFT;
use crate::protocol_data_unit::bundle::BundleError;
use crate::protocol_data_unit::bundle::canonical_bundle_blocks::CanonicalBundleBlocks;
use crate::protocol_data_unit::canonical_bundle_block::canonical_bundle_block::CanonicalBundleBlock;
use crate::protocol_data_unit::custody_transfer_enhancement_block::BLOCK_TYPE_CODE_CUSTODY_TRANSFER_ENHANCEMENT_BLOCK;
use crate::protocol_data_unit::extended_class_of_service_block::ORDINAL_CUSTODY_SIGNAL;
use crate::protocol_data_unit::extended_class_of_service_block::ORDINAL_MAXIMUM;
use crate::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;
use crate::protocol_data_unit::primary_bundle_block::primary_bundle_block::PrimaryBundleBlock;

/// RFC 5050 - 4 Bundle Format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bundle<'a> {
    pub primary_bundle_block: PrimaryBundleBlock<'a>,
    pub canonical_bundle_blocks: CanonicalBundleBlocks<'a>,
}

impl<'a> Bundle<'a> {
    /// RFC 5050 - 4 Bundle Format
    pub fn new(primary_bundle_block: PrimaryBundleBlock<'a>, canonical_bundle_blocks: CanonicalBundleBlocks<'a>) -> Self {
        Self {
            primary_bundle_block,
            canonical_bundle_blocks,
        }
    }

    /// RFC 5050 - 4 Bundle Format
    pub fn decode(buffer: &'a [u8]) -> Result<(Self, usize), BundleError> {
        let primary_bundle_block_start = 0;

        let (primary_bundle_block, primary_bundle_block_length) = match PrimaryBundleBlock::decode(&buffer[primary_bundle_block_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(BundleError::PrimaryBundleBlockError(error)),
        };

        let primary_bundle_block_end = primary_bundle_block_start + primary_bundle_block_length;

        let canonical_bundle_blocks_start = primary_bundle_block_end;

        let (canonical_bundle_blocks, canonical_bundle_blocks_length) = match CanonicalBundleBlocks::decode(&buffer[canonical_bundle_blocks_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(error),
        };

        let canonical_bundle_blocks_end = canonical_bundle_blocks_start + canonical_bundle_blocks_length;

        Ok((Self::new(primary_bundle_block, canonical_bundle_blocks), canonical_bundle_blocks_end))
    }

    /// RFC 5050 - 4.5.3 Bundle Payload Block
    pub fn bundle_payload_block(&self) -> Option<CanonicalBundleBlock<'a>> {
        self.canonical_bundle_blocks.iter().find(|canonical_bundle_block| canonical_bundle_block.is_bundle_payload_block())
    }

    /// RFC 5050 - 4 Bundle Format
    pub fn validate(&self) -> Result<(), BundleError> {
        if let Err(error) = self.primary_bundle_block.validate() {
            return Err(BundleError::PrimaryBundleBlockError(error));
        }

        let administrative_record = self.primary_bundle_block.bundle_processing_control_flags.application_data_unit_is_an_administrative_record();
        let mut canonical_bundle_blocks = self.canonical_bundle_blocks.iter().peekable();
        let mut canonical_bundle_block_count = 0;
        let mut bundle_payload_block_seen = false;
        let mut custody_transfer_enhancement_block_seen = false;

        while let Some(canonical_bundle_block) = canonical_bundle_blocks.next() {
            if let Err(error) = canonical_bundle_block.validate() {
                return Err(BundleError::CanonicalBundleBlockError(error));
            }

            let block_processing_control_flags = canonical_bundle_block.block_processing_control_flags;

            if block_processing_control_flags.last_block() == canonical_bundle_blocks.peek().is_some() {
                return Err(BundleError::MisplacedLastBlock);
            }

            if bundle_payload_block_seen && block_processing_control_flags.block_must_be_replicated_in_every_fragment() {
                return Err(BundleError::ReplicatedBlockFollowsBundlePayloadBlock);
            }

            if administrative_record && block_processing_control_flags.transmit_status_report_if_block_cannot_be_processed() {
                return Err(BundleError::AdministrativeRecordRequestsBlockStatusReport);
            }

            if canonical_bundle_block.is_bundle_payload_block() {
                if bundle_payload_block_seen {
                    return Err(BundleError::MultipleBundlePayloadBlocks);
                }

                bundle_payload_block_seen = true;
            }

            if canonical_bundle_block.block_type_code == BLOCK_TYPE_CODE_CUSTODY_TRANSFER_ENHANCEMENT_BLOCK {
                if custody_transfer_enhancement_block_seen {
                    return Err(BundleError::MultipleCustodyTransferEnhancementBlocks);
                }

                custody_transfer_enhancement_block_seen = true;
            }

            canonical_bundle_block_count += 1;
        }

        if canonical_bundle_block_count == 0 {
            return Err(BundleError::MissingCanonicalBundleBlock);
        }

        Ok(())
    }

    /// CCSDS 734.2-B-1 - C3.1 Structural Constraints
    pub fn extended_class_of_service_block(&self, extended_class_of_service_block_type_code: u8) -> Result<Option<ExtendedClassOfServiceBlock>, BundleError> {
        let mut extended_class_of_service_block = None;
        let mut bundle_payload_block_seen = false;

        for canonical_bundle_block in self.canonical_bundle_blocks.iter() {
            if canonical_bundle_block.is_bundle_payload_block() {
                bundle_payload_block_seen = true;
            }

            if canonical_bundle_block.block_type_code != extended_class_of_service_block_type_code {
                continue;
            }

            if extended_class_of_service_block.is_some() {
                return Err(BundleError::MultipleExtendedClassOfServiceBlocks);
            }

            if bundle_payload_block_seen {
                return Err(BundleError::ExtendedClassOfServiceBlockFollowsBundlePayloadBlock);
            }

            if !canonical_bundle_block.block_processing_control_flags.block_must_be_replicated_in_every_fragment() {
                return Err(BundleError::ExtendedClassOfServiceBlockNotReplicated);
            }

            if canonical_bundle_block.endpoint_identifier_references.is_some() {
                return Err(BundleError::ExtendedClassOfServiceBlockContainsEndpointIdentifierReferences);
            }

            let decoded = match ExtendedClassOfServiceBlock::decode(canonical_bundle_block.block_type_specific_data) {
                Ok(decoded) => decoded,
                Err(error) => return Err(BundleError::ExtendedClassOfServiceBlockError(error)),
            };

            if let Err(error) = decoded.validate() {
                return Err(BundleError::ExtendedClassOfServiceBlockError(error));
            }

            let custody_signal = self.is_custody_signal();

            if (custody_signal && decoded.ordinal != ORDINAL_CUSTODY_SIGNAL) || (!custody_signal && decoded.ordinal > ORDINAL_MAXIMUM) {
                return Err(BundleError::InvalidOrdinal);
            }

            extended_class_of_service_block = Some(decoded);
        }

        Ok(extended_class_of_service_block)
    }

    fn is_custody_signal(&self) -> bool {
        if !self.primary_bundle_block.bundle_processing_control_flags.application_data_unit_is_an_administrative_record() {
            return false;
        }

        match self.bundle_payload_block() {
            Some(bundle_payload_block) => match bundle_payload_block.block_type_specific_data.first() {
                Some(record_type_code_and_flags) => {
                    let mut record_type_code = 0u8;

                    record_type_code |= (record_type_code_and_flags & RECORD_TYPE_CODE_MASK) >> RECORD_TYPE_CODE_SHIFT;

                    record_type_code == RECORD_TYPE_CODE_CUSTODY_SIGNAL || record_type_code == RECORD_TYPE_CODE_AGGREGATE_CUSTODY_SIGNAL
                },
                None => false,
            },
            None => false,
        }
    }

    /// RFC 5050 - 4 Bundle Format
    pub fn encoded_length(&self) -> usize {
        self.primary_bundle_block.encoded_length() + self.canonical_bundle_blocks.encoded_length()
    }

    /// RFC 5050 - 4 Bundle Format
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, BundleError> {
        if buffer.len() < self.encoded_length() {
            return Err(BundleError::InvalidLength);
        }

        let primary_bundle_block_start = 0;

        let primary_bundle_block_end = match self.primary_bundle_block.encode(&mut buffer[primary_bundle_block_start..]) {
            Ok(primary_bundle_block_length) => primary_bundle_block_start + primary_bundle_block_length,
            Err(error) => return Err(BundleError::PrimaryBundleBlockError(error)),
        };

        let canonical_bundle_blocks_start = primary_bundle_block_end;

        match self.canonical_bundle_blocks.encode(&mut buffer[canonical_bundle_blocks_start..]) {
            Ok(canonical_bundle_blocks_length) => Ok(canonical_bundle_blocks_start + canonical_bundle_blocks_length),
            Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::block_processing_control_flags::block_processing_control_flags::BlockProcessingControlFlags;
    use crate::protocol_data_unit::bundle::BundleError;
    use crate::protocol_data_unit::bundle::bundle::Bundle;
    use crate::protocol_data_unit::bundle::canonical_bundle_blocks::CanonicalBundleBlocks;
    use crate::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
    use crate::protocol_data_unit::canonical_bundle_block::canonical_bundle_block::CanonicalBundleBlock;
    use crate::protocol_data_unit::endpoint_identifier::dictionary::Dictionary;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_references::EndpointIdentifierReferences;
    use crate::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;
    use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
    use crate::protocol_data_unit::primary_bundle_block::primary_bundle_block::PrimaryBundleBlock;

    const DICTIONARY: &[u8] = b"ipn\x009.37\x002.1\x00";
    const EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE: u8 = 19;
    const REPLICATE: u64 = 1 << 0;
    const TRANSMIT_STATUS_REPORT: u64 = 1 << 1;
    const LAST_BLOCK: u64 = 1 << 3;
    const ENDPOINT_IDENTIFIER_REFERENCE_FIELD: u64 = 1 << 6;

    fn primary_bundle_block(flags: u64) -> PrimaryBundleBlock<'static> {
        PrimaryBundleBlock::new(
            BundleProcessingControlFlags::new(flags),
            EndpointIdentifierReference::new(0, 4),
            EndpointIdentifierReference::new(0, 9),
            EndpointIdentifierReference::new(0, 9),
            EndpointIdentifierReference::new(0, 9),
            CreationTimestamp::new(1000, 1),
            3600,
            Dictionary::new(DICTIONARY),
            None,
            None,
        )
    }

    fn block(block_type_code: u8, flags: u64, block_type_specific_data: &'static [u8]) -> CanonicalBundleBlock<'static> {
        CanonicalBundleBlock::new(block_type_code, BlockProcessingControlFlags::new(flags), None, block_type_specific_data)
    }

    #[test]
    fn encodes_and_decodes_a_bundle() {
        let blocks = [block(192, 0, &[0x01]), CanonicalBundleBlock::bundle_payload_block(BlockProcessingControlFlags::new(LAST_BLOCK), b"hello")];
        let bundle = Bundle::new(primary_bundle_block(0), CanonicalBundleBlocks::Decoded(&blocks));
        let mut buffer = [0u8; 64];
        let encoded_length = bundle.encoded_length();

        assert_eq!(bundle.encode(&mut buffer), Ok(encoded_length));
        assert_eq!(Bundle::decode(&buffer[..encoded_length]), Ok((bundle, encoded_length)));
        assert_eq!(bundle.validate(), Ok(()));
        assert_eq!(bundle.bundle_payload_block().unwrap().block_type_specific_data, b"hello");
    }

    #[test]
    fn rejects_structural_violations() {
        let cases: [(&[CanonicalBundleBlock], BundleError); 5] = [
            (&[], BundleError::MissingCanonicalBundleBlock),
            (&[block(1, 0, &[])], BundleError::MisplacedLastBlock),
            (&[block(1, LAST_BLOCK, &[]), block(192, LAST_BLOCK, &[])], BundleError::MisplacedLastBlock),
            (&[block(1, 0, &[]), block(1, LAST_BLOCK, &[])], BundleError::MultipleBundlePayloadBlocks),
            (&[block(1, 0, &[]), block(192, REPLICATE | LAST_BLOCK, &[])], BundleError::ReplicatedBlockFollowsBundlePayloadBlock),
        ];

        for (blocks, error) in cases {
            assert_eq!(Bundle::new(primary_bundle_block(0), CanonicalBundleBlocks::Decoded(blocks)).validate(), Err(error));
        }
    }

    #[test]
    fn rejects_block_status_reports_for_administrative_records() {
        let blocks = [block(1, TRANSMIT_STATUS_REPORT | LAST_BLOCK, &[])];

        assert_eq!(
            Bundle::new(primary_bundle_block(1 << 1), CanonicalBundleBlocks::Decoded(&blocks)).validate(),
            Err(BundleError::AdministrativeRecordRequestsBlockStatusReport)
        );
        assert_eq!(Bundle::new(primary_bundle_block(0), CanonicalBundleBlocks::Decoded(&blocks)).validate(), Ok(()));
    }

    #[test]
    fn rejects_a_second_custody_transfer_enhancement_block() {
        let blocks = [block(0x0a, 0, &[]), block(0x0a, 0, &[]), block(1, LAST_BLOCK, &[])];

        assert_eq!(
            Bundle::new(primary_bundle_block(0), CanonicalBundleBlocks::Decoded(&blocks)).validate(),
            Err(BundleError::MultipleCustodyTransferEnhancementBlocks)
        );
    }

    #[test]
    fn reads_the_extended_class_of_service_block() {
        let blocks = [block(EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE, REPLICATE, &[0x01, 0x64]), block(1, LAST_BLOCK, &[])];
        let bundle = Bundle::new(primary_bundle_block(0), CanonicalBundleBlocks::Decoded(&blocks));

        assert_eq!(bundle.extended_class_of_service_block(EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE), Ok(Some(ExtendedClassOfServiceBlock::new(true, false, false, 100, None))));
        assert_eq!(bundle.extended_class_of_service_block(20), Ok(None));
    }

    #[test]
    fn rejects_extended_class_of_service_block_violations() {
        let references = [EndpointIdentifierReference::new(0, 4)];
        let referencing = [
            CanonicalBundleBlock::new(
                EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE,
                BlockProcessingControlFlags::new(REPLICATE | ENDPOINT_IDENTIFIER_REFERENCE_FIELD),
                Some(EndpointIdentifierReferences::Decoded(&references)),
                &[0x00, 0x00],
            ),
            block(1, LAST_BLOCK, &[]),
        ];
        let cases: [(&[CanonicalBundleBlock], BundleError); 5] = [
            (
                &[block(EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE, REPLICATE, &[0x00, 0x00]), block(EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE, REPLICATE, &[0x00, 0x00]), block(1, LAST_BLOCK, &[])],
                BundleError::MultipleExtendedClassOfServiceBlocks,
            ),
            (&[block(1, 0, &[]), block(EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE, LAST_BLOCK, &[0x00, 0x00])], BundleError::ExtendedClassOfServiceBlockFollowsBundlePayloadBlock),
            (&[block(EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE, 0, &[0x00, 0x00]), block(1, LAST_BLOCK, &[])], BundleError::ExtendedClassOfServiceBlockNotReplicated),
            (&referencing, BundleError::ExtendedClassOfServiceBlockContainsEndpointIdentifierReferences),
            (&[block(EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE, REPLICATE, &[0x00, 0xFF]), block(1, LAST_BLOCK, &[])], BundleError::InvalidOrdinal),
        ];

        for (blocks, error) in cases {
            assert_eq!(Bundle::new(primary_bundle_block(0), CanonicalBundleBlocks::Decoded(blocks)).extended_class_of_service_block(EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE), Err(error));
        }
    }

    #[test]
    fn requires_ordinal_255_for_custody_signals() {
        let custody_signal = [block(EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE, REPLICATE, &[0x00, 0xFF]), block(1, LAST_BLOCK, &[0x20])];
        let wrong_ordinal = [block(EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE, REPLICATE, &[0x00, 0xFE]), block(1, LAST_BLOCK, &[0x40])];

        assert!(Bundle::new(primary_bundle_block(1 << 1), CanonicalBundleBlocks::Decoded(&custody_signal)).extended_class_of_service_block(EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE).is_ok());
        assert_eq!(
            Bundle::new(primary_bundle_block(1 << 1), CanonicalBundleBlocks::Decoded(&wrong_ordinal)).extended_class_of_service_block(EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE),
            Err(BundleError::InvalidOrdinal)
        );
    }
}
