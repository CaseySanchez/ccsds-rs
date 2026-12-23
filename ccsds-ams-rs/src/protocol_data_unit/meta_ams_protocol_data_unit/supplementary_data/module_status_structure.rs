pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::contact_summary::ContactSummary;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::declaration_structure::DeclarationStructure;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::MODULE_NUMBER_LENGTH;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::ROLE_NUMBER_LENGTH;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::UNIT_NUMBER_LENGTH;

/// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
pub const CONTACT_SUMMARY_START: usize = UNIT_NUMBER_LENGTH + MODULE_NUMBER_LENGTH + ROLE_NUMBER_LENGTH;

/// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleStatusStructure<'a> {
    buffer: &'a [u8],
}

impl<'a> ModuleStatusStructure<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
    pub fn new(buffer: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        match Self::length(buffer) {
            Ok(length) if length == buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(SupplementaryDataError::InvalidLength),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
    pub fn length(buffer: &[u8]) -> Result<usize, SupplementaryDataError> {
        let contact_summary = match buffer.get(CONTACT_SUMMARY_START..) {
            Some(contact_summary) => contact_summary,
            None => return Err(SupplementaryDataError::InvalidLength),
        };

        let contact_summary_length = match ContactSummary::length(contact_summary) {
            Ok(contact_summary_length) => contact_summary_length,
            Err(supplementary_data_error) => return Err(supplementary_data_error),
        };

        match DeclarationStructure::length(&contact_summary[contact_summary_length..]) {
            Ok(declaration_structure_length) => Ok(CONTACT_SUMMARY_START + contact_summary_length + declaration_structure_length),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
    pub fn validate(&self) -> Result<(), SupplementaryDataError> {
        self.contact_summary().validate()
    }

    /// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
    pub fn unit_number(&self) -> u16 {
        let mut unit_number = 0u16;

        unit_number |= (self.buffer[0] as u16) << 8;
        unit_number |= self.buffer[1] as u16;

        unit_number
    }

    /// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
    pub fn module_number(&self) -> u8 {
        let mut module_number = 0u8;

        module_number |= self.buffer[2];

        module_number
    }

    /// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
    pub fn role_number(&self) -> u8 {
        let mut role_number = 0u8;

        role_number |= self.buffer[3];

        role_number
    }

    /// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
    pub fn contact_summary(&self) -> ContactSummary<'a> {
        let contact_summary_start = CONTACT_SUMMARY_START;
        let contact_summary_end = self.contact_summary_end();

        match ContactSummary::new(&self.buffer[contact_summary_start..contact_summary_end]) {
            Ok(contact_summary) => contact_summary,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
    pub fn declaration_structure(&self) -> DeclarationStructure<'a> {
        let declaration_structure_start = self.contact_summary_end();
        let declaration_structure_end = self.buffer.len();

        match DeclarationStructure::new(&self.buffer[declaration_structure_start..declaration_structure_end]) {
            Ok(declaration_structure) => declaration_structure,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
    pub fn encode(unit_number: u16, module_number: u8, role_number: u8, contact_summary: ContactSummary<'_>, declaration_structure: DeclarationStructure<'_>, buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
        let contact_summary_start = CONTACT_SUMMARY_START;
        let contact_summary_end = contact_summary_start + contact_summary.buffer().len();
        let declaration_structure_start = contact_summary_end;
        let declaration_structure_end = declaration_structure_start + declaration_structure.buffer().len();

        match buffer.get_mut(..declaration_structure_end) {
            Some(field) => {
                field[0] = (unit_number >> 8) as u8;
                field[1] = unit_number as u8;
                field[2] = module_number;
                field[3] = role_number;
                field[contact_summary_start..contact_summary_end].copy_from_slice(contact_summary.buffer());
                field[declaration_structure_start..declaration_structure_end].copy_from_slice(declaration_structure.buffer());
            },
            None => return Err(SupplementaryDataError::InvalidLength),
        }

        Ok(declaration_structure_end)
    }

    fn contact_summary_end(&self) -> usize {
        let contact_summary = match self.buffer.get(CONTACT_SUMMARY_START..) {
            Some(contact_summary) => contact_summary,
            None => return self.buffer.len(),
        };

        match ContactSummary::length(contact_summary) {
            Ok(contact_summary_length) => CONTACT_SUMMARY_START + contact_summary_length,
            Err(_) => self.buffer.len(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
    pub fn into_contact_summary(self) -> ContactSummary<'a> {
        let contact_summary_start = CONTACT_SUMMARY_START;
        let contact_summary_end = self.contact_summary_end();

        match ContactSummary::new(&self.buffer[contact_summary_start..contact_summary_end]) {
            Ok(contact_summary) => contact_summary,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
    pub fn into_declaration_structure(self) -> DeclarationStructure<'a> {
        let declaration_structure_start = self.contact_summary_end();
        let declaration_structure_end = self.buffer.len();

        match DeclarationStructure::new(&self.buffer[declaration_structure_start..declaration_structure_end]) {
            Ok(declaration_structure) => declaration_structure,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::contact_summary::ContactSummary;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::declaration_structure::DeclarationStructure;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::module_status_structure::ModuleStatusStructure;

    #[test]
    fn encodes_and_reads_module_status_structure() {
        let contact_summary = ContactSummary::new(b"m\0\x00").unwrap();
        let declaration_structure = DeclarationStructure::new(&[0x00, 0x00, 0x00, 0x00]).unwrap();
        let mut buffer = [0u8; 11];
        let length = ModuleStatusStructure::encode(0x0102, 3, 4, contact_summary, declaration_structure, &mut buffer).unwrap();
        let module_status_structure = ModuleStatusStructure::new(&buffer[..length]).unwrap();

        assert_eq!(&buffer[..length], b"\x01\x02\x03\x04m\0\x00\x00\x00\x00\x00");
        assert_eq!(module_status_structure.unit_number(), 0x0102);
        assert_eq!(module_status_structure.module_number(), 3);
        assert_eq!(module_status_structure.role_number(), 4);
        assert_eq!(module_status_structure.contact_summary(), contact_summary);
        assert_eq!(module_status_structure.declaration_structure(), declaration_structure);
        assert_eq!(module_status_structure.validate(), Ok(()));
    }

    #[test]
    fn rejects_malformed_module_status_structures() {
        assert_eq!(ModuleStatusStructure::new(&[0x00, 0x01, 0x02]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(ModuleStatusStructure::new(b"\x00\x01\x02\x03m\0\x00\x00\x00\x00").err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(ModuleStatusStructure::new(b"\x00\x01\x02\x03\x80\0\x00\x00\x00\x00\x00").unwrap().validate(), Err(SupplementaryDataError::InvalidCharacter));
        assert_eq!(ModuleStatusStructure::encode(0, 0, 0, ContactSummary::new(b"m\0\x00").unwrap(), DeclarationStructure::new(&[0x00; 4]).unwrap(), &mut [0u8; 10]), Err(SupplementaryDataError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let buffer = *b"\x00\x01\x02\x03m\0\x00\x00\x00\x00\x00";

        assert_eq!(ModuleStatusStructure::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_module_status_structure() {
        let buffer = *b"\x01\x02\x03\x04m\0\x00\x00\x00\x00\x00";
        let contact_summary = ModuleStatusStructure::new(&buffer).unwrap().into_contact_summary();
        let declaration_structure = ModuleStatusStructure::new(&buffer).unwrap().into_declaration_structure();

        assert_eq!(contact_summary.buffer(), b"m\0\x00");
        assert_eq!(declaration_structure.buffer(), &[0x00, 0x00, 0x00, 0x00][..]);
    }
}
