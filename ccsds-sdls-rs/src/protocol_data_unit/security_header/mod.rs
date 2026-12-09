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

    /// CCSDS 355.0-B-2 - 4.1.1.3 Initialization Vector
    pub(crate) fn initialization_vector_bounds(&self) -> (usize, usize) {
        let initialization_vector_start = SECURITY_PARAMETER_INDEX_LENGTH;
        let initialization_vector_end = initialization_vector_start + self.initialization_vector_length;

        (initialization_vector_start, initialization_vector_end)
    }

    /// CCSDS 355.0-B-2 - 4.1.1.4 Sequence Number
    pub(crate) fn sequence_number_bounds(&self) -> (usize, usize) {
        let (_, initialization_vector_end) = self.initialization_vector_bounds();
        let sequence_number_start = initialization_vector_end;
        let sequence_number_end = sequence_number_start + self.sequence_number_length;

        (sequence_number_start, sequence_number_end)
    }

    /// CCSDS 355.0-B-2 - 4.1.1.5 Pad Length
    pub(crate) fn pad_length_bounds(&self) -> (usize, usize) {
        let (_, sequence_number_end) = self.sequence_number_bounds();
        let pad_length_start = sequence_number_end;
        let pad_length_end = pad_length_start + self.pad_length_length;

        (pad_length_start, pad_length_end)
    }
}

/// CCSDS 355.0-B-2 - 4.1.1.1 General
pub(crate) fn validate_security_header_length(buffer: &[u8], security_header_lengths: &SecurityHeaderLengths) -> Result<(), SecurityHeaderError> {
    let security_header_length = security_header_lengths.security_header_length();

    if buffer.len() != security_header_length || security_header_length > SECURITY_HEADER_MAXIMUM_LENGTH {
        return Err(SecurityHeaderError::InvalidLength);
    }

    Ok(())
}

/// CCSDS 355.0-B-2 - 4.1.1.2 Security Parameter Index
pub(crate) fn is_reserved_security_parameter_index(security_parameter_index: u16) -> bool {
    security_parameter_index == SECURITY_PARAMETER_INDEX_RESERVED_ALL_ZEROS || security_parameter_index == SECURITY_PARAMETER_INDEX_RESERVED_ALL_ONES
}
