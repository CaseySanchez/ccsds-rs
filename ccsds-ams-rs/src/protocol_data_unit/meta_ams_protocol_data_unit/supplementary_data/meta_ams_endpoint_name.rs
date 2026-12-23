pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NULL_CHARACTER;

/// CCSDS 735.1-B-1 - 5.1.5.2 MAMS Endpoint Name
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetaAmsEndpointName<'a> {
    buffer: &'a [u8],
}

impl<'a> MetaAmsEndpointName<'a> {
    /// CCSDS 735.1-B-1 - 5.1.5.2 MAMS Endpoint Name
    pub fn new(buffer: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        match Self::length(buffer) {
            Ok(length) if length == buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(SupplementaryDataError::InvalidLength),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.2 MAMS Endpoint Name
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.5.1 General
    pub fn length(buffer: &[u8]) -> Result<usize, SupplementaryDataError> {
        match buffer.iter().position(|octet| *octet == NULL_CHARACTER) {
            Some(null_character_index) => Ok(null_character_index + 1),
            None => Err(SupplementaryDataError::MissingNullCharacter),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.1 General
    pub fn validate(&self) -> Result<(), SupplementaryDataError> {
        if !self.meta_ams_endpoint_name().is_ascii() {
            return Err(SupplementaryDataError::InvalidCharacter);
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.1.5.2 MAMS Endpoint Name
    pub fn meta_ams_endpoint_name(&self) -> &'a [u8] {
        let meta_ams_endpoint_name_start = 0;
        let meta_ams_endpoint_name_end = self.buffer.len().saturating_sub(1);

        &self.buffer[meta_ams_endpoint_name_start..meta_ams_endpoint_name_end]
    }

    /// CCSDS 735.1-B-1 - 5.1.5.2 MAMS Endpoint Name
    pub fn encode(meta_ams_endpoint_name: &[u8], buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
        if !meta_ams_endpoint_name.is_ascii() || meta_ams_endpoint_name.contains(&NULL_CHARACTER) {
            return Err(SupplementaryDataError::InvalidCharacter);
        }

        let meta_ams_endpoint_name_start = 0;
        let meta_ams_endpoint_name_end = meta_ams_endpoint_name_start + meta_ams_endpoint_name.len();

        match buffer.get_mut(meta_ams_endpoint_name_start..=meta_ams_endpoint_name_end) {
            Some(field) => {
                field[meta_ams_endpoint_name_start..meta_ams_endpoint_name_end].copy_from_slice(meta_ams_endpoint_name);
                field[meta_ams_endpoint_name_end] = NULL_CHARACTER;
            },
            None => return Err(SupplementaryDataError::InvalidLength),
        }

        Ok(meta_ams_endpoint_name_end + 1)
    }

    /// CCSDS 735.1-B-1 - 5.1.5.2 MAMS Endpoint Name
    pub fn into_meta_ams_endpoint_name(self) -> &'a [u8] {
        let meta_ams_endpoint_name_start = 0;
        let meta_ams_endpoint_name_end = self.buffer.len().saturating_sub(1);

        &self.buffer[meta_ams_endpoint_name_start..meta_ams_endpoint_name_end]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::meta_ams_endpoint_name::MetaAmsEndpointName;

    #[test]
    fn reads_null_terminated_name() {
        let meta_ams_endpoint_name = MetaAmsEndpointName::new(b"host:5000\0").unwrap();

        assert_eq!(meta_ams_endpoint_name.meta_ams_endpoint_name(), b"host:5000");
        assert_eq!(meta_ams_endpoint_name.validate(), Ok(()));
        assert_eq!(MetaAmsEndpointName::length(b"a\0b\0"), Ok(2));
    }

    #[test]
    fn rejects_missing_null_character_and_trailing_octets() {
        assert_eq!(MetaAmsEndpointName::new(b"host").err(), Some(SupplementaryDataError::MissingNullCharacter));
        assert_eq!(MetaAmsEndpointName::new(b"a\0b").err(), Some(SupplementaryDataError::InvalidLength));
    }

    #[test]
    fn rejects_non_ascii_characters() {
        assert_eq!(MetaAmsEndpointName::new(&[0x80, 0]).unwrap().validate(), Err(SupplementaryDataError::InvalidCharacter));
    }

    #[test]
    fn encodes_name() {
        let mut buffer = [0xFFu8; 6];

        assert_eq!(MetaAmsEndpointName::encode(b"abc", &mut buffer), Ok(4));
        assert_eq!(&buffer[..4], b"abc\0");
        assert_eq!(MetaAmsEndpointName::encode(b"abcdef", &mut buffer), Err(SupplementaryDataError::InvalidLength));
        assert_eq!(MetaAmsEndpointName::encode(b"a\0", &mut buffer), Err(SupplementaryDataError::InvalidCharacter));
    }

    #[test]
    fn returns_buffer() {
        let buffer = *b"m\0";

        assert_eq!(MetaAmsEndpointName::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_meta_ams_endpoint_name() {
        let buffer = *b"host:5000\0";
        let meta_ams_endpoint_name = MetaAmsEndpointName::new(&buffer).unwrap().into_meta_ams_endpoint_name();

        assert_eq!(meta_ams_endpoint_name, b"host:5000");
    }
}
