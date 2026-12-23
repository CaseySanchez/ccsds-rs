pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NONCE_LENGTH;

/// CCSDS 735.1-B-1 - 5.1.4.1 General
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DigitalSignature<'a> {
    buffer: &'a [u8],
}

impl<'a> DigitalSignature<'a> {
    /// CCSDS 735.1-B-1 - 5.1.4.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, SupplementaryDataError> {
        if buffer.len() < NONCE_LENGTH {
            return Err(SupplementaryDataError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 735.1-B-1 - 5.1.4.1 General
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.4.1 General
    pub fn validate(&self) -> Result<(), SupplementaryDataError> {
        if !self.nonce().is_ascii() {
            return Err(SupplementaryDataError::InvalidCharacter);
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.1.4.1 General
    pub fn nonce(&self) -> &'a [u8] {
        let nonce_start = 0;
        let nonce_end = NONCE_LENGTH;

        &self.buffer[nonce_start..nonce_end]
    }

    /// CCSDS 735.1-B-1 - 5.1.4.1 General
    pub fn encrypted_string(&self) -> &'a [u8] {
        let encrypted_string_start = NONCE_LENGTH;
        let encrypted_string_end = self.buffer.len();

        &self.buffer[encrypted_string_start..encrypted_string_end]
    }

    /// CCSDS 735.1-B-1 - 5.1.4.1 General
    pub fn encode(nonce: &[u8; NONCE_LENGTH], encrypted_string: &[u8], buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
        if !nonce.is_ascii() {
            return Err(SupplementaryDataError::InvalidCharacter);
        }

        let nonce_start = 0;
        let nonce_end = nonce_start + NONCE_LENGTH;
        let encrypted_string_start = nonce_end;
        let encrypted_string_end = encrypted_string_start + encrypted_string.len();

        match buffer.get_mut(nonce_start..encrypted_string_end) {
            Some(field) => {
                field[nonce_start..nonce_end].copy_from_slice(nonce);
                field[encrypted_string_start..encrypted_string_end].copy_from_slice(encrypted_string);
            },
            None => return Err(SupplementaryDataError::InvalidLength),
        }

        Ok(encrypted_string_end)
    }

    /// CCSDS 735.1-B-1 - 5.1.4.1 General
    pub fn into_nonce(self) -> &'a [u8] {
        let nonce_start = 0;
        let nonce_end = NONCE_LENGTH;

        &self.buffer[nonce_start..nonce_end]
    }

    /// CCSDS 735.1-B-1 - 5.1.4.1 General
    pub fn into_encrypted_string(self) -> &'a [u8] {
        let encrypted_string_start = NONCE_LENGTH;
        let encrypted_string_end = self.buffer.len();

        &self.buffer[encrypted_string_start..encrypted_string_end]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NONCE_LENGTH;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::digital_signature::DigitalSignature;

    #[test]
    fn encodes_and_reads_digital_signature() {
        let mut buffer = [0u8; 7];
        let length = DigitalSignature::encode(b"abcd", &[1, 2, 3], &mut buffer).unwrap();
        let digital_signature = DigitalSignature::new(&buffer[..length]).unwrap();

        assert_eq!(digital_signature.nonce(), b"abcd");
        assert_eq!(digital_signature.encrypted_string(), &[1, 2, 3]);
        assert_eq!(digital_signature.validate(), Ok(()));
    }

    #[test]
    fn rejects_invalid_digital_signatures() {
        assert_eq!(DigitalSignature::new(&[0u8; 3]).err(), Some(SupplementaryDataError::InvalidLength));
        assert_eq!(DigitalSignature::new(&[0x80, 0, 0, 0]).unwrap().validate(), Err(SupplementaryDataError::InvalidCharacter));
        assert_eq!(DigitalSignature::encode(&[0x80, 0, 0, 0], &[], &mut [0u8; 4]), Err(SupplementaryDataError::InvalidCharacter));
        assert_eq!(DigitalSignature::encode(b"abcd", &[1], &mut [0u8; 4]), Err(SupplementaryDataError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let buffer = [b'a'; NONCE_LENGTH];

        assert_eq!(DigitalSignature::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_digital_signature() {
        let buffer = *b"abcd\x01\x02\x03";
        let nonce = DigitalSignature::new(&buffer).unwrap().into_nonce();
        let encrypted_string = DigitalSignature::new(&buffer).unwrap().into_encrypted_string();

        assert_eq!(nonce, b"abcd");
        assert_eq!(encrypted_string, &[1, 2, 3]);
    }
}
