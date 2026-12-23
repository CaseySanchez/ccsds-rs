pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::module_status_structure::ModuleStatusStructure;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NUMBER_OF_MODULE_STATUS_STRUCTURES_LENGTH;

/// CCSDS 735.1-B-1 - 5.1.5.16 Module Status List
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleStatusList<'a> {
    buffer: &'a [u8],
}

impl<'a> ModuleStatusList<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.16 Module Status List
    pub fn new(buffer: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        match Self::length(buffer) {
            Ok(length) if length == buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(SupplementaryDataError::InvalidLength),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.16 Module Status List
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.5.16 Module Status List
    pub fn length(buffer: &[u8]) -> Result<usize, SupplementaryDataError> {
        let mut number_of_module_status_structures = 0u32;

        match buffer.get(..NUMBER_OF_MODULE_STATUS_STRUCTURES_LENGTH) {
            Some(field) => {
                number_of_module_status_structures |= (field[0] as u32) << 24;
                number_of_module_status_structures |= (field[1] as u32) << 16;
                number_of_module_status_structures |= (field[2] as u32) << 8;
                number_of_module_status_structures |= field[3] as u32;
            },
            None => return Err(SupplementaryDataError::InvalidLength),
        }

        let mut length = NUMBER_OF_MODULE_STATUS_STRUCTURES_LENGTH;

        for _ in 0..number_of_module_status_structures {
            let module_status_structure = match buffer.get(length..) {
                Some(module_status_structure) => module_status_structure,
                None => return Err(SupplementaryDataError::InvalidLength),
            };

            match ModuleStatusStructure::length(module_status_structure) {
                Ok(module_status_structure_length) => length += module_status_structure_length,
                Err(supplementary_data_error) => return Err(supplementary_data_error),
            }
        }

        Ok(length)
    }

    /// CCSDS 735.1-B-1 - 5.1.5.16 Module Status List
    pub fn validate(&self) -> Result<(), SupplementaryDataError> {
        for module_status_structure in self.module_status_structures() {
            if let Err(supplementary_data_error) = module_status_structure.validate() {
                return Err(supplementary_data_error);
            }
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.1.5.16 Module Status List
    pub fn number_of_module_status_structures(&self) -> u32 {
        let mut number_of_module_status_structures = 0u32;

        number_of_module_status_structures |= (self.buffer[0] as u32) << 24;
        number_of_module_status_structures |= (self.buffer[1] as u32) << 16;
        number_of_module_status_structures |= (self.buffer[2] as u32) << 8;
        number_of_module_status_structures |= self.buffer[3] as u32;

        number_of_module_status_structures
    }

    /// CCSDS 735.1-B-1 - 5.1.5.16 Module Status List
    pub fn module_status_structures(&self) -> impl Iterator<Item = ModuleStatusStructure<'a>> {
        let module_status_structures_start = NUMBER_OF_MODULE_STATUS_STRUCTURES_LENGTH;
        let module_status_structures_end = self.buffer.len();

        let mut module_status_structures: &'a [u8] = &self.buffer[module_status_structures_start..module_status_structures_end];

        core::iter::from_fn(move || {
            let module_status_structure_length = match ModuleStatusStructure::length(module_status_structures) {
                Ok(module_status_structure_length) => module_status_structure_length,
                Err(_) => return None,
            };

            match module_status_structures.split_at_checked(module_status_structure_length) {
                Some((module_status_structure, remainder)) => {
                    module_status_structures = remainder;

                    match ModuleStatusStructure::new(module_status_structure) {
                        Ok(module_status_structure) => Some(module_status_structure),
                        Err(_) => unreachable!(),
                    }
                },
                None => None,
            }
        })
    }

    /// CCSDS 735.1-B-1 - 5.1.5.16 Module Status List
    pub fn encode(module_status_structures: &[ModuleStatusStructure<'_>], buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
        let number_of_module_status_structures = match u32::try_from(module_status_structures.len()) {
            Ok(number_of_module_status_structures) => number_of_module_status_structures,
            Err(_) => return Err(SupplementaryDataError::InvalidNumberOfEntries),
        };

        match buffer.get_mut(..NUMBER_OF_MODULE_STATUS_STRUCTURES_LENGTH) {
            Some(field) => field.copy_from_slice(&number_of_module_status_structures.to_be_bytes()),
            None => return Err(SupplementaryDataError::InvalidLength),
        }

        let mut length = NUMBER_OF_MODULE_STATUS_STRUCTURES_LENGTH;

        for module_status_structure in module_status_structures {
            let module_status_structure_start = length;
            let module_status_structure_end = module_status_structure_start + module_status_structure.buffer().len();

            match buffer.get_mut(module_status_structure_start..module_status_structure_end) {
                Some(field) => field.copy_from_slice(module_status_structure.buffer()),
                None => return Err(SupplementaryDataError::InvalidLength),
            }

            length = module_status_structure_end;
        }

        Ok(length)
    }

    /// CCSDS 735.1-B-1 - 5.1.5.16 Module Status List
    pub fn into_module_status_structures(self) -> impl Iterator<Item = ModuleStatusStructure<'a>> {
        let module_status_structures_start = NUMBER_OF_MODULE_STATUS_STRUCTURES_LENGTH;
        let module_status_structures_end = self.buffer.len();

        let mut module_status_structures: &'a [u8] = &self.buffer[module_status_structures_start..module_status_structures_end];

        core::iter::from_fn(move || {
            let module_status_structure_length = match ModuleStatusStructure::length(module_status_structures) {
                Ok(module_status_structure_length) => module_status_structure_length,
                Err(_) => return None,
            };

            match module_status_structures.split_at_checked(module_status_structure_length) {
                Some((module_status_structure, remainder)) => {
                    module_status_structures = remainder;

                    match ModuleStatusStructure::new(module_status_structure) {
                        Ok(module_status_structure) => Some(module_status_structure),
                        Err(_) => unreachable!(),
                    }
                },
                None => None,
            }
        })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::module_status_list::ModuleStatusList;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::module_status_structure::ModuleStatusStructure;

    const MODULE_STATUS_STRUCTURE: &[u8] = b"\x00\x01\x02\x03m\0\x00\x00\x00\x00\x00";

    #[test]
    fn encodes_and_reads_module_status_list() {
        let module_status_structures = [ModuleStatusStructure::new(MODULE_STATUS_STRUCTURE).unwrap(); 2];
        let mut buffer = [0u8; 26];
        let length = ModuleStatusList::encode(&module_status_structures, &mut buffer).unwrap();
        let module_status_list = ModuleStatusList::new(&buffer[..length]).unwrap();

        assert_eq!(length, 26);
        assert_eq!(module_status_list.number_of_module_status_structures(), 2);
        assert_eq!(module_status_list.module_status_structures().count(), 2);
        assert_eq!(module_status_list.validate(), Ok(()));
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(ModuleStatusList::new(&[0, 0, 0]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(ModuleStatusList::new(&[0, 0, 0, 1]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(ModuleStatusList::new(&[0, 0, 0, 0, 0]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(ModuleStatusList::encode(&[ModuleStatusStructure::new(MODULE_STATUS_STRUCTURE).unwrap()], &mut [0u8; 14]), Err(SupplementaryDataError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let buffer = [0u8; 4];

        assert_eq!(ModuleStatusList::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_module_status_list() {
        let buffer = *b"\x00\x00\x00\x02\x00\x01\x02\x03m\0\x00\x00\x00\x00\x00\x00\x01\x02\x03m\0\x00\x00\x00\x00\x00";
        let mut module_status_structures = ModuleStatusList::new(&buffer).unwrap().into_module_status_structures();

        assert_eq!(module_status_structures.next().unwrap().buffer(), MODULE_STATUS_STRUCTURE);
        assert_eq!(module_status_structures.next().unwrap().buffer(), MODULE_STATUS_STRUCTURE);
        assert!(module_status_structures.next().is_none());
    }
}
