pub use crate::protocol_data_unit::security_header::SecurityHeaderError;
pub use crate::protocol_data_unit::security_header::SecurityHeaderLengths;

use crate::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_LENGTH;
use crate::protocol_data_unit::security_header::is_reserved_security_parameter_index;
use crate::protocol_data_unit::security_header::validate_security_header_length;

/// CCSDS 355.0-B-2 - 4.1.1 Security Header
pub struct SecurityHeader<'a> {
    pub buffer: &'a [u8],
    pub security_header_lengths: SecurityHeaderLengths,
}

impl<'a> SecurityHeader<'a> {
    /// CCSDS 355.0-B-2 - 4.1.1.1 General
    pub fn new(buffer: &'a [u8], security_header_lengths: SecurityHeaderLengths) -> Result<Self, SecurityHeaderError> {
        if let Err(security_header_error) = validate_security_header_length(buffer, &security_header_lengths) {
            return Err(security_header_error);
        }

        let security_header = Self { buffer, security_header_lengths };

        if is_reserved_security_parameter_index(security_header.security_parameter_index()) {
            return Err(SecurityHeaderError::ReservedSecurityParameterIndex);
        }

        Ok(security_header)
    }

    /// CCSDS 355.0-B-2 - 4.1.1.2 Security Parameter Index
    pub fn security_parameter_index(&self) -> u16 {
        security_parameter_index(self.buffer)
    }

    /// CCSDS 355.0-B-2 - 4.1.1.3 Initialization Vector
    pub fn initialization_vector(&self) -> &'a [u8] {
        let (initialization_vector_start, initialization_vector_end) = self.security_header_lengths.initialization_vector_bounds();

        &self.buffer[initialization_vector_start..initialization_vector_end]
    }

    /// CCSDS 355.0-B-2 - 4.1.1.4 Sequence Number
    pub fn sequence_number(&self) -> &'a [u8] {
        let (sequence_number_start, sequence_number_end) = self.security_header_lengths.sequence_number_bounds();

        &self.buffer[sequence_number_start..sequence_number_end]
    }

    /// CCSDS 355.0-B-2 - 4.1.1.5 Pad Length
    pub fn pad_length(&self) -> Option<u16> {
        let (pad_length_start, pad_length_end) = self.security_header_lengths.pad_length_bounds();

        if pad_length_start == pad_length_end {
            return None;
        }

        let mut pad_length = 0u16;

        for octet in &self.buffer[pad_length_start..pad_length_end] {
            pad_length = (pad_length << 8) | u16::from(*octet);
        }

        Some(pad_length)
    }
}

/// CCSDS 355.0-B-2 - 4.1.1.2 Security Parameter Index
pub(crate) fn security_parameter_index(buffer: &[u8]) -> u16 {
    let security_parameter_index_start = 0usize;
    let security_parameter_index_end = security_parameter_index_start + SECURITY_PARAMETER_INDEX_LENGTH;

    let mut security_parameter_index = 0u16;

    for octet in &buffer[security_parameter_index_start..security_parameter_index_end] {
        security_parameter_index = (security_parameter_index << 8) | u16::from(*octet);
    }

    security_parameter_index
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::security_header::SecurityHeaderError;
    use crate::protocol_data_unit::security_header::SecurityHeaderLengths;
    use crate::protocol_data_unit::security_header::security_header::SecurityHeader;

    const SECURITY_HEADER_LENGTHS: SecurityHeaderLengths = SecurityHeaderLengths {
        initialization_vector_length: 2,
        sequence_number_length: 3,
        pad_length_length: 1,
    };

    #[test]
    fn reads_each_field() {
        let buffer = [0x00, 0x2A, 0xA1, 0xA2, 0x01, 0x02, 0x03, 0x04];

        match SecurityHeader::new(&buffer, SECURITY_HEADER_LENGTHS) {
            Ok(security_header) => {
                assert_eq!(security_header.security_parameter_index(), 0x002A);
                assert_eq!(security_header.initialization_vector(), &[0xA1, 0xA2]);
                assert_eq!(security_header.sequence_number(), &[0x01, 0x02, 0x03]);
                assert_eq!(security_header.pad_length(), Some(0x04));
            },
            Err(security_header_error) => panic!("invalid security header: {:?}", security_header_error),
        }
    }

    #[test]
    fn reads_security_parameter_index_only() {
        let buffer = [0x12, 0x34];
        let security_header_lengths = SecurityHeaderLengths {
            initialization_vector_length: 0,
            sequence_number_length: 0,
            pad_length_length: 0,
        };

        match SecurityHeader::new(&buffer, security_header_lengths) {
            Ok(security_header) => {
                assert_eq!(security_header.security_parameter_index(), 0x1234);
                assert!(security_header.initialization_vector().is_empty());
                assert!(security_header.sequence_number().is_empty());
                assert_eq!(security_header.pad_length(), None);
            },
            Err(security_header_error) => panic!("invalid security header: {:?}", security_header_error),
        }
    }

    #[test]
    fn rejects_invalid_length() {
        let buffer = [0x00, 0x2A, 0xA1];

        assert_eq!(SecurityHeader::new(&buffer, SECURITY_HEADER_LENGTHS).err(), Some(SecurityHeaderError::InvalidLength));

        let buffer = [0x00; 65];
        let security_header_lengths = SecurityHeaderLengths {
            initialization_vector_length: 32,
            sequence_number_length: 30,
            pad_length_length: 1,
        };

        assert_eq!(SecurityHeader::new(&buffer, security_header_lengths).err(), Some(SecurityHeaderError::InvalidLength));
    }

    #[test]
    fn rejects_reserved_security_parameter_index() {
        assert_eq!(SecurityHeader::new(&[0x00, 0x00, 0, 0, 0, 0, 0, 0], SECURITY_HEADER_LENGTHS).err(), Some(SecurityHeaderError::ReservedSecurityParameterIndex));
        assert_eq!(SecurityHeader::new(&[0xFF, 0xFF, 0, 0, 0, 0, 0, 0], SECURITY_HEADER_LENGTHS).err(), Some(SecurityHeaderError::ReservedSecurityParameterIndex));
    }
}
