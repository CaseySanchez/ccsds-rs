pub use crate::protocol_data_unit::security_header::SecurityHeaderError;
pub use crate::protocol_data_unit::security_header::SecurityHeaderLengths;

use crate::protocol_data_unit::security_header::SECURITY_HEADER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_LENGTH;
use crate::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_RESERVED_ALL_ONES;
use crate::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_RESERVED_ALL_ZEROS;

/// CCSDS 355.0-B-2 - 4.1.1 Security Header
pub struct SecurityHeaderMut<'a> {
    buffer: &'a mut [u8],
    security_header_lengths: SecurityHeaderLengths,
}

impl<'a> SecurityHeaderMut<'a> {
    /// CCSDS 355.0-B-2 - 4.1.1.1 General
    pub fn new(buffer: &'a mut [u8], security_header_lengths: SecurityHeaderLengths) -> Result<Self, SecurityHeaderError> {
        let security_header_length = security_header_lengths.security_header_length();

        if buffer.len() != security_header_length || security_header_length > SECURITY_HEADER_MAXIMUM_LENGTH {
            return Err(SecurityHeaderError::InvalidLength);
        }

        Ok(Self { buffer, security_header_lengths })
    }

    /// CCSDS 355.0-B-2 - 4.1.1 Security Header
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 355.0-B-2 - 4.1.1 Security Header
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 355.0-B-2 - 4.1.1.2 Security Parameter Index
    pub fn validate(&self) -> Result<(), SecurityHeaderError> {
        let security_parameter_index = self.security_parameter_index();

        if security_parameter_index == SECURITY_PARAMETER_INDEX_RESERVED_ALL_ZEROS || security_parameter_index == SECURITY_PARAMETER_INDEX_RESERVED_ALL_ONES {
            return Err(SecurityHeaderError::ReservedSecurityParameterIndex);
        }

        Ok(())
    }

    /// CCSDS 355.0-B-2 - 4.1.1.2 Security Parameter Index
    pub fn security_parameter_index(&self) -> u16 {
        let mut security_parameter_index = 0u16;

        security_parameter_index |= (self.buffer[0] as u16) << 8;
        security_parameter_index |= self.buffer[1] as u16;

        security_parameter_index
    }

    /// CCSDS 355.0-B-2 - 4.1.1.3 Initialization Vector
    pub fn initialization_vector(&self) -> &[u8] {
        let initialization_vector_start = SECURITY_PARAMETER_INDEX_LENGTH;
        let initialization_vector_end = initialization_vector_start + self.security_header_lengths.initialization_vector_length;

        &self.buffer[initialization_vector_start..initialization_vector_end]
    }

    /// CCSDS 355.0-B-2 - 4.1.1.4 Sequence Number
    pub fn sequence_number(&self) -> &[u8] {
        let initialization_vector_start = SECURITY_PARAMETER_INDEX_LENGTH;
        let initialization_vector_end = initialization_vector_start + self.security_header_lengths.initialization_vector_length;
        let sequence_number_start = initialization_vector_end;
        let sequence_number_end = sequence_number_start + self.security_header_lengths.sequence_number_length;

        &self.buffer[sequence_number_start..sequence_number_end]
    }

    /// CCSDS 355.0-B-2 - 4.1.1.5 Pad Length
    pub fn pad_length(&self) -> Option<u16> {
        let initialization_vector_start = SECURITY_PARAMETER_INDEX_LENGTH;
        let initialization_vector_end = initialization_vector_start + self.security_header_lengths.initialization_vector_length;
        let sequence_number_start = initialization_vector_end;
        let sequence_number_end = sequence_number_start + self.security_header_lengths.sequence_number_length;
        let pad_length_start = sequence_number_end;
        let pad_length_end = pad_length_start + self.security_header_lengths.pad_length_length;

        if pad_length_start == pad_length_end {
            return None;
        }

        let mut pad_length = 0u16;

        for octet in &self.buffer[pad_length_start..pad_length_end] {
            pad_length <<= 8;
            pad_length |= *octet as u16;
        }

        Some(pad_length)
    }

    /// CCSDS 355.0-B-2 - 4.1.1.2 Security Parameter Index
    pub fn set_security_parameter_index(&mut self, security_parameter_index: u16) -> Result<(), SecurityHeaderError> {
        if security_parameter_index == SECURITY_PARAMETER_INDEX_RESERVED_ALL_ZEROS || security_parameter_index == SECURITY_PARAMETER_INDEX_RESERVED_ALL_ONES {
            return Err(SecurityHeaderError::ReservedSecurityParameterIndex);
        }

        let security_parameter_index_start = 0usize;
        let security_parameter_index_end = security_parameter_index_start + SECURITY_PARAMETER_INDEX_LENGTH;

        self.buffer[security_parameter_index_start..security_parameter_index_end].copy_from_slice(&security_parameter_index.to_be_bytes());

        Ok(())
    }

    /// CCSDS 355.0-B-2 - 4.1.1.3 Initialization Vector
    pub fn initialization_vector_mut(&mut self) -> &mut [u8] {
        let initialization_vector_start = SECURITY_PARAMETER_INDEX_LENGTH;
        let initialization_vector_end = initialization_vector_start + self.security_header_lengths.initialization_vector_length;

        &mut self.buffer[initialization_vector_start..initialization_vector_end]
    }

    /// CCSDS 355.0-B-2 - 4.1.1.4 Sequence Number
    pub fn sequence_number_mut(&mut self) -> &mut [u8] {
        let initialization_vector_start = SECURITY_PARAMETER_INDEX_LENGTH;
        let initialization_vector_end = initialization_vector_start + self.security_header_lengths.initialization_vector_length;
        let sequence_number_start = initialization_vector_end;
        let sequence_number_end = sequence_number_start + self.security_header_lengths.sequence_number_length;

        &mut self.buffer[sequence_number_start..sequence_number_end]
    }

    /// CCSDS 355.0-B-2 - 4.1.1.5 Pad Length
    pub fn set_pad_length(&mut self, pad_length: u16) -> Result<(), SecurityHeaderError> {
        let initialization_vector_start = SECURITY_PARAMETER_INDEX_LENGTH;
        let initialization_vector_end = initialization_vector_start + self.security_header_lengths.initialization_vector_length;
        let sequence_number_start = initialization_vector_end;
        let sequence_number_end = sequence_number_start + self.security_header_lengths.sequence_number_length;
        let pad_length_start = sequence_number_end;
        let pad_length_end = pad_length_start + self.security_header_lengths.pad_length_length;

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

    /// CCSDS 355.0-B-2 - 4.1.1.3 Initialization Vector
    pub fn into_initialization_vector_mut(self) -> &'a mut [u8] {
        let initialization_vector_start = SECURITY_PARAMETER_INDEX_LENGTH;
        let initialization_vector_end = initialization_vector_start + self.security_header_lengths.initialization_vector_length;

        let buffer = self.buffer;

        &mut buffer[initialization_vector_start..initialization_vector_end]
    }

    /// CCSDS 355.0-B-2 - 4.1.1.4 Sequence Number
    pub fn into_sequence_number_mut(self) -> &'a mut [u8] {
        let initialization_vector_start = SECURITY_PARAMETER_INDEX_LENGTH;
        let initialization_vector_end = initialization_vector_start + self.security_header_lengths.initialization_vector_length;
        let sequence_number_start = initialization_vector_end;
        let sequence_number_end = sequence_number_start + self.security_header_lengths.sequence_number_length;

        let buffer = self.buffer;

        &mut buffer[sequence_number_start..sequence_number_end]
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
                assert_eq!(security_header.security_parameter_index(), 0x002A);
                assert_eq!(security_header.initialization_vector(), &[0xA1, 0xA2]);
                assert_eq!(security_header.sequence_number(), &[0x01, 0x02, 0x03]);
                assert_eq!(security_header.pad_length(), Some(0x04));
                assert_eq!(security_header.validate(), Ok(()));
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

    #[test]
    fn validates_security_parameter_index() {
        for (mut buffer, expected) in [([0x00, 0x2A, 0, 0, 0, 0, 0, 0], Ok(())), ([0x00, 0x00, 0, 0, 0, 0, 0, 0], Err(SecurityHeaderError::ReservedSecurityParameterIndex)), ([0xFF, 0xFF, 0, 0, 0, 0, 0, 0], Err(SecurityHeaderError::ReservedSecurityParameterIndex))] {
            match SecurityHeaderMut::new(&mut buffer, SECURITY_HEADER_LENGTHS) {
                Ok(security_header) => assert_eq!(security_header.validate(), expected),
                Err(security_header_error) => panic!("invalid security header: {:?}", security_header_error),
            }
        }
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 8];

        let mut security_header = match SecurityHeaderMut::new(&mut buffer, SECURITY_HEADER_LENGTHS) {
            Ok(security_header) => security_header,
            Err(security_header_error) => panic!("invalid security header: {:?}", security_header_error),
        };

        assert_eq!(security_header.buffer(), &[0u8; 8]);

        security_header.buffer_mut().fill(0xFF);

        assert_eq!(security_header.buffer(), &[0xFF; 8]);
        assert_eq!(buffer, [0xFF; 8]);
    }

    #[test]
    fn into_subfields_outlive_security_header_mut() {
        let mut buffer = [0u8; 8];

        let initialization_vector = match SecurityHeaderMut::new(&mut buffer, SECURITY_HEADER_LENGTHS) {
            Ok(security_header) => security_header.into_initialization_vector_mut(),
            Err(security_header_error) => panic!("invalid security header: {:?}", security_header_error),
        };

        initialization_vector.copy_from_slice(&[0xA1, 0xA2]);

        let sequence_number = match SecurityHeaderMut::new(&mut buffer, SECURITY_HEADER_LENGTHS) {
            Ok(security_header) => security_header.into_sequence_number_mut(),
            Err(security_header_error) => panic!("invalid security header: {:?}", security_header_error),
        };

        sequence_number.copy_from_slice(&[0x01, 0x02, 0x03]);

        assert_eq!(buffer, [0x00, 0x00, 0xA1, 0xA2, 0x01, 0x02, 0x03, 0x00]);
    }
}
