pub mod security_header;
pub mod security_header_mut;

/// CCSDS 355.0-B-2 - 4.1.1.2 Security Parameter Index
pub const SECURITY_PARAMETER_INDEX_LENGTH: usize = 2;

/// CCSDS 355.0-B-2 - 4.1.1.2 Security Parameter Index
pub const SECURITY_PARAMETER_INDEX_RESERVED_ALL_ZEROS: u16 = 0x0000;

/// CCSDS 355.0-B-2 - 4.1.1.2 Security Parameter Index
pub const SECURITY_PARAMETER_INDEX_RESERVED_ALL_ONES: u16 = 0xFFFF;

/// CCSDS 355.0-B-2 - 4.1.1.1 General
pub const SECURITY_HEADER_MAXIMUM_LENGTH: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityHeaderError {
    InvalidLength,
    ReservedSecurityParameterIndex,
    AbsentPadLength,
    InvalidPadLength,
}

/// CCSDS 355.0-B-2 - 4.1.1 Security Header
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecurityHeaderLengths {
    pub initialization_vector_length: usize,
    pub sequence_number_length: usize,
    pub pad_length_length: usize,
}

impl SecurityHeaderLengths {
    /// CCSDS 355.0-B-2 - 4.1.1.1 General
    pub fn security_header_length(&self) -> usize {
        SECURITY_PARAMETER_INDEX_LENGTH + self.initialization_vector_length + self.sequence_number_length + self.pad_length_length
    }
}
