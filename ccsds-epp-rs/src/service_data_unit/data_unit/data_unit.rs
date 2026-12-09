pub use crate::service_data_unit::data_unit::DataUnitError;

use crate::service_data_unit::data_unit::validate_data_unit;

/// CCSDS 133.1-B-3 - 3.2.1 Data Unit
pub struct DataUnit<'a> {
    pub buffer: &'a [u8],
}

impl<'a> DataUnit<'a> {
    /// CCSDS 133.1-B-3 - 3.2.1 Data Unit
    pub fn new(buffer: &'a [u8]) -> Result<Self, DataUnitError> {
        if let Err(data_unit_error) = validate_data_unit(buffer) {
            return Err(data_unit_error);
        }

        Ok(Self { buffer })
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::data_unit::data_unit::DataUnit;

    #[test]
    fn accepts_empty_data_unit() {
        let buffer: [u8; 0] = [];

        assert!(DataUnit::new(&buffer).is_ok());
    }

    #[test]
    fn accepts_octet_aligned_data_unit() {
        let buffer = [0xDE, 0xAD, 0xBE, 0xEF];

        assert!(DataUnit::new(&buffer).is_ok());
    }
}
