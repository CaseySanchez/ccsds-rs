pub use crate::protocol_data_unit::extended_procedures_protocol_data_unit::ExtendedProceduresProtocolDataUnitError;

use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_protocol_data_unit_header::ExtendedProceduresProtocolDataUnitHeader;

/// CCSDS 355.1-B-1 - 5.3.2 Extended Procedures PDU
pub struct ExtendedProceduresProtocolDataUnit<'a> {
    buffer: &'a [u8],
}

impl<'a> ExtendedProceduresProtocolDataUnit<'a> {
    /// CCSDS 355.1-B-1 - 5.3.2.1.2 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, ExtendedProceduresProtocolDataUnitError> {
        if buffer.len() < EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH {
            return Err(ExtendedProceduresProtocolDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 355.1-B-1 - 5.3.2 Extended Procedures PDU
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4.2 Extended Procedures PDU Data Field
    pub fn validate(&self) -> Result<(), ExtendedProceduresProtocolDataUnitError> {
        let extended_procedures_protocol_data_unit_header = self.extended_procedures_protocol_data_unit_header();

        if let Err(extended_procedures_protocol_data_unit_header_error) = extended_procedures_protocol_data_unit_header.validate() {
            return Err(ExtendedProceduresProtocolDataUnitError::ExtendedProceduresProtocolDataUnitHeaderError(extended_procedures_protocol_data_unit_header_error));
        }

        let extended_procedures_data_field_length = extended_procedures_protocol_data_unit_header.extended_procedures_data_field_length();
        let extended_procedures_data_field_octets = extended_procedures_data_field_length / 8;
        let extended_procedures_data_field_octets = usize::from(extended_procedures_data_field_octets);

        if self.buffer.len() - EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH != extended_procedures_data_field_octets {
            return Err(ExtendedProceduresProtocolDataUnitError::MismatchedExtendedProceduresDataFieldLength);
        }

        Ok(())
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2 Extended Procedures PDU Header
    pub fn extended_procedures_protocol_data_unit_header(&self) -> ExtendedProceduresProtocolDataUnitHeader<'a> {
        let extended_procedures_protocol_data_unit_header_start = 0usize;
        let extended_procedures_protocol_data_unit_header_end = extended_procedures_protocol_data_unit_header_start + EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        match ExtendedProceduresProtocolDataUnitHeader::new(&self.buffer[extended_procedures_protocol_data_unit_header_start..extended_procedures_protocol_data_unit_header_end]) {
            Ok(extended_procedures_protocol_data_unit_header) => extended_procedures_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub fn extended_procedures_protocol_data_unit_data_field(&self) -> &'a [u8] {
        let extended_procedures_protocol_data_unit_data_field_start = EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let extended_procedures_protocol_data_unit_data_field_end = self.buffer.len();

        &self.buffer[extended_procedures_protocol_data_unit_data_field_start..extended_procedures_protocol_data_unit_data_field_end]
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2 Extended Procedures PDU Header
    pub fn into_extended_procedures_protocol_data_unit_header(self) -> ExtendedProceduresProtocolDataUnitHeader<'a> {
        let extended_procedures_protocol_data_unit_header_start = 0usize;
        let extended_procedures_protocol_data_unit_header_end = extended_procedures_protocol_data_unit_header_start + EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        match ExtendedProceduresProtocolDataUnitHeader::new(&self.buffer[extended_procedures_protocol_data_unit_header_start..extended_procedures_protocol_data_unit_header_end]) {
            Ok(extended_procedures_protocol_data_unit_header) => extended_procedures_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub fn into_extended_procedures_protocol_data_unit_data_field(self) -> &'a [u8] {
        let extended_procedures_protocol_data_unit_data_field_start = EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let extended_procedures_protocol_data_unit_data_field_end = self.buffer.len();

        &self.buffer[extended_procedures_protocol_data_unit_data_field_start..extended_procedures_protocol_data_unit_data_field_end]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::ExtendedProceduresProtocolDataUnitError;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit::ExtendedProceduresProtocolDataUnit;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::ExtendedProceduresProtocolDataUnitHeaderError;

    #[test]
    fn reads_header_and_data_field() {
        let buffer = [0x02, 0x00, 0x10, 0x00, 0x0A];

        match ExtendedProceduresProtocolDataUnit::new(&buffer) {
            Ok(extended_procedures_protocol_data_unit) => {
                assert_eq!(extended_procedures_protocol_data_unit.validate(), Ok(()));
                assert_eq!(extended_procedures_protocol_data_unit.extended_procedures_protocol_data_unit_header().extended_procedures_tag().procedure_identification(), 0b0010);
                assert_eq!(extended_procedures_protocol_data_unit.extended_procedures_protocol_data_unit_data_field(), &[0x00, 0x0A]);
            },
            Err(extended_procedures_protocol_data_unit_error) => panic!("invalid extended procedures protocol data unit: {:?}", extended_procedures_protocol_data_unit_error),
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        let mismatched_buffer = [0x02, 0x00, 0x18, 0x00, 0x0A];
        let unaligned_buffer = [0x02, 0x00, 0x0F, 0x00, 0x0A];

        assert_eq!(ExtendedProceduresProtocolDataUnit::new(&[0x02, 0x00]).err(), Some(ExtendedProceduresProtocolDataUnitError::InvalidLength));

        match (ExtendedProceduresProtocolDataUnit::new(&mismatched_buffer), ExtendedProceduresProtocolDataUnit::new(&unaligned_buffer)) {
            (Ok(mismatched), Ok(unaligned)) => {
                assert_eq!(mismatched.validate(), Err(ExtendedProceduresProtocolDataUnitError::MismatchedExtendedProceduresDataFieldLength));
                assert_eq!(unaligned.validate(), Err(ExtendedProceduresProtocolDataUnitError::ExtendedProceduresProtocolDataUnitHeaderError(ExtendedProceduresProtocolDataUnitHeaderError::InvalidExtendedProceduresDataFieldLength)));
            },
            _ => panic!("invalid extended procedures protocol data unit"),
        }
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let octets = match ExtendedProceduresProtocolDataUnit::new(&buffer) {
            Ok(extended_procedures_protocol_data_unit) => extended_procedures_protocol_data_unit.buffer(),
            Err(extended_procedures_protocol_data_unit_error) => panic!("invalid extended procedures protocol data unit: {:?}", extended_procedures_protocol_data_unit_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_subfields_outlive_extended_procedures_protocol_data_unit() {
        let buffer = [0x02, 0x00, 0x10, 0x00, 0x0A];

        let extended_procedures_protocol_data_unit_header = match ExtendedProceduresProtocolDataUnit::new(&buffer) {
            Ok(extended_procedures_protocol_data_unit) => extended_procedures_protocol_data_unit.into_extended_procedures_protocol_data_unit_header(),
            Err(extended_procedures_protocol_data_unit_error) => panic!("invalid extended procedures protocol data unit: {:?}", extended_procedures_protocol_data_unit_error),
        };
        let extended_procedures_protocol_data_unit_data_field = match ExtendedProceduresProtocolDataUnit::new(&buffer) {
            Ok(extended_procedures_protocol_data_unit) => extended_procedures_protocol_data_unit.into_extended_procedures_protocol_data_unit_data_field(),
            Err(extended_procedures_protocol_data_unit_error) => panic!("invalid extended procedures protocol data unit: {:?}", extended_procedures_protocol_data_unit_error),
        };

        assert_eq!(extended_procedures_protocol_data_unit_header.buffer(), &[0x02, 0x00, 0x10]);
        assert_eq!(extended_procedures_protocol_data_unit_data_field, &[0x00, 0x0A]);
    }
}
