pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::MetaAmsProtocolDataUnitError;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitHeader;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::CHECKSUM_LENGTH;

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetaAmsProtocolDataUnit<'a> {
    buffer: &'a [u8],
}

impl<'a> MetaAmsProtocolDataUnit<'a> {
    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn new(buffer: &'a [u8]) -> Result<Self, MetaAmsProtocolDataUnitError> {
        match MetaAmsProtocolDataUnitHeader::length(buffer) {
            Ok(meta_ams_protocol_data_unit_header_length) if meta_ams_protocol_data_unit_header_length <= buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(MetaAmsProtocolDataUnitError::InvalidLength),
            Err(meta_ams_protocol_data_unit_header_error) => Err(MetaAmsProtocolDataUnitError::MetaAmsProtocolDataUnitHeaderError(meta_ams_protocol_data_unit_header_error)),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn validate(&self) -> Result<(), MetaAmsProtocolDataUnitError> {
        let meta_ams_protocol_data_unit_header = self.meta_ams_protocol_data_unit_header();

        if let Err(meta_ams_protocol_data_unit_header_error) = meta_ams_protocol_data_unit_header.validate() {
            return Err(MetaAmsProtocolDataUnitError::MetaAmsProtocolDataUnitHeaderError(meta_ams_protocol_data_unit_header_error));
        }

        let mut meta_ams_protocol_data_unit_length = self.supplementary_data_end();

        if meta_ams_protocol_data_unit_header.checksum_flag() {
            meta_ams_protocol_data_unit_length += CHECKSUM_LENGTH;
        }

        if self.buffer.len() != meta_ams_protocol_data_unit_length {
            return Err(MetaAmsProtocolDataUnitError::LengthMismatch);
        }

        let checksum = match self.checksum() {
            Ok(checksum) => checksum,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

        if let Some(checksum) = checksum {
            let computed_checksum = match self.computed_checksum() {
                Ok(computed_checksum) => computed_checksum,
                Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
            };

            if checksum != computed_checksum {
                return Err(MetaAmsProtocolDataUnitError::ChecksumMismatch);
            }
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn meta_ams_protocol_data_unit_header(&self) -> MetaAmsProtocolDataUnitHeader<'a> {
        let meta_ams_protocol_data_unit_header_end = match MetaAmsProtocolDataUnitHeader::length(self.buffer) {
            Ok(meta_ams_protocol_data_unit_header_end) => meta_ams_protocol_data_unit_header_end,
            Err(_) => unreachable!(),
        };

        let meta_ams_protocol_data_unit_header_start = 0;

        match MetaAmsProtocolDataUnitHeader::new(&self.buffer[meta_ams_protocol_data_unit_header_start..meta_ams_protocol_data_unit_header_end]) {
            Ok(meta_ams_protocol_data_unit_header) => meta_ams_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.4 Meta-AMS Digital Signatures
    pub fn digital_signature(&self) -> Result<&'a [u8], MetaAmsProtocolDataUnitError> {
        let (digital_signature_start, digital_signature_end) = self.digital_signature_bounds();

        match self.buffer.get(digital_signature_start..digital_signature_end) {
            Some(digital_signature) => Ok(digital_signature),
            None => Err(MetaAmsProtocolDataUnitError::InvalidLength),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5 Meta-AMS Supplementary Data Values
    pub fn supplementary_data(&self) -> Result<&'a [u8], MetaAmsProtocolDataUnitError> {
        let (_, supplementary_data_start) = self.digital_signature_bounds();

        let supplementary_data_end = self.supplementary_data_end();

        match self.buffer.get(supplementary_data_start..supplementary_data_end) {
            Some(supplementary_data) => Ok(supplementary_data),
            None => Err(MetaAmsProtocolDataUnitError::InvalidLength),
        }
    }

    fn digital_signature_bounds(&self) -> (usize, usize) {
        let meta_ams_protocol_data_unit_header = self.meta_ams_protocol_data_unit_header();

        let digital_signature_start = meta_ams_protocol_data_unit_header.buffer().len();
        let digital_signature_end = digital_signature_start + usize::from(meta_ams_protocol_data_unit_header.length_of_digital_signature());

        (digital_signature_start, digital_signature_end)
    }

    fn supplementary_data_end(&self) -> usize {
        let meta_ams_protocol_data_unit_header = self.meta_ams_protocol_data_unit_header();

        meta_ams_protocol_data_unit_header.buffer().len() + usize::from(meta_ams_protocol_data_unit_header.length_of_digital_signature()) + usize::from(meta_ams_protocol_data_unit_header.length_of_supplementary_data())
    }

    fn checksum_flag(&self) -> bool {
        self.meta_ams_protocol_data_unit_header().checksum_flag()
    }

    /// CCSDS 735.1-B-1 - 4.1 General
    pub fn checksum(&self) -> Result<Option<u16>, MetaAmsProtocolDataUnitError> {
        if !self.checksum_flag() {
            return Ok(None);
        }

        let non_checksum_end = self.supplementary_data_end();

        let checksum_start = non_checksum_end;
        let checksum_end = checksum_start + CHECKSUM_LENGTH;

        let checksum_field = match self.buffer.get(checksum_start..checksum_end) {
            Some(checksum_field) => checksum_field,
            None => return Err(MetaAmsProtocolDataUnitError::InvalidLength),
        };

        let mut checksum = 0u16;

        checksum |= (checksum_field[0] as u16) << 8;
        checksum |= checksum_field[1] as u16;

        Ok(Some(checksum))
    }

    /// CCSDS 735.1-B-1 - 4.1 General
    pub fn computed_checksum(&self) -> Result<u16, MetaAmsProtocolDataUnitError> {
        let non_checksum_end = self.supplementary_data_end();

        let non_checksum_portion = match self.buffer.get(..non_checksum_end) {
            Some(non_checksum_portion) => non_checksum_portion,
            None => return Err(MetaAmsProtocolDataUnitError::InvalidLength),
        };

        let mut computed_checksum = 0u16;

        for octets in non_checksum_portion.chunks(2) {
            let mut word = 0u16;

            word |= (octets[0] as u16) << 8;

            if let Some(octet) = octets.get(1) {
                word |= *octet as u16;
            }

            computed_checksum = computed_checksum.wrapping_add(word);
        }

        Ok(computed_checksum)
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn into_meta_ams_protocol_data_unit_header(self) -> MetaAmsProtocolDataUnitHeader<'a> {
        let meta_ams_protocol_data_unit_header_end = match MetaAmsProtocolDataUnitHeader::length(self.buffer) {
            Ok(meta_ams_protocol_data_unit_header_end) => meta_ams_protocol_data_unit_header_end,
            Err(_) => unreachable!(),
        };

        let meta_ams_protocol_data_unit_header_start = 0;

        match MetaAmsProtocolDataUnitHeader::new(&self.buffer[meta_ams_protocol_data_unit_header_start..meta_ams_protocol_data_unit_header_end]) {
            Ok(meta_ams_protocol_data_unit_header) => meta_ams_protocol_data_unit_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.4 Meta-AMS Digital Signatures
    pub fn into_digital_signature(self) -> Result<&'a [u8], MetaAmsProtocolDataUnitError> {
        let (digital_signature_start, digital_signature_end) = self.digital_signature_bounds();

        match self.buffer.get(digital_signature_start..digital_signature_end) {
            Some(digital_signature) => Ok(digital_signature),
            None => Err(MetaAmsProtocolDataUnitError::InvalidLength),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5 Meta-AMS Supplementary Data Values
    pub fn into_supplementary_data(self) -> Result<&'a [u8], MetaAmsProtocolDataUnitError> {
        let (_, supplementary_data_start) = self.digital_signature_bounds();

        let supplementary_data_end = self.supplementary_data_end();

        match self.buffer.get(supplementary_data_start..supplementary_data_end) {
            Some(supplementary_data) => Ok(supplementary_data),
            None => Err(MetaAmsProtocolDataUnitError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::MetaAmsProtocolDataUnitError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit::MetaAmsProtocolDataUnit;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitHeaderError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_mut::MetaAmsProtocolDataUnitMut;

    const PROTOCOL_DATA_UNIT: [u8; 21] = [0b0010_0111, 1, 0, 2, 0, 2, 0, 3, 0, 0, 0, 0, 0b0001_0000, 0x2A, 0xD1, 0xD2, b'a', b'b', 0, 0, 0];

    fn protocol_data_unit_with_checksum() -> [u8; 21] {
        let mut buffer = PROTOCOL_DATA_UNIT;
        let mut meta_ams_protocol_data_unit_mut = MetaAmsProtocolDataUnitMut::new(&mut buffer).unwrap();
        let computed_checksum = meta_ams_protocol_data_unit_mut.computed_checksum().unwrap();

        meta_ams_protocol_data_unit_mut.set_checksum(computed_checksum).unwrap();

        buffer
    }

    #[test]
    fn reads_each_field() {
        let buffer = protocol_data_unit_with_checksum();
        let meta_ams_protocol_data_unit = MetaAmsProtocolDataUnit::new(&buffer).unwrap();

        assert_eq!(meta_ams_protocol_data_unit.meta_ams_protocol_data_unit_header().meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::AnnounceRegistrar);
        assert_eq!(meta_ams_protocol_data_unit.digital_signature(), Ok(&[0xD1, 0xD2][..]));
        assert_eq!(meta_ams_protocol_data_unit.supplementary_data(), Ok(&[b'a', b'b', 0][..]));
        assert_eq!(meta_ams_protocol_data_unit.validate(), Ok(()));
    }

    #[test]
    fn rejects_checksum_mismatch() {
        let mut buffer = protocol_data_unit_with_checksum();

        buffer[20] ^= 1;

        assert_eq!(MetaAmsProtocolDataUnit::new(&buffer).unwrap().validate(), Err(MetaAmsProtocolDataUnitError::ChecksumMismatch));
    }

    #[test]
    fn rejects_length_mismatch() {
        let buffer = protocol_data_unit_with_checksum();

        assert_eq!(MetaAmsProtocolDataUnit::new(&buffer[..20]).unwrap().validate(), Err(MetaAmsProtocolDataUnitError::LengthMismatch));
    }

    #[test]
    fn omits_checksum_when_flag_is_clear() {
        let mut buffer = PROTOCOL_DATA_UNIT;

        buffer[0] = 0b0000_0111;

        let meta_ams_protocol_data_unit = MetaAmsProtocolDataUnit::new(&buffer[..19]).unwrap();

        assert_eq!(meta_ams_protocol_data_unit.checksum(), Ok(None));
        assert_eq!(meta_ams_protocol_data_unit.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_header() {
        let mut buffer = protocol_data_unit_with_checksum();

        buffer[0] = 0b0010_0000;

        assert_eq!(MetaAmsProtocolDataUnit::new(&buffer).unwrap().validate(), Err(MetaAmsProtocolDataUnitError::MetaAmsProtocolDataUnitHeaderError(MetaAmsProtocolDataUnitHeaderError::InvalidMetaAmsProtocolDataUnitType)));
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(MetaAmsProtocolDataUnit::new(&PROTOCOL_DATA_UNIT[..13]).err(), Some(MetaAmsProtocolDataUnitError::InvalidLength));
        assert_eq!(MetaAmsProtocolDataUnit::new(&PROTOCOL_DATA_UNIT[..12]).err(), Some(MetaAmsProtocolDataUnitError::MetaAmsProtocolDataUnitHeaderError(MetaAmsProtocolDataUnitHeaderError::InvalidLength)));
    }

    #[test]
    fn returns_buffer() {
        let buffer = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0b0001_1101, 0, 0, 0, 0, 0];

        assert_eq!(MetaAmsProtocolDataUnit::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_meta_ams_protocol_data_unit() {
        let buffer = PROTOCOL_DATA_UNIT;
        let meta_ams_protocol_data_unit_header = MetaAmsProtocolDataUnit::new(&buffer).unwrap().into_meta_ams_protocol_data_unit_header();
        let digital_signature = MetaAmsProtocolDataUnit::new(&buffer).unwrap().into_digital_signature();
        let supplementary_data = MetaAmsProtocolDataUnit::new(&buffer).unwrap().into_supplementary_data();

        assert_eq!(meta_ams_protocol_data_unit_header.buffer(), &PROTOCOL_DATA_UNIT[..14]);
        assert_eq!(digital_signature, Ok(&[0xD1, 0xD2][..]));
        assert_eq!(supplementary_data, Ok(&[b'a', b'b', 0][..]));
        assert_eq!(MetaAmsProtocolDataUnit::new(&buffer[..15]).unwrap().into_digital_signature(), Err(MetaAmsProtocolDataUnitError::InvalidLength));
        assert_eq!(MetaAmsProtocolDataUnit::new(&buffer[..18]).unwrap().into_supplementary_data(), Err(MetaAmsProtocolDataUnitError::InvalidLength));
    }
}
