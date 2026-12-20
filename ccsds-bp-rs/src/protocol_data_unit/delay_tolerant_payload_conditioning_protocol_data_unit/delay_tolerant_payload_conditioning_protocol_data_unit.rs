use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::DelayTolerantPayloadConditioningProtocolDataUnitError;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::ProtocolDataUnitType;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit_header::DelayTolerantPayloadConditioningProtocolDataUnitHeader;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::topic_block::TopicBlock;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::topic_block::TopicBlocks;

/// CCSDS 734.2-B-1 - E4.1 DTPC Protocol Data Unit Format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DelayTolerantPayloadConditioningProtocolDataUnit<'a> {
    pub header: DelayTolerantPayloadConditioningProtocolDataUnitHeader,
    pub content: &'a [u8],
}

impl<'a> DelayTolerantPayloadConditioningProtocolDataUnit<'a> {
    /// CCSDS 734.2-B-1 - E4.1 DTPC Protocol Data Unit Format
    pub fn decode(buffer: &'a [u8]) -> Result<Self, DelayTolerantPayloadConditioningProtocolDataUnitError> {
        let (header, header_length) = match DelayTolerantPayloadConditioningProtocolDataUnitHeader::decode(buffer) {
            Ok(decoded) => decoded,
            Err(error) => return Err(error),
        };

        let content_start = header_length;
        let content = &buffer[content_start..];

        match header.protocol_data_unit_type {
            ProtocolDataUnitType::Acknowledgment => {
                if !content.is_empty() {
                    return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidContent);
                }
            },
            ProtocolDataUnitType::Data => {
                if content.is_empty() {
                    return Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidContent);
                }

                let mut topic_block_start = 0;

                while topic_block_start < content.len() {
                    match TopicBlock::decode(&content[topic_block_start..]) {
                        Ok((_, length)) => topic_block_start += length,
                        Err(error) => return Err(error),
                    }
                }
            },
        }

        Ok(Self { header, content })
    }

    /// CCSDS 734.2-B-1 - E4.3 DTPC PDU Content
    pub fn topic_blocks(&self) -> TopicBlocks<'a> {
        TopicBlocks { buffer: self.content }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::DelayTolerantPayloadConditioningProtocolDataUnitError;
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::ProtocolDataUnitType;
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::DelayTolerantPayloadConditioningProtocolDataUnit;

    #[test]
    fn decodes_a_data_protocol_data_unit() {
        let buffer = [0b0000_0000, 3, 1, 7, 1, 1, b'a', 8, 1, 2, b'b', b'c'];
        let protocol_data_unit = DelayTolerantPayloadConditioningProtocolDataUnit::decode(&buffer).unwrap();
        let mut topic_blocks = protocol_data_unit.topic_blocks();

        assert_eq!(protocol_data_unit.header.protocol_data_unit_type, ProtocolDataUnitType::Data);
        assert_eq!(protocol_data_unit.header.profile_identifier, 3);
        assert_eq!(protocol_data_unit.header.payload_sequence_number, 1);
        assert_eq!(topic_blocks.next().unwrap().topic_identifier, 7);
        assert_eq!(topic_blocks.next().unwrap().topic_identifier, 8);
        assert_eq!(topic_blocks.next(), None);
    }

    #[test]
    fn decodes_an_acknowledgment_protocol_data_unit() {
        let protocol_data_unit = DelayTolerantPayloadConditioningProtocolDataUnit::decode(&[0b0000_0001, 3, 1]).unwrap();

        assert_eq!(protocol_data_unit.header.protocol_data_unit_type, ProtocolDataUnitType::Acknowledgment);
        assert!(protocol_data_unit.content.is_empty());
    }

    #[test]
    fn rejects_an_acknowledgment_with_content() {
        assert_eq!(DelayTolerantPayloadConditioningProtocolDataUnit::decode(&[0b0000_0001, 3, 1, 0]), Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidContent));
    }

    #[test]
    fn rejects_a_data_protocol_data_unit_without_topic_blocks() {
        assert_eq!(DelayTolerantPayloadConditioningProtocolDataUnit::decode(&[0b0000_0000, 3, 1]), Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidContent));
    }

    #[test]
    fn rejects_a_malformed_topic_block() {
        assert_eq!(DelayTolerantPayloadConditioningProtocolDataUnit::decode(&[0b0000_0000, 3, 1, 7, 2, 1, b'a']), Err(DelayTolerantPayloadConditioningProtocolDataUnitError::InvalidPayloadRecordCount));
    }
}
