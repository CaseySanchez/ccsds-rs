pub use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::ExtendedProceduresProtocolDataUnitHeaderError;

use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::EXTENDED_PROCEDURES_DATA_FIELD_LENGTH_ALIGNMENT;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::EXTENDED_PROCEDURES_TAG_LENGTH;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::extended_procedures_tag::ExtendedProceduresTag;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::extended_procedures_tag_mut::ExtendedProceduresTagMut;

/// CCSDS 355.1-B-1 - 5.3.2.2 Extended Procedures PDU Header
pub struct ExtendedProceduresProtocolDataUnitHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> ExtendedProceduresProtocolDataUnitHeaderMut<'a> {
    /// CCSDS 355.1-B-1 - 5.3.2.2.1.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, ExtendedProceduresProtocolDataUnitHeaderError> {
        if buffer.len() != EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH {
            return Err(ExtendedProceduresProtocolDataUnitHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2 Extended Procedures PDU Header
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2 Extended Procedures PDU Header
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 355.1-B-1 - 5.3.2.3.2 Extended Procedures PDU Data Field Length
    pub fn validate(&self) -> Result<(), ExtendedProceduresProtocolDataUnitHeaderError> {
        if !self.extended_procedures_data_field_length().is_multiple_of(EXTENDED_PROCEDURES_DATA_FIELD_LENGTH_ALIGNMENT) {
            return Err(ExtendedProceduresProtocolDataUnitHeaderError::InvalidExtendedProceduresDataFieldLength);
        }

        Ok(())
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.1.2 Extended Procedures Tag
    pub fn extended_procedures_tag(&self) -> ExtendedProceduresTag<'_> {
        let extended_procedures_tag_start = 0usize;
        let extended_procedures_tag_end = extended_procedures_tag_start + EXTENDED_PROCEDURES_TAG_LENGTH;

        match ExtendedProceduresTag::new(&self.buffer[extended_procedures_tag_start..extended_procedures_tag_end]) {
            Ok(extended_procedures_tag) => extended_procedures_tag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.1.2 Extended Procedures Tag
    pub fn extended_procedures_tag_mut(&mut self) -> ExtendedProceduresTagMut<'_> {
        let extended_procedures_tag_start = 0usize;
        let extended_procedures_tag_end = extended_procedures_tag_start + EXTENDED_PROCEDURES_TAG_LENGTH;

        match ExtendedProceduresTagMut::new(&mut self.buffer[extended_procedures_tag_start..extended_procedures_tag_end]) {
            Ok(extended_procedures_tag) => extended_procedures_tag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.3 Extended Procedures PDU Data Field Length
    pub fn extended_procedures_data_field_length(&self) -> u16 {
        let mut extended_procedures_data_field_length = 0u16;

        extended_procedures_data_field_length |= u16::from(self.buffer[1]) << 8;
        extended_procedures_data_field_length |= u16::from(self.buffer[2]);

        extended_procedures_data_field_length
    }

    /// CCSDS 355.1-B-1 - 5.3.2.3 Extended Procedures PDU Data Field Length
    pub fn set_extended_procedures_data_field_length(&mut self, extended_procedures_data_field_length: u16) -> Result<(), ExtendedProceduresProtocolDataUnitHeaderError> {
        if !extended_procedures_data_field_length.is_multiple_of(EXTENDED_PROCEDURES_DATA_FIELD_LENGTH_ALIGNMENT) {
            return Err(ExtendedProceduresProtocolDataUnitHeaderError::InvalidExtendedProceduresDataFieldLength);
        }

        let extended_procedures_data_field_length_start = EXTENDED_PROCEDURES_TAG_LENGTH;
        let extended_procedures_data_field_length_end = EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        self.buffer[extended_procedures_data_field_length_start..extended_procedures_data_field_length_end].copy_from_slice(&extended_procedures_data_field_length.to_be_bytes());

        Ok(())
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.1.2 Extended Procedures Tag
    pub fn into_extended_procedures_tag_mut(self) -> ExtendedProceduresTagMut<'a> {
        let extended_procedures_tag_start = 0usize;
        let extended_procedures_tag_end = extended_procedures_tag_start + EXTENDED_PROCEDURES_TAG_LENGTH;

        let buffer = self.buffer;

        match ExtendedProceduresTagMut::new(&mut buffer[extended_procedures_tag_start..extended_procedures_tag_end]) {
            Ok(extended_procedures_tag) => extended_procedures_tag,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::ExtendedProceduresProtocolDataUnitHeaderError;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_protocol_data_unit_header_mut::ExtendedProceduresProtocolDataUnitHeaderMut;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ServiceGroup;

    #[test]
    fn writes_each_field() {
        let mut buffer = [0u8; 3];

        match ExtendedProceduresProtocolDataUnitHeaderMut::new(&mut buffer) {
            Ok(mut extended_procedures_protocol_data_unit_header) => {
                extended_procedures_protocol_data_unit_header.extended_procedures_tag_mut().set_service_group(ServiceGroup::KeyManagement);
                assert_eq!(extended_procedures_protocol_data_unit_header.extended_procedures_tag_mut().set_procedure_identification(0b0010), Ok(()));
                assert_eq!(extended_procedures_protocol_data_unit_header.set_extended_procedures_data_field_length(32), Ok(()));
                assert_eq!(extended_procedures_protocol_data_unit_header.set_extended_procedures_data_field_length(33), Err(ExtendedProceduresProtocolDataUnitHeaderError::InvalidExtendedProceduresDataFieldLength));
                assert_eq!(extended_procedures_protocol_data_unit_header.extended_procedures_data_field_length(), 32);
                assert_eq!(extended_procedures_protocol_data_unit_header.extended_procedures_tag().procedure_identification(), 0b0010);
                assert_eq!(extended_procedures_protocol_data_unit_header.validate(), Ok(()));
            },
            Err(extended_procedures_protocol_data_unit_header_error) => panic!("invalid extended procedures protocol data unit header: {:?}", extended_procedures_protocol_data_unit_header_error),
        }

        assert_eq!(buffer, [0b0000_0010, 0x00, 0x20]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(ExtendedProceduresProtocolDataUnitHeaderMut::new(&mut [0u8; 2]).err(), Some(ExtendedProceduresProtocolDataUnitHeaderError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let mut extended_procedures_protocol_data_unit_header = match ExtendedProceduresProtocolDataUnitHeaderMut::new(&mut buffer) {
            Ok(extended_procedures_protocol_data_unit_header) => extended_procedures_protocol_data_unit_header,
            Err(extended_procedures_protocol_data_unit_header_error) => panic!("invalid extended procedures protocol data unit header: {:?}", extended_procedures_protocol_data_unit_header_error),
        };

        assert_eq!(extended_procedures_protocol_data_unit_header.buffer(), &[0u8; EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);

        extended_procedures_protocol_data_unit_header.buffer_mut().fill(0xFF);

        assert_eq!(extended_procedures_protocol_data_unit_header.buffer(), &[0xFF; EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);
        assert_eq!(buffer, [0xFF; EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);
    }

    #[test]
    fn into_subfields_outlive_extended_procedures_protocol_data_unit_header_mut() {
        let mut buffer = [0u8; 3];

        let mut extended_procedures_tag = match ExtendedProceduresProtocolDataUnitHeaderMut::new(&mut buffer) {
            Ok(extended_procedures_protocol_data_unit_header) => extended_procedures_protocol_data_unit_header.into_extended_procedures_tag_mut(),
            Err(extended_procedures_protocol_data_unit_header_error) => panic!("invalid extended procedures protocol data unit header: {:?}", extended_procedures_protocol_data_unit_header_error),
        };

        assert_eq!(extended_procedures_tag.set_procedure_identification(0b0010), Ok(()));
        assert_eq!(buffer, [0b0000_0010, 0x00, 0x00]);
    }
}
