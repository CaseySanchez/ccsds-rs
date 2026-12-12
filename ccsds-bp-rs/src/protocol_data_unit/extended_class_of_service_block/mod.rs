use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

pub mod extended_class_of_service_block;

/// CCSDS 734.2-B-1 - C2 ECOS Block Format
pub const FLAGS_LENGTH: usize = 1;

/// CCSDS 734.2-B-1 - C2 ECOS Block Format
pub const ORDINAL_LENGTH: usize = 1;

/// CCSDS 734.2-B-1 - C2 ECOS Block Format
pub const FLAG_CRITICAL: u8 = 0x01;

/// CCSDS 734.2-B-1 - C2 ECOS Block Format
pub const FLAG_STREAMING: u8 = 0x02;

/// CCSDS 734.2-B-1 - C2 ECOS Block Format
pub const FLAG_FLOW_LABEL: u8 = 0x04;

/// CCSDS 734.2-B-1 - C2 ECOS Block Format
pub const FLAG_RELIABLE: u8 = 0x08;

/// CCSDS 734.2-B-1 - C3.1 Structural Constraints
pub const ORDINAL_MAXIMUM: u8 = 254;

/// CCSDS 734.2-B-1 - C3.1 Structural Constraints
pub const ORDINAL_CUSTODY_SIGNAL: u8 = 255;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtendedClassOfServiceBlockError {
    InvalidLength,
    InconsistentFlowLabel,
    SelfDelimitingNumericValueError(SelfDelimitingNumericValueError),
}
