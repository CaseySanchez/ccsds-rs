pub use crate::service_data_unit::data_unit::DataUnitError;

use crate::service_data_unit::data_unit::validate_data_unit;

/// CCSDS 133.1-B-3 - 3.2.1 Data Unit
pub struct DataUnitMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> DataUnitMut<'a> {
    /// CCSDS 133.1-B-3 - 3.2.1 Data Unit
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, DataUnitError> {
        if let Err(data_unit_error) = validate_data_unit(buffer) {
            return Err(data_unit_error);
        }

        Ok(Self { buffer })
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::data_unit::data_unit_mut::DataUnitMut;

    #[test]
    fn accepts_octet_aligned_data_unit() {
        let mut buffer = [0xDE, 0xAD, 0xBE, 0xEF];

        assert!(DataUnitMut::new(&mut buffer).is_ok());
    }
}
