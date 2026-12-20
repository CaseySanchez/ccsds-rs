use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::DelayTolerantPayloadConditioningProtocolDataUnitError;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// CCSDS 734.2-B-1 - E4.5 Data Item Block
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataItemBlock<'a> {
    pub application_data_item: &'a [u8],
}

impl<'a> DataItemBlock<'a> {
    /// CCSDS 734.2-B-1 - E4.5 Data Item Block
    pub fn new(application_data_item: &'a [u8]) -> Self {
        Self { application_data_item }
    }

    /// CCSDS 734.2-B-1 - E4.5 Data Item Block
    pub fn decode(buffer: &'a [u8]) -> Result<(Self, usize), DelayTolerantPayloadConditioningProtocolDataUnitError> {
        let (application_data_item_length, application_data_item_length_length) = match SelfDelimitingNumericValue::decode(buffer) {
            Ok(decoded) => decoded,
            Err(error) => return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::SelfDelimitingNumericValueError(error)),
        };

        let application_data_item_start = application_data_item_length_length;

        let application_data_item_end = match usize::try_from(application_data_item_length.value) {
            Ok(length) => match application_data_item_start.checked_add(length) {
                Some(application_data_item_end) => application_data_item_end,
                None => return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidLength),
            },
            Err(_) => return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidLength),
        };

        if application_data_item_end > buffer.len() {
            return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidLength);
        }

        Ok((Self::new(&buffer[application_data_item_start..application_data_item_end]), application_data_item_end))
    }

    /// CCSDS 734.2-B-1 - E4.5 Data Item Block
    pub fn encoded_length(&self) -> usize {
        SelfDelimitingNumericValue::new(self.application_data_item.len() as u64).encoded_length() + self.application_data_item.len()
    }

    /// CCSDS 734.2-B-1 - E4.5 Data Item Block
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, DelayTolerantPayloadConditioningProtocolDataUnitError> {
        if buffer.len() < self.encoded_length() {
            return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidLength);
        }

        let application_data_item_length_length = match SelfDelimitingNumericValue::new(self.application_data_item.len() as u64).encode(buffer) {
            Ok(length) => length,
            Err(error) => return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::SelfDelimitingNumericValueError(error)),
        };

        let application_data_item_start = application_data_item_length_length;
        let application_data_item_end = application_data_item_start + self.application_data_item.len();

        buffer[application_data_item_start..application_data_item_end].copy_from_slice(self.application_data_item);

        Ok(application_data_item_end)
    }
}

/// CCSDS 734.2-B-1 - E4.5 Data Item Block
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataItemBlocks<'a> {
    pub buffer: &'a [u8],
}

impl<'a> Iterator for DataItemBlocks<'a> {
    type Item = DataItemBlock<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.buffer.is_empty() {
            return None;
        }

        match DataItemBlock::decode(self.buffer) {
            Ok((data_item_block, length)) => {
                self.buffer = &self.buffer[length..];

                Some(data_item_block)
            },
            Err(_) => {
                self.buffer = &[];

                None
            },
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::DelayTolerantPayloadConditioningProtocolDataUnitError;
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::data_item_block::DataItemBlock;
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::data_item_block::DataItemBlocks;

    #[test]
    fn encodes_and_decodes_a_data_item_block() {
        let mut buffer = [0u8; 8];
        let data_item_block = DataItemBlock::new(b"abc");
        let length = data_item_block.encode(&mut buffer).unwrap();

        assert_eq!(&buffer[..length], &[3, b'a', b'b', b'c']);
        assert_eq!(DataItemBlock::decode(&buffer[..length]), Ok((data_item_block, length)));
    }

    #[test]
    fn rejects_a_truncated_data_item_block() {
        assert_eq!(DataItemBlock::decode(&[3, b'a']), Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidLength));
    }

    #[test]
    fn rejects_a_small_buffer() {
        let mut buffer = [0u8; 3];

        assert_eq!(DataItemBlock::new(b"abc").encode(&mut buffer), Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidLength));
    }

    #[test]
    fn iterates_data_item_blocks() {
        let mut data_item_blocks = DataItemBlocks { buffer: &[1, b'a', 2, b'b', b'c'] };

        assert_eq!(data_item_blocks.next(), Some(DataItemBlock::new(b"a")));
        assert_eq!(data_item_blocks.next(), Some(DataItemBlock::new(b"bc")));
        assert_eq!(data_item_blocks.next(), None);
    }
}
