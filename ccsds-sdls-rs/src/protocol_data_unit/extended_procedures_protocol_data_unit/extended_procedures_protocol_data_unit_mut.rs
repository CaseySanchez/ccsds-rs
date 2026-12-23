pub use crate::protocol_data_unit::extended_procedures_protocol_data_unit::ExtendedProceduresProtocolDataUnitError;

use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_protocol_data_unit_header::ExtendedProceduresProtocolDataUnitHeader;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_protocol_data_unit_header_mut::ExtendedProceduresProtocolDataUnitHeaderMut;

/// CCSDS 355.1-B-1 - 5.3.2 Extended Procedures PDU
pub struct ExtendedProceduresProtocolDataUnitMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> ExtendedProceduresProtocolDataUnitMut<'a> {
    /// CCSDS 355.1-B-1 - 5.3.2.1.2 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, ExtendedProceduresProtocolDataUnitError> {
        if buffer.len() < EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH {
            return Err(ExtendedProceduresProtocolDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 355.1-B-1 - 5.3.2 Extended Procedures PDU
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 355.1-B-1 - 5.3.2 Extended Procedures PDU
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn extended_procedures_protocol_data_unit_header(&self) -> ExtendedProceduresProtocolDataUnitHeader<'_> {
        let extended_procedures_protocol_data_unit_header_start = 0usize;
        let extended_procedures_protocol_data_unit_header_end = extended_procedures_protocol_data_unit_header_start + EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        match ExtendedProceduresProtocolDataUnitHeader::new(&self.buffer[extended_procedures_protocol_data_unit_header_start..extended_procedures_protocol_data_unit_header_end]) {
            Ok(extended_procedures_protocol_data_unit_header) => extended_procedures_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub fn extended_procedures_protocol_data_unit_data_field(&self) -> &[u8] {
        let extended_procedures_protocol_data_unit_data_field_start = EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let extended_procedures_protocol_data_unit_data_field_end = self.buffer.len();

        &self.buffer[extended_procedures_protocol_data_unit_data_field_start..extended_procedures_protocol_data_unit_data_field_end]
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2 Extended Procedures PDU Header
    pub fn extended_procedures_protocol_data_unit_header_mut(&mut self) -> ExtendedProceduresProtocolDataUnitHeaderMut<'_> {
        let extended_procedures_protocol_data_unit_header_start = 0usize;
        let extended_procedures_protocol_data_unit_header_end = extended_procedures_protocol_data_unit_header_start + EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        match ExtendedProceduresProtocolDataUnitHeaderMut::new(&mut self.buffer[extended_procedures_protocol_data_unit_header_start..extended_procedures_protocol_data_unit_header_end]) {
            Ok(extended_procedures_protocol_data_unit_header) => extended_procedures_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub fn extended_procedures_protocol_data_unit_data_field_mut(&mut self) -> &mut [u8] {
        let extended_procedures_protocol_data_unit_data_field_start = EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let extended_procedures_protocol_data_unit_data_field_end = self.buffer.len();

        &mut self.buffer[extended_procedures_protocol_data_unit_data_field_start..extended_procedures_protocol_data_unit_data_field_end]
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2 Extended Procedures PDU Header
    pub fn into_extended_procedures_protocol_data_unit_header_mut(self) -> ExtendedProceduresProtocolDataUnitHeaderMut<'a> {
        let extended_procedures_protocol_data_unit_header_start = 0usize;
        let extended_procedures_protocol_data_unit_header_end = extended_procedures_protocol_data_unit_header_start + EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        let buffer = self.buffer;

        match ExtendedProceduresProtocolDataUnitHeaderMut::new(&mut buffer[extended_procedures_protocol_data_unit_header_start..extended_procedures_protocol_data_unit_header_end]) {
            Ok(extended_procedures_protocol_data_unit_header) => extended_procedures_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub fn into_extended_procedures_protocol_data_unit_data_field_mut(self) -> &'a mut [u8] {
        let extended_procedures_protocol_data_unit_data_field_start = EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let buffer = self.buffer;

        let extended_procedures_protocol_data_unit_data_field_end = buffer.len();

        &mut buffer[extended_procedures_protocol_data_unit_data_field_start..extended_procedures_protocol_data_unit_data_field_end]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::ExtendedProceduresProtocolDataUnitError;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_mut::ExtendedProceduresProtocolDataUnitMut;

    #[test]
    fn writes_header_and_data_field() {
        let mut buffer = [0u8; 5];

        match ExtendedProceduresProtocolDataUnitMut::new(&mut buffer) {
            Ok(mut extended_procedures_protocol_data_unit) => {
                assert_eq!(extended_procedures_protocol_data_unit.extended_procedures_protocol_data_unit_header_mut().set_extended_procedures_data_field_length(16), Ok(()));
                extended_procedures_protocol_data_unit.extended_procedures_protocol_data_unit_data_field_mut().copy_from_slice(&[0xAB, 0xCD]);
                assert_eq!(extended_procedures_protocol_data_unit.validate(), Ok(()));
                assert_eq!(extended_procedures_protocol_data_unit.extended_procedures_protocol_data_unit_data_field(), &[0xAB, 0xCD]);
            },
            Err(extended_procedures_protocol_data_unit_error) => panic!("invalid extended procedures protocol data unit: {:?}", extended_procedures_protocol_data_unit_error),
        }

        assert_eq!(buffer, [0x00, 0x00, 0x10, 0xAB, 0xCD]);
        assert_eq!(ExtendedProceduresProtocolDataUnitMut::new(&mut [0u8; 2]).err(), Some(ExtendedProceduresProtocolDataUnitError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let mut extended_procedures_protocol_data_unit = match ExtendedProceduresProtocolDataUnitMut::new(&mut buffer) {
            Ok(extended_procedures_protocol_data_unit) => extended_procedures_protocol_data_unit,
            Err(extended_procedures_protocol_data_unit_error) => panic!("invalid extended procedures protocol data unit: {:?}", extended_procedures_protocol_data_unit_error),
        };

        assert_eq!(extended_procedures_protocol_data_unit.buffer(), &[0u8; EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);

        extended_procedures_protocol_data_unit.buffer_mut().fill(0xFF);

        assert_eq!(extended_procedures_protocol_data_unit.buffer(), &[0xFF; EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);
        assert_eq!(buffer, [0xFF; EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);
    }

    #[test]
    fn into_subfields_outlive_extended_procedures_protocol_data_unit_mut() {
        let mut buffer = [0u8; 5];

        let mut extended_procedures_protocol_data_unit_header = match ExtendedProceduresProtocolDataUnitMut::new(&mut buffer) {
            Ok(extended_procedures_protocol_data_unit) => extended_procedures_protocol_data_unit.into_extended_procedures_protocol_data_unit_header_mut(),
            Err(extended_procedures_protocol_data_unit_error) => panic!("invalid extended procedures protocol data unit: {:?}", extended_procedures_protocol_data_unit_error),
        };

        assert_eq!(extended_procedures_protocol_data_unit_header.set_extended_procedures_data_field_length(16), Ok(()));

        let extended_procedures_protocol_data_unit_data_field = match ExtendedProceduresProtocolDataUnitMut::new(&mut buffer) {
            Ok(extended_procedures_protocol_data_unit) => extended_procedures_protocol_data_unit.into_extended_procedures_protocol_data_unit_data_field_mut(),
            Err(extended_procedures_protocol_data_unit_error) => panic!("invalid extended procedures protocol data unit: {:?}", extended_procedures_protocol_data_unit_error),
        };

        extended_procedures_protocol_data_unit_data_field.copy_from_slice(&[0xAB, 0xCD]);

        assert_eq!(buffer, [0x00, 0x00, 0x10, 0xAB, 0xCD]);
    }
}
