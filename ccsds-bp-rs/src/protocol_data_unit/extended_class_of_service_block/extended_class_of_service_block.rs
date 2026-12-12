use crate::protocol_data_unit::extended_class_of_service_block::ExtendedClassOfServiceBlockError;
use crate::protocol_data_unit::extended_class_of_service_block::FLAG_CRITICAL;
use crate::protocol_data_unit::extended_class_of_service_block::FLAG_FLOW_LABEL;
use crate::protocol_data_unit::extended_class_of_service_block::FLAG_RELIABLE;
use crate::protocol_data_unit::extended_class_of_service_block::FLAG_STREAMING;
use crate::protocol_data_unit::extended_class_of_service_block::FLAGS_LENGTH;
use crate::protocol_data_unit::extended_class_of_service_block::ORDINAL_LENGTH;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// CCSDS 734.2-B-1 - C2 ECOS Block Format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtendedClassOfServiceBlock {
    pub flags: u8,
    pub ordinal: u8,
    pub flow_label: Option<u64>,
}

impl ExtendedClassOfServiceBlock {
    /// CCSDS 734.2-B-1 - C2 ECOS Block Format
    pub fn new(critical: bool, streaming: bool, reliable: bool, ordinal: u8, flow_label: Option<u64>) -> Self {
        let mut flags = 0u8;

        if critical {
            flags |= FLAG_CRITICAL;
        }

        if streaming {
            flags |= FLAG_STREAMING;
        }

        if flow_label.is_some() {
            flags |= FLAG_FLOW_LABEL;
        }

        if reliable {
            flags |= FLAG_RELIABLE;
        }

        Self { flags, ordinal, flow_label }
    }

    /// CCSDS 734.2-B-1 - C2 ECOS Block Format
    pub fn decode(block_type_specific_data: &[u8]) -> Result<Self, ExtendedClassOfServiceBlockError> {
        if block_type_specific_data.len() < FLAGS_LENGTH + ORDINAL_LENGTH {
            return Err(ExtendedClassOfServiceBlockError::InvalidLength);
        }

        let flags = block_type_specific_data[0];
        let ordinal = block_type_specific_data[FLAGS_LENGTH];

        let flow_label_start = FLAGS_LENGTH + ORDINAL_LENGTH;
        let mut flow_label = None;
        let mut flow_label_end = flow_label_start;

        if flags & FLAG_FLOW_LABEL != 0 {
            match SelfDelimitingNumericValue::decode(&block_type_specific_data[flow_label_start..]) {
                Ok((decoded, flow_label_length)) => {
                    flow_label = Some(decoded.value);
                    flow_label_end = flow_label_start + flow_label_length;
                },
                Err(error) => return Err(ExtendedClassOfServiceBlockError::SelfDelimitingNumericValueError(error)),
            }
        }

        if flow_label_end != block_type_specific_data.len() {
            return Err(ExtendedClassOfServiceBlockError::InvalidLength);
        }

        Ok(Self { flags, ordinal, flow_label })
    }

    /// CCSDS 734.2-B-1 - C2 ECOS Block Format
    pub fn critical(&self) -> bool {
        let mut critical = 0u8;

        critical |= self.flags & FLAG_CRITICAL;

        critical != 0
    }

    /// CCSDS 734.2-B-1 - C2 ECOS Block Format
    pub fn streaming(&self) -> bool {
        let mut streaming = 0u8;

        streaming |= self.flags & FLAG_STREAMING;

        streaming != 0
    }

    /// CCSDS 734.2-B-1 - C2 ECOS Block Format
    pub fn reliable(&self) -> bool {
        let mut reliable = 0u8;

        reliable |= self.flags & FLAG_RELIABLE;

        reliable != 0
    }

    /// CCSDS 734.2-B-1 - C3.1 Structural Constraints
    pub fn validate(&self) -> Result<(), ExtendedClassOfServiceBlockError> {
        let mut flow_label_flag = 0u8;

        flow_label_flag |= self.flags & FLAG_FLOW_LABEL;

        if (flow_label_flag != 0) != self.flow_label.is_some() {
            return Err(ExtendedClassOfServiceBlockError::InconsistentFlowLabel);
        }

        Ok(())
    }

    /// CCSDS 734.2-B-1 - C2 ECOS Block Format
    pub fn encoded_length(&self) -> usize {
        match self.flow_label {
            Some(flow_label) => FLAGS_LENGTH + ORDINAL_LENGTH + SelfDelimitingNumericValue::new(flow_label).encoded_length(),
            None => FLAGS_LENGTH + ORDINAL_LENGTH,
        }
    }

    /// CCSDS 734.2-B-1 - C2 ECOS Block Format
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, ExtendedClassOfServiceBlockError> {
        if let Err(error) = self.validate() {
            return Err(error);
        }

        if buffer.len() < self.encoded_length() {
            return Err(ExtendedClassOfServiceBlockError::InvalidLength);
        }

        buffer[0] = self.flags;
        buffer[FLAGS_LENGTH] = self.ordinal;

        let flow_label_start = FLAGS_LENGTH + ORDINAL_LENGTH;

        match self.flow_label {
            Some(flow_label) => match SelfDelimitingNumericValue::new(flow_label).encode(&mut buffer[flow_label_start..]) {
                Ok(flow_label_length) => Ok(flow_label_start + flow_label_length),
                Err(error) => Err(ExtendedClassOfServiceBlockError::SelfDelimitingNumericValueError(error)),
            },
            None => Ok(flow_label_start),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::extended_class_of_service_block::ExtendedClassOfServiceBlockError;
    use crate::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;

    #[test]
    fn encodes_and_decodes_without_a_flow_label() {
        let extended_class_of_service_block = ExtendedClassOfServiceBlock::new(true, false, true, 100, None);
        let mut buffer = [0u8; 4];

        assert_eq!(extended_class_of_service_block.encode(&mut buffer), Ok(2));
        assert_eq!(&buffer[..2], &[0x09, 100]);
        assert_eq!(ExtendedClassOfServiceBlock::decode(&buffer[..2]), Ok(extended_class_of_service_block));
        assert!(extended_class_of_service_block.critical());
        assert!(!extended_class_of_service_block.streaming());
        assert!(extended_class_of_service_block.reliable());
    }

    #[test]
    fn encodes_and_decodes_a_flow_label() {
        let extended_class_of_service_block = ExtendedClassOfServiceBlock::new(false, true, false, 0, Some(0x80));
        let mut buffer = [0u8; 8];

        assert_eq!(extended_class_of_service_block.encoded_length(), 4);
        assert_eq!(extended_class_of_service_block.encode(&mut buffer), Ok(4));
        assert_eq!(&buffer[..4], &[0x06, 0x00, 0x81, 0x00]);
        assert_eq!(ExtendedClassOfServiceBlock::decode(&buffer[..4]), Ok(extended_class_of_service_block));
        assert!(extended_class_of_service_block.streaming());
    }

    #[test]
    fn rejects_an_inconsistent_flow_label() {
        let mut buffer = [0u8; 8];
        let extended_class_of_service_block = ExtendedClassOfServiceBlock {
            flags: 0x04,
            ordinal: 0,
            flow_label: None,
        };

        assert_eq!(extended_class_of_service_block.validate(), Err(ExtendedClassOfServiceBlockError::InconsistentFlowLabel));
        assert_eq!(extended_class_of_service_block.encode(&mut buffer), Err(ExtendedClassOfServiceBlockError::InconsistentFlowLabel));
    }

    #[test]
    fn rejects_a_block_data_length_other_than_two_plus_the_flow_label_length() {
        assert_eq!(ExtendedClassOfServiceBlock::decode(&[0x00]), Err(ExtendedClassOfServiceBlockError::InvalidLength));
        assert_eq!(ExtendedClassOfServiceBlock::decode(&[0x00, 0x00, 0x01]), Err(ExtendedClassOfServiceBlockError::InvalidLength));
        assert_eq!(ExtendedClassOfServiceBlock::decode(&[0x04, 0x00, 0x01, 0x01]), Err(ExtendedClassOfServiceBlockError::InvalidLength));
    }
}
