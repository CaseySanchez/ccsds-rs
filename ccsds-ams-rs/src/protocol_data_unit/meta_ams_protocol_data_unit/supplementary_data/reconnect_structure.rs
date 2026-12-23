pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::module_list::ModuleList;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::module_status_structure::ModuleStatusStructure;

/// CCSDS 735.1-B-1 - 5.1.5.19 Reconnect Structure
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReconnectStructure<'a> {
    buffer: &'a [u8],
}

impl<'a> ReconnectStructure<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.19 Reconnect Structure
    pub fn new(buffer: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        match Self::length(buffer) {
            Ok(length) if length == buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(SupplementaryDataError::InvalidLength),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.19 Reconnect Structure
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.5.19 Reconnect Structure
    pub fn length(buffer: &[u8]) -> Result<usize, SupplementaryDataError> {
        let module_status_structure_length = match ModuleStatusStructure::length(buffer) {
            Ok(module_status_structure_length) => module_status_structure_length,
            Err(supplementary_data_error) => return Err(supplementary_data_error),
        };

        match ModuleList::length(&buffer[module_status_structure_length..]) {
            Ok(module_list_length) => Ok(module_status_structure_length + module_list_length),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.19 Reconnect Structure
    pub fn validate(&self) -> Result<(), SupplementaryDataError> {
        self.module_status_structure().validate()
    }

    /// CCSDS 735.1-B-1 - 5.1.5.19 Reconnect Structure
    pub fn module_status_structure(&self) -> ModuleStatusStructure<'a> {
        let module_status_structure_end = self.module_status_structure_end();
        let module_status_structure_start = 0;

        match ModuleStatusStructure::new(&self.buffer[module_status_structure_start..module_status_structure_end]) {
            Ok(module_status_structure) => module_status_structure,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.19 Reconnect Structure
    pub fn module_list(&self) -> ModuleList<'a> {
        let module_list_start = self.module_status_structure_end();
        let module_list_end = self.buffer.len();

        match ModuleList::new(&self.buffer[module_list_start..module_list_end]) {
            Ok(module_list) => module_list,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.19 Reconnect Structure
    pub fn encode(module_status_structure: ModuleStatusStructure<'_>, module_numbers: &[u8], buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
        let module_status_structure_end = module_status_structure.buffer().len();

        let (module_status_structure_field, module_list_field) = match buffer.split_at_mut_checked(module_status_structure_end) {
            Some(fields) => fields,
            None => return Err(SupplementaryDataError::InvalidLength),
        };

        module_status_structure_field.copy_from_slice(module_status_structure.buffer());

        match ModuleList::encode(module_numbers, module_list_field) {
            Ok(module_list_length) => Ok(module_status_structure_end + module_list_length),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    fn module_status_structure_end(&self) -> usize {
        match ModuleStatusStructure::length(self.buffer) {
            Ok(module_status_structure_length) => module_status_structure_length,
            Err(_) => self.buffer.len(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.19 Reconnect Structure
    pub fn into_module_status_structure(self) -> ModuleStatusStructure<'a> {
        let module_status_structure_end = self.module_status_structure_end();
        let module_status_structure_start = 0;

        match ModuleStatusStructure::new(&self.buffer[module_status_structure_start..module_status_structure_end]) {
            Ok(module_status_structure) => module_status_structure,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.19 Reconnect Structure
    pub fn into_module_list(self) -> ModuleList<'a> {
        let module_list_start = self.module_status_structure_end();
        let module_list_end = self.buffer.len();

        match ModuleList::new(&self.buffer[module_list_start..module_list_end]) {
            Ok(module_list) => module_list,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::module_status_structure::ModuleStatusStructure;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::reconnect_structure::ReconnectStructure;

    const MODULE_STATUS_STRUCTURE: &[u8] = b"\x00\x01\x02\x03m\0\x00\x00\x00\x00\x00";

    #[test]
    fn encodes_and_reads_reconnect_structure() {
        let module_status_structure = ModuleStatusStructure::new(MODULE_STATUS_STRUCTURE).unwrap();
        let mut buffer = [0u8; 14];
        let length = ReconnectStructure::encode(module_status_structure, &[2, 3], &mut buffer).unwrap();
        let reconnect_structure = ReconnectStructure::new(&buffer[..length]).unwrap();

        assert_eq!(length, 14);
        assert_eq!(reconnect_structure.module_status_structure(), module_status_structure);
        assert_eq!(reconnect_structure.module_list().module_numbers(), &[2, 3]);
        assert_eq!(reconnect_structure.validate(), Ok(()));
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(ReconnectStructure::new(MODULE_STATUS_STRUCTURE).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(ReconnectStructure::encode(ModuleStatusStructure::new(MODULE_STATUS_STRUCTURE).unwrap(), &[2], &mut [0u8; 12]), Err(SupplementaryDataError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let buffer = *b"\x00\x01\x02\x03m\0\x00\x00\x00\x00\x00\x00";

        assert_eq!(ReconnectStructure::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_reconnect_structure() {
        let buffer = *b"\x00\x01\x02\x03m\0\x00\x00\x00\x00\x00\x02\x02\x03";
        let module_status_structure = ReconnectStructure::new(&buffer).unwrap().into_module_status_structure();
        let module_list = ReconnectStructure::new(&buffer).unwrap().into_module_list();

        assert_eq!(module_status_structure.buffer(), MODULE_STATUS_STRUCTURE);
        assert_eq!(module_list.buffer(), &[2, 2, 3][..]);
    }
}
