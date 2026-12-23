pub use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::ExtendedProceduresProtocolDataUnitHeaderError;

use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::EXTENDED_PROCEDURES_DATA_FIELD_LENGTH_ALIGNMENT;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::EXTENDED_PROCEDURES_TAG_LENGTH;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::extended_procedures_tag::ExtendedProceduresTag;

/// CCSDS 355.1-B-1 - 5.3.2.2 Extended Procedures PDU Header
pub struct ExtendedProceduresProtocolDataUnitHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> ExtendedProceduresProtocolDataUnitHeader<'a> {
    /// CCSDS 355.1-B-1 - 5.3.2.2.1.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, ExtendedProceduresProtocolDataUnitHeaderError> {
        if buffer.len() != EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH {
            return Err(ExtendedProceduresProtocolDataUnitHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2 Extended Procedures PDU Header
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn extended_procedures_tag(&self) -> ExtendedProceduresTag<'a> {
        let extended_procedures_tag_start = 0usize;
        let extended_procedures_tag_end = extended_procedures_tag_start + EXTENDED_PROCEDURES_TAG_LENGTH;

        match ExtendedProceduresTag::new(&self.buffer[extended_procedures_tag_start..extended_procedures_tag_end]) {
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

    /// CCSDS 355.1-B-1 - 5.3.2.2.1.2 Extended Procedures Tag
    pub fn into_extended_procedures_tag(self) -> ExtendedProceduresTag<'a> {
        let extended_procedures_tag_start = 0usize;
        let extended_procedures_tag_end = extended_procedures_tag_start + EXTENDED_PROCEDURES_TAG_LENGTH;

        match ExtendedProceduresTag::new(&self.buffer[extended_procedures_tag_start..extended_procedures_tag_end]) {
            Ok(extended_procedures_tag) => extended_procedures_tag,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::ExtendedProceduresProtocolDataUnitHeaderError;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_protocol_data_unit_header::ExtendedProceduresProtocolDataUnitHeader;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ProcedureType;

    #[test]
    fn reads_each_field() {
        let buffer = [0b1000_0100, 0x01, 0x10];

        match ExtendedProceduresProtocolDataUnitHeader::new(&buffer) {
            Ok(extended_procedures_protocol_data_unit_header) => {
                assert_eq!(extended_procedures_protocol_data_unit_header.validate(), Ok(()));
                assert_eq!(extended_procedures_protocol_data_unit_header.extended_procedures_tag().procedure_type(), ProcedureType::Reply);
                assert_eq!(extended_procedures_protocol_data_unit_header.extended_procedures_data_field_length(), 0x0110);
            },
            Err(extended_procedures_protocol_data_unit_header_error) => panic!("invalid extended procedures protocol data unit header: {:?}", extended_procedures_protocol_data_unit_header_error),
        }
    }

    #[test]
    fn rejects_unaligned_extended_procedures_data_field_length() {
        let buffer = [0x00, 0x00, 0x0C];

        match ExtendedProceduresProtocolDataUnitHeader::new(&buffer) {
            Ok(extended_procedures_protocol_data_unit_header) => assert_eq!(extended_procedures_protocol_data_unit_header.validate(), Err(ExtendedProceduresProtocolDataUnitHeaderError::InvalidExtendedProceduresDataFieldLength)),
            Err(extended_procedures_protocol_data_unit_header_error) => panic!("invalid extended procedures protocol data unit header: {:?}", extended_procedures_protocol_data_unit_header_error),
        }

        assert_eq!(ExtendedProceduresProtocolDataUnitHeader::new(&[0u8; 4]).err(), Some(ExtendedProceduresProtocolDataUnitHeaderError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let octets = match ExtendedProceduresProtocolDataUnitHeader::new(&buffer) {
            Ok(extended_procedures_protocol_data_unit_header) => extended_procedures_protocol_data_unit_header.buffer(),
            Err(extended_procedures_protocol_data_unit_header_error) => panic!("invalid extended procedures protocol data unit header: {:?}", extended_procedures_protocol_data_unit_header_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_subfields_outlive_extended_procedures_protocol_data_unit_header() {
        let buffer = [0b1000_0100, 0x01, 0x10];

        let extended_procedures_tag = match ExtendedProceduresProtocolDataUnitHeader::new(&buffer) {
            Ok(extended_procedures_protocol_data_unit_header) => extended_procedures_protocol_data_unit_header.into_extended_procedures_tag(),
            Err(extended_procedures_protocol_data_unit_header_error) => panic!("invalid extended procedures protocol data unit header: {:?}", extended_procedures_protocol_data_unit_header_error),
        };

        assert_eq!(extended_procedures_tag.buffer(), &[0b1000_0100]);
    }
}
