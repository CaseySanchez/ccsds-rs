pub use crate::service_data_unit::data_unit::DataUnitError;

use crate::service_data_unit::data_unit::DATA_UNIT_MAXIMUM_LENGTH;

/// CCSDS 133.1-B-3 - 3.2.1 Data Unit
pub struct DataUnitMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> DataUnitMut<'a> {
    /// CCSDS 133.1-B-3 - 3.2.1 Data Unit
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, DataUnitError> {
        if buffer.len() as u64 > DATA_UNIT_MAXIMUM_LENGTH {
            return Err(DataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.1-B-3 - 3.2.1 Data Unit
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 133.1-B-3 - 3.2.1 Data Unit
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 133.1-B-3 - 3.2.1 Data Unit
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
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

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 2];

        let mut data_unit = match DataUnitMut::new(&mut buffer) {
            Ok(data_unit) => data_unit,
            Err(data_unit_error) => panic!("invalid data unit: {:?}", data_unit_error),
        };

        assert_eq!(data_unit.buffer(), &[0u8; 2]);

        data_unit.buffer_mut().fill(0xFF);

        assert_eq!(data_unit.buffer(), &[0xFF; 2]);
        assert_eq!(buffer, [0xFF; 2]);
    }

    #[test]
    fn into_buffer_mut_outlives_data_unit_mut() {
        let mut buffer = [0u8; 2];

        let octets = match DataUnitMut::new(&mut buffer) {
            Ok(data_unit) => data_unit.into_buffer_mut(),
            Err(data_unit_error) => panic!("invalid data unit: {:?}", data_unit_error),
        };

        octets.copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(buffer, [0xBE, 0xEF]);
    }
}
