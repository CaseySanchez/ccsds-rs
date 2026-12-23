pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NUMBER_OF_MODULES_LENGTH;

/// CCSDS 735.1-B-1 - 5.1.5.4 Module List
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleList<'a> {
    buffer: &'a [u8],
}

impl<'a> ModuleList<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.4 Module List
    pub fn new(buffer: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        match Self::length(buffer) {
            Ok(length) if length == buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(SupplementaryDataError::InvalidLength),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.4 Module List
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.5.4 Module List
    pub fn length(buffer: &[u8]) -> Result<usize, SupplementaryDataError> {
        let length = match buffer.first() {
            Some(number_of_modules) => NUMBER_OF_MODULES_LENGTH + usize::from(*number_of_modules),
            None => return Err(SupplementaryDataError::InvalidLength),
        };

        if buffer.len() < length {
            return Err(SupplementaryDataError::InvalidLength);
        }

        Ok(length)
    }

    /// CCSDS 735.1-B-1 - 5.1.5.4 Module List
    pub fn number_of_modules(&self) -> u8 {
        let mut number_of_modules = 0u8;

        number_of_modules |= self.buffer[0];

        number_of_modules
    }

    /// CCSDS 735.1-B-1 - 5.1.5.4 Module List
    pub fn module_numbers(&self) -> &'a [u8] {
        let module_numbers_start = NUMBER_OF_MODULES_LENGTH;
        let module_numbers_end = self.buffer.len();

        &self.buffer[module_numbers_start..module_numbers_end]
    }

    /// CCSDS 735.1-B-1 - 5.1.5.4 Module List
    pub fn encode(module_numbers: &[u8], buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
        let number_of_modules = match u8::try_from(module_numbers.len()) {
            Ok(number_of_modules) => number_of_modules,
            Err(_) => return Err(SupplementaryDataError::InvalidNumberOfEntries),
        };

        let module_numbers_start = NUMBER_OF_MODULES_LENGTH;
        let module_numbers_end = module_numbers_start + module_numbers.len();

        match buffer.get_mut(..module_numbers_end) {
            Some(field) => {
                field[0] = number_of_modules;
                field[module_numbers_start..].copy_from_slice(module_numbers);
            },
            None => return Err(SupplementaryDataError::InvalidLength),
        }

        Ok(module_numbers_end)
    }

    /// CCSDS 735.1-B-1 - 5.1.5.4 Module List
    pub fn into_module_numbers(self) -> &'a [u8] {
        let module_numbers_start = NUMBER_OF_MODULES_LENGTH;
        let module_numbers_end = self.buffer.len();

        &self.buffer[module_numbers_start..module_numbers_end]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::module_list::ModuleList;

    #[test]
    fn encodes_and_reads_module_list() {
        let mut buffer = [0u8; 4];
        let length = ModuleList::encode(&[3, 5, 7], &mut buffer).unwrap();
        let module_list = ModuleList::new(&buffer[..length]).unwrap();

        assert_eq!(module_list.number_of_modules(), 3);
        assert_eq!(module_list.module_numbers(), &[3, 5, 7]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(ModuleList::new(&[]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(ModuleList::new(&[2, 1]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(ModuleList::new(&[1, 1, 1]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(ModuleList::encode(&[1, 2], &mut [0u8; 2]), Err(SupplementaryDataError::InvalidLength));
        assert_eq!(ModuleList::encode(&[0u8; 256], &mut [0u8; 257]), Err(SupplementaryDataError::InvalidNumberOfEntries));
    }

    #[test]
    fn returns_buffer() {
        let buffer = [0u8];

        assert_eq!(ModuleList::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_module_list() {
        let buffer = [3, 3, 5, 7];
        let module_numbers = ModuleList::new(&buffer).unwrap().into_module_numbers();

        assert_eq!(module_numbers, &[3, 5, 7]);
    }
}
