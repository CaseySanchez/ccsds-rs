use crate::protocol_data_unit::bundle::BundleError;
use crate::protocol_data_unit::canonical_bundle_block::canonical_bundle_block::CanonicalBundleBlock;

/// RFC 5050 - 4 Bundle Format
#[derive(Debug, Clone, Copy)]
pub enum CanonicalBundleBlocks<'a> {
    Encoded(&'a [u8]),
    Decoded(&'a [CanonicalBundleBlock<'a>]),
}

impl<'a> CanonicalBundleBlocks<'a> {
    /// RFC 5050 - 4 Bundle Format
    pub fn decode(buffer: &'a [u8]) -> Result<(Self, usize), BundleError> {
        let mut canonical_bundle_blocks_end = 0;

        loop {
            let canonical_bundle_block_start = canonical_bundle_blocks_end;

            match CanonicalBundleBlock::decode(&buffer[canonical_bundle_block_start..]) {
                Ok((canonical_bundle_block, canonical_bundle_block_length)) => {
                    canonical_bundle_blocks_end = canonical_bundle_block_start + canonical_bundle_block_length;

                    if canonical_bundle_block.block_processing_control_flags.last_block() {
                        break;
                    }
                },
                Err(error) => return Err(BundleError::CanonicalBundleBlockError(error)),
            }
        }

        Ok((CanonicalBundleBlocks::Encoded(&buffer[..canonical_bundle_blocks_end]), canonical_bundle_blocks_end))
    }

    /// RFC 5050 - 4 Bundle Format
    pub fn iter(&self) -> CanonicalBundleBlockIterator<'a> {
        CanonicalBundleBlockIterator {
            canonical_bundle_blocks: *self,
            index: 0,
            position: 0,
        }
    }

    /// RFC 5050 - 4 Bundle Format
    pub fn encoded_length(&self) -> usize {
        match self {
            CanonicalBundleBlocks::Encoded(buffer) => buffer.len(),
            CanonicalBundleBlocks::Decoded(canonical_bundle_blocks) => canonical_bundle_blocks.iter().map(|canonical_bundle_block| canonical_bundle_block.encoded_length()).sum(),
        }
    }

    /// RFC 5050 - 4 Bundle Format
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, BundleError> {
        if buffer.len() < self.encoded_length() {
            return Err(BundleError::InvalidLength);
        }

        let mut canonical_bundle_blocks_end = 0;

        for canonical_bundle_block in self.iter() {
            let canonical_bundle_block_start = canonical_bundle_blocks_end;

            canonical_bundle_blocks_end = match canonical_bundle_block.encode(&mut buffer[canonical_bundle_block_start..]) {
                Ok(canonical_bundle_block_length) => canonical_bundle_block_start + canonical_bundle_block_length,
                Err(error) => return Err(BundleError::CanonicalBundleBlockError(error)),
            };
        }

        Ok(canonical_bundle_blocks_end)
    }
}

impl PartialEq for CanonicalBundleBlocks<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}

impl Eq for CanonicalBundleBlocks<'_> {}

/// RFC 5050 - 4 Bundle Format
#[derive(Debug, Clone)]
pub struct CanonicalBundleBlockIterator<'a> {
    canonical_bundle_blocks: CanonicalBundleBlocks<'a>,
    index: usize,
    position: usize,
}

impl<'a> Iterator for CanonicalBundleBlockIterator<'a> {
    type Item = CanonicalBundleBlock<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.canonical_bundle_blocks {
            CanonicalBundleBlocks::Encoded(buffer) => {
                if self.position >= buffer.len() {
                    return None;
                }

                let canonical_bundle_block_start = self.position;

                match CanonicalBundleBlock::decode(&buffer[canonical_bundle_block_start..]) {
                    Ok((canonical_bundle_block, canonical_bundle_block_length)) => {
                        self.position = canonical_bundle_block_start + canonical_bundle_block_length;

                        Some(canonical_bundle_block)
                    },
                    Err(_) => None,
                }
            },
            CanonicalBundleBlocks::Decoded(canonical_bundle_blocks) => {
                let canonical_bundle_block = canonical_bundle_blocks.get(self.index).copied();

                self.index += 1;

                canonical_bundle_block
            },
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::block_processing_control_flags::block_processing_control_flags::BlockProcessingControlFlags;
    use crate::protocol_data_unit::bundle::BundleError;
    use crate::protocol_data_unit::bundle::canonical_bundle_blocks::CanonicalBundleBlocks;
    use crate::protocol_data_unit::canonical_bundle_block::CanonicalBundleBlockError;
    use crate::protocol_data_unit::canonical_bundle_block::canonical_bundle_block::CanonicalBundleBlock;

    #[test]
    fn decodes_through_the_last_block() {
        let blocks = [
            CanonicalBundleBlock::new(192, BlockProcessingControlFlags::new(0), None, &[0x01]),
            CanonicalBundleBlock::bundle_payload_block(BlockProcessingControlFlags::new(1 << 3), &[0xAA, 0xBB]),
        ];
        let mut buffer = [0u8; 16];

        assert_eq!(CanonicalBundleBlocks::Decoded(&blocks).encode(&mut buffer), Ok(9));
        buffer[9] = 0xFF;

        let (canonical_bundle_blocks, canonical_bundle_blocks_length) = CanonicalBundleBlocks::decode(&buffer[..10]).unwrap();

        assert_eq!(canonical_bundle_blocks_length, 9);
        assert_eq!(canonical_bundle_blocks, CanonicalBundleBlocks::Decoded(&blocks));
        assert_eq!(canonical_bundle_blocks.encoded_length(), 9);
    }

    #[test]
    fn rejects_blocks_without_a_last_block() {
        assert_eq!(
            CanonicalBundleBlocks::decode(&[0x01, 0x00, 0x00]),
            Err(BundleError::CanonicalBundleBlockError(CanonicalBundleBlockError::InvalidLength))
        );
    }
}
