pub use crate::protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnitError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::CFDP_PROTOCOL_DATA_UNIT_MAXIMUM_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::CFDP_PROTOCOL_DATA_UNIT_MINIMUM_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::CYCLIC_REDUNDANCY_CHECK_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::ProtocolDataUnitDataField;
use crate::protocol_data_unit::cfdp_protocol_data_unit::ProtocolDataUnitDataFieldMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::file_data::FileData;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::file_data_mut::FileDataMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::file_directive::FileDirective;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::file_directive_mut::FileDirectiveMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::CYCLIC_REDUNDANCY_CHECK_FLAG_NOT_PRESENT;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::CyclicRedundancyCheckFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::ProtocolDataUnitType;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::protocol_data_unit_header::ProtocolDataUnitHeader;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::protocol_data_unit_header_mut::ProtocolDataUnitHeaderMut;

/// CCSDS 727.0-B-5 - 5.1.1 General
pub struct CfdpProtocolDataUnitMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> CfdpProtocolDataUnitMut<'a> {
    /// CCSDS 727.0-B-5 - 5.1.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, CfdpProtocolDataUnitError> {
        if buffer.len() < CFDP_PROTOCOL_DATA_UNIT_MINIMUM_LENGTH || buffer.len() > CFDP_PROTOCOL_DATA_UNIT_MAXIMUM_LENGTH {
            return Err(CfdpProtocolDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.1.1 General
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.1.1 General
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.1.1 General
    pub fn validate(&self) -> Result<(), CfdpProtocolDataUnitError> {
        let protocol_data_unit_header = match self.protocol_data_unit_header() {
            Ok(protocol_data_unit_header) => protocol_data_unit_header,
            Err(cfdp_protocol_data_unit_error) => return Err(cfdp_protocol_data_unit_error),
        };

        if let Err(protocol_data_unit_header_error) = protocol_data_unit_header.validate() {
            return Err(CfdpProtocolDataUnitError::ProtocolDataUnitHeaderError(protocol_data_unit_header_error));
        }

        if protocol_data_unit_header.header_length() + usize::from(protocol_data_unit_header.protocol_data_unit_data_field_length()) != self.buffer.len() {
            return Err(CfdpProtocolDataUnitError::LengthMismatch);
        }

        match self.protocol_data_unit_data_field() {
            Ok(ProtocolDataUnitDataField::FileDirective(file_directive)) => match file_directive.validate() {
                Ok(()) => Ok(()),
                Err(file_directive_error) => Err(CfdpProtocolDataUnitError::FileDirectiveError(file_directive_error)),
            },
            Ok(ProtocolDataUnitDataField::FileData(file_data)) => match file_data.validate() {
                Ok(()) => Ok(()),
                Err(file_data_error) => Err(CfdpProtocolDataUnitError::FileDataError(file_data_error)),
            },
            Err(cfdp_protocol_data_unit_error) => Err(cfdp_protocol_data_unit_error),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.1 General
    pub fn protocol_data_unit_header(&self) -> Result<ProtocolDataUnitHeader<'_>, CfdpProtocolDataUnitError> {
        let mut length_of_entity_identifiers = 0u8;

        length_of_entity_identifiers |= (self.buffer[3] & 0b0111_0000) >> 4;

        let mut length_of_transaction_sequence_number = 0u8;

        length_of_transaction_sequence_number |= self.buffer[3] & 0b0000_0111;

        let protocol_data_unit_header_start = 0usize;
        let protocol_data_unit_header_end = protocol_data_unit_header_start + PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH + 2 * usize::from(length_of_entity_identifiers) + usize::from(length_of_transaction_sequence_number);

        let protocol_data_unit_header_buffer = match self.buffer.get(protocol_data_unit_header_start..protocol_data_unit_header_end) {
            Some(protocol_data_unit_header_buffer) => protocol_data_unit_header_buffer,
            None => return Err(CfdpProtocolDataUnitError::InvalidLength),
        };

        match ProtocolDataUnitHeader::new(protocol_data_unit_header_buffer) {
            Ok(protocol_data_unit_header) => Ok(protocol_data_unit_header),
            Err(_) => Err(CfdpProtocolDataUnitError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.1 General
    pub fn protocol_data_unit_header_mut(&mut self) -> Result<ProtocolDataUnitHeaderMut<'_>, CfdpProtocolDataUnitError> {
        let mut length_of_entity_identifiers = 0u8;

        length_of_entity_identifiers |= (self.buffer[3] & 0b0111_0000) >> 4;

        let mut length_of_transaction_sequence_number = 0u8;

        length_of_transaction_sequence_number |= self.buffer[3] & 0b0000_0111;

        let protocol_data_unit_header_start = 0usize;
        let protocol_data_unit_header_end = protocol_data_unit_header_start + PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH + 2 * usize::from(length_of_entity_identifiers) + usize::from(length_of_transaction_sequence_number);

        let protocol_data_unit_header_buffer = match self.buffer.get_mut(protocol_data_unit_header_start..protocol_data_unit_header_end) {
            Some(protocol_data_unit_header_buffer) => protocol_data_unit_header_buffer,
            None => return Err(CfdpProtocolDataUnitError::InvalidLength),
        };

        match ProtocolDataUnitHeaderMut::new(protocol_data_unit_header_buffer) {
            Ok(protocol_data_unit_header) => Ok(protocol_data_unit_header),
            Err(_) => Err(CfdpProtocolDataUnitError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.7 PDU Data Field
    pub fn protocol_data_unit_data_field(&self) -> Result<ProtocolDataUnitDataField<'_>, CfdpProtocolDataUnitError> {
        let protocol_data_unit_header = match self.protocol_data_unit_header() {
            Ok(protocol_data_unit_header) => protocol_data_unit_header,
            Err(cfdp_protocol_data_unit_error) => return Err(cfdp_protocol_data_unit_error),
        };

        let protocol_data_unit_type = protocol_data_unit_header.protocol_data_unit_type();
        let segment_metadata_flag = protocol_data_unit_header.segment_metadata_flag();
        let large_file_flag = protocol_data_unit_header.large_file_flag();

        let cyclic_redundancy_check_length = match protocol_data_unit_header.cyclic_redundancy_check_flag() {
            CyclicRedundancyCheckFlag::NotPresent => 0,
            CyclicRedundancyCheckFlag::Present => CYCLIC_REDUNDANCY_CHECK_LENGTH,
        };

        let protocol_data_unit_data_field_start = protocol_data_unit_header.header_length();
        let protocol_data_unit_data_field_end = self.buffer.len() - cyclic_redundancy_check_length;

        let protocol_data_unit_data_field = match self.buffer.get(protocol_data_unit_data_field_start..protocol_data_unit_data_field_end) {
            Some(protocol_data_unit_data_field) => protocol_data_unit_data_field,
            None => return Err(CfdpProtocolDataUnitError::InvalidLength),
        };

        match protocol_data_unit_type {
            ProtocolDataUnitType::FileDirective => match FileDirective::new(protocol_data_unit_data_field, large_file_flag) {
                Ok(file_directive) => Ok(ProtocolDataUnitDataField::FileDirective(file_directive)),
                Err(file_directive_error) => Err(CfdpProtocolDataUnitError::FileDirectiveError(file_directive_error)),
            },
            ProtocolDataUnitType::FileData => match FileData::new(protocol_data_unit_data_field, segment_metadata_flag, large_file_flag) {
                Ok(file_data) => Ok(ProtocolDataUnitDataField::FileData(file_data)),
                Err(file_data_error) => Err(CfdpProtocolDataUnitError::FileDataError(file_data_error)),
            },
        }
    }

    /// CCSDS 727.0-B-5 - 5.1.7 PDU Data Field
    pub fn protocol_data_unit_data_field_mut(&mut self) -> Result<ProtocolDataUnitDataFieldMut<'_>, CfdpProtocolDataUnitError> {
        let protocol_data_unit_header = match self.protocol_data_unit_header() {
            Ok(protocol_data_unit_header) => protocol_data_unit_header,
            Err(cfdp_protocol_data_unit_error) => return Err(cfdp_protocol_data_unit_error),
        };

        let protocol_data_unit_type = protocol_data_unit_header.protocol_data_unit_type();
        let segment_metadata_flag = protocol_data_unit_header.segment_metadata_flag();
        let large_file_flag = protocol_data_unit_header.large_file_flag();

        let cyclic_redundancy_check_length = match protocol_data_unit_header.cyclic_redundancy_check_flag() {
            CyclicRedundancyCheckFlag::NotPresent => 0,
            CyclicRedundancyCheckFlag::Present => CYCLIC_REDUNDANCY_CHECK_LENGTH,
        };

        let protocol_data_unit_data_field_start = protocol_data_unit_header.header_length();
        let protocol_data_unit_data_field_end = self.buffer.len() - cyclic_redundancy_check_length;

        let protocol_data_unit_data_field = match self.buffer.get_mut(protocol_data_unit_data_field_start..protocol_data_unit_data_field_end) {
            Some(protocol_data_unit_data_field) => protocol_data_unit_data_field,
            None => return Err(CfdpProtocolDataUnitError::InvalidLength),
        };

        match protocol_data_unit_type {
            ProtocolDataUnitType::FileDirective => match FileDirectiveMut::new(protocol_data_unit_data_field, large_file_flag) {
                Ok(file_directive) => Ok(ProtocolDataUnitDataFieldMut::FileDirective(file_directive)),
                Err(file_directive_error) => Err(CfdpProtocolDataUnitError::FileDirectiveError(file_directive_error)),
            },
            ProtocolDataUnitType::FileData => match FileDataMut::new(protocol_data_unit_data_field, segment_metadata_flag, large_file_flag) {
                Ok(file_data) => Ok(ProtocolDataUnitDataFieldMut::FileData(file_data)),
                Err(file_data_error) => Err(CfdpProtocolDataUnitError::FileDataError(file_data_error)),
            },
        }
    }

    /// CCSDS 727.0-B-5 - 4.1.3.2 CRC Validation Procedure
    pub fn cyclic_redundancy_check(&self) -> Option<u16> {
        let mut cyclic_redundancy_check_flag = 0u8;

        cyclic_redundancy_check_flag |= (self.buffer[0] & 0b0000_0010) >> 1;

        if cyclic_redundancy_check_flag == CYCLIC_REDUNDANCY_CHECK_FLAG_NOT_PRESENT {
            return None;
        }

        let cyclic_redundancy_check_start = self.buffer.len() - CYCLIC_REDUNDANCY_CHECK_LENGTH;

        let mut cyclic_redundancy_check = 0u16;

        cyclic_redundancy_check |= (self.buffer[cyclic_redundancy_check_start] as u16) << 8;
        cyclic_redundancy_check |= self.buffer[cyclic_redundancy_check_start + 1] as u16;

        Some(cyclic_redundancy_check)
    }

    /// CCSDS 727.0-B-5 - 4.1.3.2 CRC Validation Procedure
    pub fn set_cyclic_redundancy_check(&mut self, cyclic_redundancy_check: u16) -> Result<(), CfdpProtocolDataUnitError> {
        if self.cyclic_redundancy_check().is_none() {
            return Err(CfdpProtocolDataUnitError::AbsentCyclicRedundancyCheck);
        }

        let cyclic_redundancy_check_start = self.buffer.len() - CYCLIC_REDUNDANCY_CHECK_LENGTH;

        self.buffer[cyclic_redundancy_check_start] = (cyclic_redundancy_check >> 8) as u8;
        self.buffer[cyclic_redundancy_check_start + 1] = cyclic_redundancy_check as u8;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.1.1 General
    pub fn into_protocol_data_unit_header_mut(self) -> Result<ProtocolDataUnitHeaderMut<'a>, CfdpProtocolDataUnitError> {
        let mut length_of_entity_identifiers = 0u8;

        length_of_entity_identifiers |= (self.buffer[3] & 0b0111_0000) >> 4;

        let mut length_of_transaction_sequence_number = 0u8;

        length_of_transaction_sequence_number |= self.buffer[3] & 0b0000_0111;

        let protocol_data_unit_header_start = 0usize;
        let protocol_data_unit_header_end = protocol_data_unit_header_start + PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH + 2 * usize::from(length_of_entity_identifiers) + usize::from(length_of_transaction_sequence_number);

        let buffer = self.buffer;

        let protocol_data_unit_header_buffer = match buffer.get_mut(protocol_data_unit_header_start..protocol_data_unit_header_end) {
            Some(protocol_data_unit_header_buffer) => protocol_data_unit_header_buffer,
            None => return Err(CfdpProtocolDataUnitError::InvalidLength),
        };

        match ProtocolDataUnitHeaderMut::new(protocol_data_unit_header_buffer) {
            Ok(protocol_data_unit_header) => Ok(protocol_data_unit_header),
            Err(_) => Err(CfdpProtocolDataUnitError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnitError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::ProtocolDataUnitDataField;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::ProtocolDataUnitDataFieldMut;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::cfdp_protocol_data_unit_mut::CfdpProtocolDataUnitMut;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::FileDataError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::FileDirectiveError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::CyclicRedundancyCheckFlag;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::ProtocolDataUnitHeaderError;

    const OCTETS: [u8; 11] = [0x22, 0x00, 0x04, 0x00, 0x01, 0x02, 0x03, 0x09, 0x80, 0xAB, 0xCD];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let cfdp_protocol_data_unit = CfdpProtocolDataUnitMut::new(&mut buffer).unwrap();

        assert_eq!(cfdp_protocol_data_unit.buffer(), &OCTETS);
        assert_eq!(cfdp_protocol_data_unit.protocol_data_unit_header().unwrap().destination_entity_identifier().unwrap().value(), 3);
        assert!(matches!(cfdp_protocol_data_unit.protocol_data_unit_data_field(), Ok(ProtocolDataUnitDataField::FileDirective(_))));
        assert_eq!(cfdp_protocol_data_unit.cyclic_redundancy_check(), Some(0xABCD));
        assert_eq!(cfdp_protocol_data_unit.validate(), Ok(()));
    }

    #[test]
    fn views_file_data() {
        let mut buffer = [0x30, 0, 5, 0, 1, 2, 3, 0, 0, 0, 4, 9];
        let cfdp_protocol_data_unit = CfdpProtocolDataUnitMut::new(&mut buffer).unwrap();

        match cfdp_protocol_data_unit.protocol_data_unit_data_field() {
            Ok(ProtocolDataUnitDataField::FileData(file_data)) => assert_eq!(file_data.file_data(), Ok(&[9u8][..])),
            _ => panic!("missing file data"),
        }

        assert!(cfdp_protocol_data_unit.cyclic_redundancy_check().is_none());
        assert_eq!(cfdp_protocol_data_unit.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_protocol_data_units() {
        let cases: [(&mut [u8], CfdpProtocolDataUnitError); 6] = [
            (&mut [0x00, 0, 1, 0, 1, 2, 3, 9, 0], CfdpProtocolDataUnitError::ProtocolDataUnitHeaderError(ProtocolDataUnitHeaderError::InvalidVersion)),
            (&mut [0x20, 0, 1, 0, 1, 2, 3, 9, 0], CfdpProtocolDataUnitError::LengthMismatch),
            (&mut [0x20, 0, 1, 0x77, 1, 2, 3, 9], CfdpProtocolDataUnitError::InvalidLength),
            (&mut [0x22, 0, 1, 0, 1, 2, 3, 9], CfdpProtocolDataUnitError::InvalidLength),
            (&mut [0x20, 0, 1, 0, 1, 2, 3, 0], CfdpProtocolDataUnitError::FileDirectiveError(FileDirectiveError::InvalidDirectiveCode)),
            (&mut [0x30, 0, 1, 0, 1, 2, 3, 0], CfdpProtocolDataUnitError::FileDataError(FileDataError::InvalidLength)),
        ];

        for (buffer, expected) in cases {
            assert_eq!(CfdpProtocolDataUnitMut::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(CfdpProtocolDataUnitMut::new(&mut [0u8; 0]).err(), Some(CfdpProtocolDataUnitError::InvalidLength));
        assert_eq!(CfdpProtocolDataUnitMut::new(&mut [0u8; 7]).err(), Some(CfdpProtocolDataUnitError::InvalidLength));
        assert_eq!(CfdpProtocolDataUnitMut::new(&mut [0u8; 65564]).err(), Some(CfdpProtocolDataUnitError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 11];
        let mut cfdp_protocol_data_unit = CfdpProtocolDataUnitMut::new(&mut buffer).unwrap();

        cfdp_protocol_data_unit.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(cfdp_protocol_data_unit.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 11];
        let mut cfdp_protocol_data_unit = CfdpProtocolDataUnitMut::new(&mut buffer).unwrap();

        let mut protocol_data_unit_header = cfdp_protocol_data_unit.protocol_data_unit_header_mut().unwrap();

        assert_eq!(protocol_data_unit_header.set_version(1), Ok(()));
        protocol_data_unit_header.set_cyclic_redundancy_check_flag(CyclicRedundancyCheckFlag::Present);
        protocol_data_unit_header.set_protocol_data_unit_data_field_length(4);
        assert_eq!(protocol_data_unit_header.source_entity_identifier_mut().unwrap().set_value(1), Ok(()));
        assert_eq!(protocol_data_unit_header.transaction_sequence_number_mut().unwrap().set_value(2), Ok(()));
        assert_eq!(protocol_data_unit_header.destination_entity_identifier_mut().unwrap().set_value(3), Ok(()));

        match cfdp_protocol_data_unit.protocol_data_unit_data_field_mut() {
            Ok(ProtocolDataUnitDataFieldMut::FileDirective(mut file_directive)) => file_directive.buffer_mut().copy_from_slice(&[0x09, 0x80]),
            _ => panic!("missing file directive"),
        }

        assert_eq!(cfdp_protocol_data_unit.set_cyclic_redundancy_check(0xABCD), Ok(()));
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let protocol_data_unit_header = CfdpProtocolDataUnitMut::new(&mut buffer).unwrap().into_protocol_data_unit_header_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(protocol_data_unit_header.buffer(), CfdpProtocolDataUnitMut::new(&mut expected_buffer).unwrap().protocol_data_unit_header().unwrap().buffer());
        }
    }
}
