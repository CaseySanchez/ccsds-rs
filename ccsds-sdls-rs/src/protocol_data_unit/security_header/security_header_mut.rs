pub use crate::protocol_data_unit::security_header::SecurityHeaderError;
pub use crate::protocol_data_unit::security_header::SecurityHeaderLengths;
pub use crate::protocol_data_unit::security_header::security_header::SecurityHeader;

use crate::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_LENGTH;
use crate::protocol_data_unit::security_header::is_reserved_security_parameter_index;
use crate::protocol_data_unit::security_header::validate_security_header_length;

/// CCSDS 355.0-B-2 - 4.1.1 Security Header
pub struct SecurityHeaderMut<'a> {
    pub buffer: &'a mut [u8],
    pub security_header_lengths: SecurityHeaderLengths,
}

impl<'a> SecurityHeaderMut<'a> {
    /// CCSDS 355.0-B-2 - 4.1.1.1 General
    pub fn new(buffer: &'a mut [u8], security_header_lengths: SecurityHeaderLengths) -> Result<Self, SecurityHeaderError> {
        if let Err(security_header_error) = validate_security_header_length(buffer, &security_header_lengths) {
            return Err(security_header_error);
        }

        Ok(Self { buffer, security_header_lengths })
    }

    /// CCSDS 355.0-B-2 - 4.1.1 Security Header
    pub fn security_header(&self) -> SecurityHeader<'_> {
        SecurityHeader {
            buffer: self.buffer,
            security_header_lengths: self.security_header_lengths,
        }
    }

    /// CCSDS 355.0-B-2 - 4.1.1.2 Security Parameter Index
    pub fn set_security_parameter_index(&mut self, security_parameter_index: u16) -> Result<(), SecurityHeaderError> {
        if is_reserved_security_parameter_index(security_parameter_index) {
            return Err(SecurityHeaderError::ReservedSecurityParameterIndex);
        }

        let security_parameter_index_start = 0usize;
        let security_parameter_index_end = security_parameter_index_start + SECURITY_PARAMETER_INDEX_LENGTH;

        self.buffer[security_parameter_index_start..security_parameter_index_end].copy_from_slice(&security_parameter_index.to_be_bytes());

        Ok(())
    }

    /// CCSDS 355.0-B-2 - 4.1.1.3 Initialization Vector
    pub fn initialization_vector_mut(&mut self) -> &mut [u8] {
        let (initialization_vector_start, initialization_vector_end) = self.security_header_lengths.initialization_vector_bounds();

        &mut self.buffer[initialization_vector_start..initialization_vector_end]
    }

    /// CCSDS 355.0-B-2 - 4.1.1.4 Sequence Number
    pub fn sequence_number_mut(&mut self) -> &mut [u8] {
        let (sequence_number_start, sequence_number_end) = self.security_header_lengths.sequence_number_bounds();

        &mut self.buffer[sequence_number_start..sequence_number_end]
    }

    /// CCSDS 355.0-B-2 - 4.1.1.5 Pad Length
    pub fn set_pad_length(&mut self, pad_length: u16) -> Result<(), SecurityHeaderError> {
        let (pad_length_start, pad_length_end) = self.security_header_lengths.pad_length_bounds();

        if pad_length_start == pad_length_end {
            return Err(SecurityHeaderError::AbsentPadLength);
        }

        let pad_length_octets = pad_length.to_be_bytes();
        let pad_length_octets_end = pad_length_octets.len();

        let pad_length_octets_start = match pad_length_octets_end.checked_sub(pad_length_end - pad_length_start) {
            Some(pad_length_octets_start) => pad_length_octets_start,
            None => return Err(SecurityHeaderError::InvalidLength),
        };

        let excess_octets_start = 0usize;
        let excess_octets_end = pad_length_octets_start;

        if pad_length_octets[excess_octets_start..excess_octets_end].iter().any(|octet| *octet != 0) {
            return Err(SecurityHeaderError::InvalidPadLength);
        }

        self.buffer[pad_length_start..pad_length_end].copy_from_slice(&pad_length_octets[pad_length_octets_start..pad_length_octets_end]);

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::security_header::SecurityHeaderError;
    use crate::protocol_data_unit::security_header::SecurityHeaderLengths;
    use crate::protocol_data_unit::security_header::security_header_mut::SecurityHeaderMut;

    const SECURITY_HEADER_LENGTHS: SecurityHeaderLengths = SecurityHeaderLengths {
        initialization_vector_length: 2,
        sequence_number_length: 3,
        pad_length_length: 1,
    };

    #[test]
    fn writes_each_field_in_place() {
        let mut buffer = [0u8; 8];

        match SecurityHeaderMut::new(&mut buffer, SECURITY_HEADER_LENGTHS) {
            Ok(mut security_header) => {
                assert_eq!(security_header.set_security_parameter_index(0x002A), Ok(()));
                security_header.initialization_vector_mut().copy_from_slice(&[0xA1, 0xA2]);
                security_header.sequence_number_mut().copy_from_slice(&[0x01, 0x02, 0x03]);
                assert_eq!(security_header.set_pad_length(0x04), Ok(()));
                assert_eq!(security_header.security_header().pad_length(), Some(0x04));
            },
            Err(security_header_error) => panic!("invalid security header: {:?}", security_header_error),
        }

        assert_eq!(buffer, [0x00, 0x2A, 0xA1, 0xA2, 0x01, 0x02, 0x03, 0x04]);
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 8];

        match SecurityHeaderMut::new(&mut buffer, SECURITY_HEADER_LENGTHS) {
            Ok(mut security_header) => {
                assert_eq!(security_header.set_security_parameter_index(0x0000), Err(SecurityHeaderError::ReservedSecurityParameterIndex));
                assert_eq!(security_header.set_security_parameter_index(0xFFFF), Err(SecurityHeaderError::ReservedSecurityParameterIndex));
                assert_eq!(security_header.set_pad_length(0x0100), Err(SecurityHeaderError::InvalidPadLength));
            },
            Err(security_header_error) => panic!("invalid security header: {:?}", security_header_error),
        }

        let mut buffer = [0u8; 2];
        let security_header_lengths = SecurityHeaderLengths {
            initialization_vector_length: 0,
            sequence_number_length: 0,
            pad_length_length: 0,
        };

        match SecurityHeaderMut::new(&mut buffer, security_header_lengths) {
            Ok(mut security_header) => assert_eq!(security_header.set_pad_length(0), Err(SecurityHeaderError::AbsentPadLength)),
            Err(security_header_error) => panic!("invalid security header: {:?}", security_header_error),
        }
    }
}
