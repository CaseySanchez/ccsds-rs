pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::MetaAmsProtocolDataUnitError;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitHeader;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::meta_ams_protocol_data_unit_header_mut::MetaAmsProtocolDataUnitHeaderMut;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::CHECKSUM_LENGTH;

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
pub struct MetaAmsProtocolDataUnitMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> MetaAmsProtocolDataUnitMut<'a> {
    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, MetaAmsProtocolDataUnitError> {
        match MetaAmsProtocolDataUnitHeader::length(buffer) {
            Ok(meta_ams_protocol_data_unit_header_length) if meta_ams_protocol_data_unit_header_length <= buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(MetaAmsProtocolDataUnitError::InvalidLength),
            Err(meta_ams_protocol_data_unit_header_error) => Err(MetaAmsProtocolDataUnitError::MetaAmsProtocolDataUnitHeaderError(meta_ams_protocol_data_unit_header_error)),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn validate(&self) -> Result<(), MetaAmsProtocolDataUnitError> {
        let meta_ams_protocol_data_unit_header = match self.meta_ams_protocol_data_unit_header() {
            Ok(meta_ams_protocol_data_unit_header) => meta_ams_protocol_data_unit_header,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

        if let Err(meta_ams_protocol_data_unit_header_error) = meta_ams_protocol_data_unit_header.validate() {
            return Err(MetaAmsProtocolDataUnitError::MetaAmsProtocolDataUnitHeaderError(meta_ams_protocol_data_unit_header_error));
        }

        let mut meta_ams_protocol_data_unit_length = match self.supplementary_data_end() {
            Ok(supplementary_data_end) => supplementary_data_end,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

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
    pub fn meta_ams_protocol_data_unit_header(&self) -> Result<MetaAmsProtocolDataUnitHeader<'_>, MetaAmsProtocolDataUnitError> {
        let meta_ams_protocol_data_unit_header_end = match MetaAmsProtocolDataUnitHeader::length(self.buffer) {
            Ok(meta_ams_protocol_data_unit_header_end) => meta_ams_protocol_data_unit_header_end,
            Err(meta_ams_protocol_data_unit_header_error) => return Err(MetaAmsProtocolDataUnitError::MetaAmsProtocolDataUnitHeaderError(meta_ams_protocol_data_unit_header_error)),
        };

        let meta_ams_protocol_data_unit_header_start = 0;

        match MetaAmsProtocolDataUnitHeader::new(&self.buffer[meta_ams_protocol_data_unit_header_start..meta_ams_protocol_data_unit_header_end]) {
            Ok(meta_ams_protocol_data_unit_header) => Ok(meta_ams_protocol_data_unit_header),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.4 Meta-AMS Digital Signatures
    pub fn digital_signature(&self) -> Result<&[u8], MetaAmsProtocolDataUnitError> {
        let (digital_signature_start, digital_signature_end) = match self.digital_signature_bounds() {
            Ok(digital_signature_bounds) => digital_signature_bounds,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

        match self.buffer.get(digital_signature_start..digital_signature_end) {
            Some(digital_signature) => Ok(digital_signature),
            None => Err(MetaAmsProtocolDataUnitError::InvalidLength),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5 Meta-AMS Supplementary Data Values
    pub fn supplementary_data(&self) -> Result<&[u8], MetaAmsProtocolDataUnitError> {
        let (_, supplementary_data_start) = match self.digital_signature_bounds() {
            Ok(digital_signature_bounds) => digital_signature_bounds,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

        let supplementary_data_end = match self.supplementary_data_end() {
            Ok(supplementary_data_end) => supplementary_data_end,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

        match self.buffer.get(supplementary_data_start..supplementary_data_end) {
            Some(supplementary_data) => Ok(supplementary_data),
            None => Err(MetaAmsProtocolDataUnitError::InvalidLength),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn meta_ams_protocol_data_unit_header_mut(&mut self) -> Result<MetaAmsProtocolDataUnitHeaderMut<'_>, MetaAmsProtocolDataUnitError> {
        let meta_ams_protocol_data_unit_header_end = match MetaAmsProtocolDataUnitHeader::length(self.buffer) {
            Ok(meta_ams_protocol_data_unit_header_end) => meta_ams_protocol_data_unit_header_end,
            Err(meta_ams_protocol_data_unit_header_error) => return Err(MetaAmsProtocolDataUnitError::MetaAmsProtocolDataUnitHeaderError(meta_ams_protocol_data_unit_header_error)),
        };

        let meta_ams_protocol_data_unit_header_start = 0;

        match MetaAmsProtocolDataUnitHeaderMut::new(&mut self.buffer[meta_ams_protocol_data_unit_header_start..meta_ams_protocol_data_unit_header_end]) {
            Ok(meta_ams_protocol_data_unit_header) => Ok(meta_ams_protocol_data_unit_header),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn digital_signature_mut(&mut self) -> Result<&mut [u8], MetaAmsProtocolDataUnitError> {
        let (digital_signature_start, digital_signature_end) = match self.digital_signature_bounds() {
            Ok(digital_signature_bounds) => digital_signature_bounds,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

        match self.buffer.get_mut(digital_signature_start..digital_signature_end) {
            Some(digital_signature) => Ok(digital_signature),
            None => Err(MetaAmsProtocolDataUnitError::InvalidLength),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn supplementary_data_mut(&mut self) -> Result<&mut [u8], MetaAmsProtocolDataUnitError> {
        let (_, supplementary_data_start) = match self.digital_signature_bounds() {
            Ok(digital_signature_bounds) => digital_signature_bounds,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

        let supplementary_data_end = match self.supplementary_data_end() {
            Ok(supplementary_data_end) => supplementary_data_end,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

        match self.buffer.get_mut(supplementary_data_start..supplementary_data_end) {
            Some(supplementary_data) => Ok(supplementary_data),
            None => Err(MetaAmsProtocolDataUnitError::InvalidLength),
        }
    }

    fn digital_signature_bounds(&self) -> Result<(usize, usize), MetaAmsProtocolDataUnitError> {
        let meta_ams_protocol_data_unit_header = match self.meta_ams_protocol_data_unit_header() {
            Ok(meta_ams_protocol_data_unit_header) => meta_ams_protocol_data_unit_header,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

        let digital_signature_start = meta_ams_protocol_data_unit_header.buffer().len();
        let digital_signature_end = digital_signature_start + usize::from(meta_ams_protocol_data_unit_header.length_of_digital_signature());

        Ok((digital_signature_start, digital_signature_end))
    }

    fn supplementary_data_end(&self) -> Result<usize, MetaAmsProtocolDataUnitError> {
        let meta_ams_protocol_data_unit_header = match self.meta_ams_protocol_data_unit_header() {
            Ok(meta_ams_protocol_data_unit_header) => meta_ams_protocol_data_unit_header,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

        Ok(meta_ams_protocol_data_unit_header.buffer().len() + usize::from(meta_ams_protocol_data_unit_header.length_of_digital_signature()) + usize::from(meta_ams_protocol_data_unit_header.length_of_supplementary_data()))
    }

    fn checksum_flag(&self) -> bool {
        match self.meta_ams_protocol_data_unit_header() {
            Ok(meta_ams_protocol_data_unit_header) => meta_ams_protocol_data_unit_header.checksum_flag(),
            Err(_) => false,
        }
    }

    /// CCSDS 735.1-B-1 - 4.1 General
    pub fn checksum(&self) -> Result<Option<u16>, MetaAmsProtocolDataUnitError> {
        if !self.checksum_flag() {
            return Ok(None);
        }

        let non_checksum_end = match self.supplementary_data_end() {
            Ok(supplementary_data_end) => supplementary_data_end,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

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
        let non_checksum_end = match self.supplementary_data_end() {
            Ok(supplementary_data_end) => supplementary_data_end,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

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

    /// CCSDS 735.1-B-1 - 4.1 General
    pub fn set_checksum(&mut self, checksum: u16) -> Result<(), MetaAmsProtocolDataUnitError> {
        let non_checksum_end = match self.supplementary_data_end() {
            Ok(supplementary_data_end) => supplementary_data_end,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

        let checksum_start = non_checksum_end;
        let checksum_end = checksum_start + CHECKSUM_LENGTH;

        let checksum_field = match self.buffer.get_mut(checksum_start..checksum_end) {
            Some(checksum_field) => checksum_field,
            None => return Err(MetaAmsProtocolDataUnitError::InvalidLength),
        };

        checksum_field[0] = (checksum >> 8) as u8;
        checksum_field[1] = checksum as u8;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn into_meta_ams_protocol_data_unit_header_mut(self) -> Result<MetaAmsProtocolDataUnitHeaderMut<'a>, MetaAmsProtocolDataUnitError> {
        let buffer = self.buffer;

        let meta_ams_protocol_data_unit_header_end = match MetaAmsProtocolDataUnitHeader::length(buffer) {
            Ok(meta_ams_protocol_data_unit_header_end) => meta_ams_protocol_data_unit_header_end,
            Err(meta_ams_protocol_data_unit_header_error) => return Err(MetaAmsProtocolDataUnitError::MetaAmsProtocolDataUnitHeaderError(meta_ams_protocol_data_unit_header_error)),
        };

        let meta_ams_protocol_data_unit_header_start = 0;

        match MetaAmsProtocolDataUnitHeaderMut::new(&mut buffer[meta_ams_protocol_data_unit_header_start..meta_ams_protocol_data_unit_header_end]) {
            Ok(meta_ams_protocol_data_unit_header) => Ok(meta_ams_protocol_data_unit_header),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn into_digital_signature_mut(self) -> Result<&'a mut [u8], MetaAmsProtocolDataUnitError> {
        let (digital_signature_start, digital_signature_end) = match self.digital_signature_bounds() {
            Ok(digital_signature_bounds) => digital_signature_bounds,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

        let buffer = self.buffer;

        match buffer.get_mut(digital_signature_start..digital_signature_end) {
            Some(digital_signature) => Ok(digital_signature),
            None => Err(MetaAmsProtocolDataUnitError::InvalidLength),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn into_supplementary_data_mut(self) -> Result<&'a mut [u8], MetaAmsProtocolDataUnitError> {
        let (_, supplementary_data_start) = match self.digital_signature_bounds() {
            Ok(digital_signature_bounds) => digital_signature_bounds,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

        let supplementary_data_end = match self.supplementary_data_end() {
            Ok(supplementary_data_end) => supplementary_data_end,
            Err(meta_ams_protocol_data_unit_error) => return Err(meta_ams_protocol_data_unit_error),
        };

        let buffer = self.buffer;

        match buffer.get_mut(supplementary_data_start..supplementary_data_end) {
            Some(supplementary_data) => Ok(supplementary_data),
            None => Err(MetaAmsProtocolDataUnitError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::MetaAmsProtocolDataUnitError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_mut::MetaAmsProtocolDataUnitMut;

    #[test]
    fn writes_header_digital_signature_supplementary_data_and_checksum() {
        let mut buffer = [0u8; 20];

        buffer[12] = 0b0001_0000;

        let mut meta_ams_protocol_data_unit_mut = MetaAmsProtocolDataUnitMut::new(&mut buffer).unwrap();
        let mut meta_ams_protocol_data_unit_header_mut = meta_ams_protocol_data_unit_mut.meta_ams_protocol_data_unit_header_mut().unwrap();

        meta_ams_protocol_data_unit_header_mut.set_checksum_flag(true);
        meta_ams_protocol_data_unit_header_mut.set_meta_ams_protocol_data_unit_type(MetaAmsProtocolDataUnitType::Heartbeat).unwrap();
        meta_ams_protocol_data_unit_header_mut.set_length_of_digital_signature(1);
        meta_ams_protocol_data_unit_header_mut.set_length_of_supplementary_data(3);
        meta_ams_protocol_data_unit_mut.digital_signature_mut().unwrap().copy_from_slice(&[0xD1]);
        meta_ams_protocol_data_unit_mut.supplementary_data_mut().unwrap().copy_from_slice(&[1, 2, 3]);

        let computed_checksum = meta_ams_protocol_data_unit_mut.computed_checksum().unwrap();

        assert_eq!(meta_ams_protocol_data_unit_mut.set_checksum(computed_checksum), Ok(()));
        assert_eq!(meta_ams_protocol_data_unit_mut.validate(), Ok(()));
    }

    #[test]
    fn rejects_fields_beyond_buffer() {
        let mut buffer = [0u8; 14];

        buffer[12] = 0b0001_0000;

        let mut meta_ams_protocol_data_unit_mut = MetaAmsProtocolDataUnitMut::new(&mut buffer).unwrap();

        meta_ams_protocol_data_unit_mut.meta_ams_protocol_data_unit_header_mut().unwrap().set_length_of_digital_signature(1);

        assert_eq!(meta_ams_protocol_data_unit_mut.digital_signature_mut().err(), Some(MetaAmsProtocolDataUnitError::InvalidLength));
        assert_eq!(meta_ams_protocol_data_unit_mut.set_checksum(0), Err(MetaAmsProtocolDataUnitError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let mut buffer = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0b0001_1101, 0, 0, 0, 0, 0];
        let expected = buffer;
        let mut meta_ams_protocol_data_unit_mut = MetaAmsProtocolDataUnitMut::new(&mut buffer).unwrap();

        assert_eq!(meta_ams_protocol_data_unit_mut.buffer(), &expected[..]);

        meta_ams_protocol_data_unit_mut.buffer_mut()[0] = 0xFF;

        assert_eq!(meta_ams_protocol_data_unit_mut.buffer()[0], 0xFF);
    }

    #[test]
    fn into_subfields_outlive_meta_ams_protocol_data_unit_mut() {
        let mut buffer = [0u8; 18];

        buffer[12] = 0b0001_0000;

        let mut meta_ams_protocol_data_unit_header_mut = MetaAmsProtocolDataUnitMut::new(&mut buffer).unwrap().into_meta_ams_protocol_data_unit_header_mut().unwrap();

        meta_ams_protocol_data_unit_header_mut.set_length_of_digital_signature(1);
        meta_ams_protocol_data_unit_header_mut.set_length_of_supplementary_data(3);

        let digital_signature = MetaAmsProtocolDataUnitMut::new(&mut buffer).unwrap().into_digital_signature_mut().unwrap();

        digital_signature.copy_from_slice(&[0xD1]);

        let supplementary_data = MetaAmsProtocolDataUnitMut::new(&mut buffer).unwrap().into_supplementary_data_mut().unwrap();

        supplementary_data.copy_from_slice(&[1, 2, 3]);

        assert_eq!(buffer, [0, 0, 0, 0, 0, 1, 0, 3, 0, 0, 0, 0, 0b0001_0000, 0, 0xD1, 1, 2, 3]);

        let mut short_buffer = [0u8; 14];

        short_buffer[12] = 0b0001_0000;

        MetaAmsProtocolDataUnitMut::new(&mut short_buffer).unwrap().into_meta_ams_protocol_data_unit_header_mut().unwrap().set_length_of_digital_signature(1);

        assert_eq!(MetaAmsProtocolDataUnitMut::new(&mut short_buffer).unwrap().into_digital_signature_mut().err(), Some(MetaAmsProtocolDataUnitError::InvalidLength));
        assert_eq!(MetaAmsProtocolDataUnitMut::new(&mut short_buffer).unwrap().into_supplementary_data_mut().err(), Some(MetaAmsProtocolDataUnitError::InvalidLength));
    }
}
