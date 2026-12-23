pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::meta_ams_endpoint_name::MetaAmsEndpointName;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::UNIT_NUMBER_LENGTH;

/// CCSDS 735.1-B-1 - 5.1.5.3 Cell Descriptor
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellDescriptor<'a> {
    buffer: &'a [u8],
}

impl<'a> CellDescriptor<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.3 Cell Descriptor
    pub fn new(buffer: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        match Self::length(buffer) {
            Ok(length) if length == buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(SupplementaryDataError::InvalidLength),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.3 Cell Descriptor
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.5.3 Cell Descriptor
    pub fn length(buffer: &[u8]) -> Result<usize, SupplementaryDataError> {
        let meta_ams_endpoint_name = match buffer.get(UNIT_NUMBER_LENGTH..) {
            Some(meta_ams_endpoint_name) => meta_ams_endpoint_name,
            None => return Err(SupplementaryDataError::InvalidLength),
        };

        match MetaAmsEndpointName::length(meta_ams_endpoint_name) {
            Ok(meta_ams_endpoint_name_length) => Ok(UNIT_NUMBER_LENGTH + meta_ams_endpoint_name_length),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.3 Cell Descriptor
    pub fn validate(&self) -> Result<(), SupplementaryDataError> {
        self.meta_ams_endpoint_name().validate()
    }

    /// CCSDS 735.1-B-1 - 5.1.5.3 Cell Descriptor
    pub fn unit_number(&self) -> u16 {
        let mut unit_number = 0u16;

        unit_number |= (self.buffer[0] as u16) << 8;
        unit_number |= self.buffer[1] as u16;

        unit_number
    }

    /// CCSDS 735.1-B-1 - 5.1.5.3 Cell Descriptor
    pub fn meta_ams_endpoint_name(&self) -> MetaAmsEndpointName<'a> {
        let meta_ams_endpoint_name_start = UNIT_NUMBER_LENGTH;
        let meta_ams_endpoint_name_end = self.buffer.len();

        match MetaAmsEndpointName::new(&self.buffer[meta_ams_endpoint_name_start..meta_ams_endpoint_name_end]) {
            Ok(meta_ams_endpoint_name) => meta_ams_endpoint_name,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.3 Cell Descriptor
    pub fn encode(unit_number: u16, meta_ams_endpoint_name: &[u8], buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
        let (unit_number_field, meta_ams_endpoint_name_field) = match buffer.split_at_mut_checked(UNIT_NUMBER_LENGTH) {
            Some(fields) => fields,
            None => return Err(SupplementaryDataError::InvalidLength),
        };

        unit_number_field[0] = (unit_number >> 8) as u8;
        unit_number_field[1] = unit_number as u8;

        match MetaAmsEndpointName::encode(meta_ams_endpoint_name, meta_ams_endpoint_name_field) {
            Ok(meta_ams_endpoint_name_length) => Ok(UNIT_NUMBER_LENGTH + meta_ams_endpoint_name_length),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.3 Cell Descriptor
    pub fn into_meta_ams_endpoint_name(self) -> MetaAmsEndpointName<'a> {
        let meta_ams_endpoint_name_start = UNIT_NUMBER_LENGTH;
        let meta_ams_endpoint_name_end = self.buffer.len();

        match MetaAmsEndpointName::new(&self.buffer[meta_ams_endpoint_name_start..meta_ams_endpoint_name_end]) {
            Ok(meta_ams_endpoint_name) => meta_ams_endpoint_name,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::cell_descriptor::CellDescriptor;

    #[test]
    fn encodes_and_reads_cell_descriptor() {
        let mut buffer = [0u8; 8];
        let length = CellDescriptor::encode(0x0102, b"reg", &mut buffer).unwrap();
        let cell_descriptor = CellDescriptor::new(&buffer[..length]).unwrap();

        assert_eq!(length, 6);
        assert_eq!(cell_descriptor.unit_number(), 0x0102);
        assert_eq!(cell_descriptor.meta_ams_endpoint_name().meta_ams_endpoint_name(), b"reg");
        assert_eq!(cell_descriptor.validate(), Ok(()));
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(CellDescriptor::new(&[0]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(CellDescriptor::new(&[0, 1, b'a']).err(), Some(SupplementaryDataError::MissingNullCharacter));
        assert_eq!(CellDescriptor::encode(1, b"abc", &mut [0u8; 5]), Err(SupplementaryDataError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let buffer = *b"\x00\x01m\0";

        assert_eq!(CellDescriptor::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_cell_descriptor() {
        let buffer = *b"\x01\x02reg\0";
        let meta_ams_endpoint_name = CellDescriptor::new(&buffer).unwrap().into_meta_ams_endpoint_name();

        assert_eq!(meta_ams_endpoint_name.buffer(), b"reg\0");
    }
}
