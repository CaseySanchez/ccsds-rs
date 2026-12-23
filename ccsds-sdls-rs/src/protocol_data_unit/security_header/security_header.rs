pub use crate::protocol_data_unit::security_header::SecurityHeaderError;
pub use crate::protocol_data_unit::security_header::SecurityHeaderLengths;

use crate::protocol_data_unit::security_header::SECURITY_HEADER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_LENGTH;
use crate::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_RESERVED_ALL_ONES;
use crate::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_RESERVED_ALL_ZEROS;

/// CCSDS 355.0-B-2 - 4.1.1 Security Header
pub struct SecurityHeader<'a> {
    buffer: &'a [u8],
    security_header_lengths: SecurityHeaderLengths,
}

impl<'a> SecurityHeader<'a> {
    /// CCSDS 355.0-B-2 - 4.1.1.1 General
    pub fn new(buffer: &'a [u8], security_header_lengths: SecurityHeaderLengths) -> Result<Self, SecurityHeaderError> {
        let security_header_length = security_header_lengths.security_header_length();

        if buffer.len() != security_header_length || security_header_length > SECURITY_HEADER_MAXIMUM_LENGTH {
            return Err(SecurityHeaderError::InvalidLength);
        }

        Ok(Self { buffer, security_header_lengths })
    }

    /// CCSDS 355.0-B-2 - 4.1.1 Security Header
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn initialization_vector(&self) -> &'a [u8] {
        let initialization_vector_start = SECURITY_PARAMETER_INDEX_LENGTH;
        let initialization_vector_end = initialization_vector_start + self.security_header_lengths.initialization_vector_length;

        &self.buffer[initialization_vector_start..initialization_vector_end]
    }

    /// CCSDS 355.0-B-2 - 4.1.1.4 Sequence Number
    pub fn sequence_number(&self) -> &'a [u8] {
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

    /// CCSDS 355.0-B-2 - 4.1.1.3 Initialization Vector
    pub fn into_initialization_vector(self) -> &'a [u8] {
        let initialization_vector_start = SECURITY_PARAMETER_INDEX_LENGTH;
        let initialization_vector_end = initialization_vector_start + self.security_header_lengths.initialization_vector_length;

        &self.buffer[initialization_vector_start..initialization_vector_end]
    }

    /// CCSDS 355.0-B-2 - 4.1.1.4 Sequence Number
    pub fn into_sequence_number(self) -> &'a [u8] {
        let initialization_vector_start = SECURITY_PARAMETER_INDEX_LENGTH;
        let initialization_vector_end = initialization_vector_start + self.security_header_lengths.initialization_vector_length;
        let sequence_number_start = initialization_vector_end;
        let sequence_number_end = sequence_number_start + self.security_header_lengths.sequence_number_length;

        &self.buffer[sequence_number_start..sequence_number_end]
    }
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
    fn validates_security_parameter_index() {
        for (buffer, expected) in [([0x00, 0x2A, 0, 0, 0, 0, 0, 0], Ok(())), ([0x00, 0x00, 0, 0, 0, 0, 0, 0], Err(SecurityHeaderError::ReservedSecurityParameterIndex)), ([0xFF, 0xFF, 0, 0, 0, 0, 0, 0], Err(SecurityHeaderError::ReservedSecurityParameterIndex))] {
            match SecurityHeader::new(&buffer, SECURITY_HEADER_LENGTHS) {
                Ok(security_header) => assert_eq!(security_header.validate(), expected),
                Err(security_header_error) => panic!("invalid security header: {:?}", security_header_error),
            }
        }
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 8];

        let octets = match SecurityHeader::new(&buffer, SECURITY_HEADER_LENGTHS) {
            Ok(security_header) => security_header.buffer(),
            Err(security_header_error) => panic!("invalid security header: {:?}", security_header_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_subfields_outlive_security_header() {
        let buffer = [0x00, 0x2A, 0xA1, 0xA2, 0x01, 0x02, 0x03, 0x04];

        let initialization_vector = match SecurityHeader::new(&buffer, SECURITY_HEADER_LENGTHS) {
            Ok(security_header) => security_header.into_initialization_vector(),
            Err(security_header_error) => panic!("invalid security header: {:?}", security_header_error),
        };
        let sequence_number = match SecurityHeader::new(&buffer, SECURITY_HEADER_LENGTHS) {
            Ok(security_header) => security_header.into_sequence_number(),
            Err(security_header_error) => panic!("invalid security header: {:?}", security_header_error),
        };

        assert_eq!(initialization_vector, &[0xA1, 0xA2]);
        assert_eq!(sequence_number, &[0x01, 0x02, 0x03]);
    }
}
