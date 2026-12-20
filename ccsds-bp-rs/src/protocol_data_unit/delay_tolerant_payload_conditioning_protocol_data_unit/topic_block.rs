use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::DelayTolerantPayloadConditioningProtocolDataUnitError;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::data_item_block::DataItemBlock;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::data_item_block::DataItemBlocks;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// CCSDS 734.2-B-1 - E4.4 Topic Block
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopicBlock<'a> {
    pub topic_identifier: u64,
    pub payload_record_count: u64,
    pub topic_block_body: &'a [u8],
}

impl<'a> TopicBlock<'a> {
    /// CCSDS 734.2-B-1 - E4.4 Topic Block
    pub fn decode(buffer: &'a [u8]) -> Result<(Self, usize), DelayTolerantPayloadConditioningProtocolDataUnitError> {
        let topic_identifier_start = 0;

        let (topic_identifier, topic_identifier_length) = match SelfDelimitingNumericValue::decode(&buffer[topic_identifier_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::SelfDelimitingNumericValueError(error)),
        };

        let topic_identifier_end = topic_identifier_start + topic_identifier_length;
        let payload_record_count_start = topic_identifier_end;

        let (payload_record_count, payload_record_count_length) = match SelfDelimitingNumericValue::decode(&buffer[payload_record_count_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::SelfDelimitingNumericValueError(error)),
        };

        let payload_record_count_end = payload_record_count_start + payload_record_count_length;
        let topic_block_body_start = payload_record_count_end;
        let mut topic_block_body_end = topic_block_body_start;

        for _ in 0..payload_record_count.value {
            match DataItemBlock::decode(&buffer[topic_block_body_end..]) {
                Ok((_, length)) => topic_block_body_end += length,
                Err(_) => return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidPayloadRecordCount),
            }
        }

        let topic_block = Self {
            topic_identifier: topic_identifier.value,
            payload_record_count: payload_record_count.value,
            topic_block_body: &buffer[topic_block_body_start..topic_block_body_end],
        };

        Ok((topic_block, topic_block_body_end))
    }

    /// CCSDS 734.2-B-1 - E4.4 Topic Block
    pub fn data_item_blocks(&self) -> DataItemBlocks<'a> {
        DataItemBlocks { buffer: self.topic_block_body }
    }

    /// CCSDS 734.2-B-1 - E4.4 Topic Block
    pub fn encode_header(topic_identifier: u64, payload_record_count: u64, buffer: &mut [u8]) -> Result<usize, DelayTolerantPayloadConditioningProtocolDataUnitError> {
        let topic_identifier_start = 0;

        let topic_identifier_length = match SelfDelimitingNumericValue::new(topic_identifier).encode(&mut buffer[topic_identifier_start..]) {
            Ok(length) => length,
            Err(_) => return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidLength),
        };

        let topic_identifier_end = topic_identifier_start + topic_identifier_length;
        let payload_record_count_start = topic_identifier_end;

        let payload_record_count_length = match SelfDelimitingNumericValue::new(payload_record_count).encode(&mut buffer[payload_record_count_start..]) {
            Ok(length) => length,
            Err(_) => return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidLength),
        };

        Ok(payload_record_count_start + payload_record_count_length)
    }
}

/// CCSDS 734.2-B-1 - E4.3 DTPC PDU Content
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopicBlocks<'a> {
    pub buffer: &'a [u8],
}

impl<'a> Iterator for TopicBlocks<'a> {
    type Item = TopicBlock<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.buffer.is_empty() {
            return None;
        }

        match TopicBlock::decode(self.buffer) {
            Ok((topic_block, length)) => {
                self.buffer = &self.buffer[length..];

                Some(topic_block)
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
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::topic_block::TopicBlock;
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::topic_block::TopicBlocks;

    #[test]
    fn decodes_a_topic_block() {
        let buffer = [7, 2, 1, b'a', 2, b'b', b'c', 9];
        let (topic_block, length) = TopicBlock::decode(&buffer).unwrap();
        let mut data_item_blocks = topic_block.data_item_blocks();

        assert_eq!(length, 7);
        assert_eq!(topic_block.topic_identifier, 7);
        assert_eq!(topic_block.payload_record_count, 2);
        assert_eq!(data_item_blocks.next(), Some(DataItemBlock::new(b"a")));
        assert_eq!(data_item_blocks.next(), Some(DataItemBlock::new(b"bc")));
        assert_eq!(data_item_blocks.next(), None);
    }

    #[test]
    fn rejects_a_payload_record_count_exceeding_the_body() {
        assert_eq!(TopicBlock::decode(&[7, 2, 1, b'a']), Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidPayloadRecordCount));
    }

    #[test]
    fn encodes_a_topic_block_header() {
        let mut buffer = [0u8; 4];

        assert_eq!(TopicBlock::encode_header(200, 1, &mut buffer), Ok(3));
        assert_eq!(&buffer[..3], &[0x81, 0x48, 1]);
        assert_eq!(TopicBlock::encode_header(200, 1, &mut buffer[..2]), Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidLength));
    }

    #[test]
    fn iterates_topic_blocks() {
        let mut topic_blocks = TopicBlocks { buffer: &[1, 1, 1, b'a', 2, 1, 1, b'b'] };

        assert_eq!(topic_blocks.next().unwrap().topic_identifier, 1);
        assert_eq!(topic_blocks.next().unwrap().topic_identifier, 2);
        assert_eq!(topic_blocks.next(), None);
    }
}
