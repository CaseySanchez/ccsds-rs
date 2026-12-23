pub use crate::service_data_unit::data_unit::DataUnitError;

use crate::service_data_unit::data_unit::DATA_UNIT_MAXIMUM_LENGTH;

/// CCSDS 133.1-B-3 - 3.2.1 Data Unit
pub struct DataUnit<'a> {
    buffer: &'a [u8],
}

impl<'a> DataUnit<'a> {
    /// CCSDS 133.1-B-3 - 3.2.1 Data Unit
    pub fn new(buffer: &'a [u8]) -> Result<Self, DataUnitError> {
        if buffer.len() as u64 > DATA_UNIT_MAXIMUM_LENGTH {
            return Err(DataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.1-B-3 - 3.2.1 Data Unit
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 133.1-B-3 - 3.2.1 Data Unit
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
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

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 2];

        let octets = match DataUnit::new(&buffer) {
            Ok(data_unit) => data_unit.buffer(),
            Err(data_unit_error) => panic!("invalid data unit: {:?}", data_unit_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_data_unit() {
        let buffer = [0xDE, 0xAD, 0xBE, 0xEF];

        let octets = match DataUnit::new(&buffer) {
            Ok(data_unit) => data_unit.into_buffer(),
            Err(data_unit_error) => panic!("invalid data unit: {:?}", data_unit_error),
        };

        assert_eq!(octets, &[0xDE, 0xAD, 0xBE, 0xEF]);
    }
}
