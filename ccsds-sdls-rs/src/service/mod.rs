pub mod security_association_management_service;
pub mod key_management_service;
pub mod monitoring_and_control_service;

use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;

/// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtendedProceduresDataFieldError {
    InvalidLength,
    InsufficientBufferLength,
    InvalidKeyIdentifier,
    InvalidChallenge,
    InvalidChallengeResponse,
    InvalidKeyState,
    InvalidSecurityAssociationContext,
    InvalidValue,
}

/// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
pub(crate) struct DataFieldReader<'a> {
    buffer: &'a [u8],
    position: usize,
}

impl<'a> DataFieldReader<'a> {
    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub(crate) fn new(buffer: &'a [u8]) -> Self {
        Self { buffer, position: 0 }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub(crate) fn take(&mut self, length: usize) -> Result<&'a [u8], ExtendedProceduresDataFieldError> {
        let field_start = self.position;
        let field_end = field_start + length;

        match self.buffer.get(field_start..field_end) {
            Some(field) => {
                self.position = field_end;

                Ok(field)
            },
            None => Err(ExtendedProceduresDataFieldError::InvalidLength),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub(crate) fn take_unsigned(&mut self, length: usize) -> Result<u64, ExtendedProceduresDataFieldError> {
        match self.take(length) {
            Ok(field) => decode_unsigned(field),
            Err(extended_procedures_data_field_error) => Err(extended_procedures_data_field_error),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub(crate) fn take_remaining(&mut self) -> &'a [u8] {
        let field_start = self.position;
        let field_end = self.buffer.len();

        self.position = self.buffer.len();

        &self.buffer[field_start..field_end]
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub(crate) fn remaining_length(&self) -> usize {
        self.buffer.len() - self.position
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub(crate) fn finish(&self) -> Result<(), ExtendedProceduresDataFieldError> {
        if self.position != self.buffer.len() {
            return Err(ExtendedProceduresDataFieldError::InvalidLength);
        }

        Ok(())
    }
}

/// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
pub(crate) struct DataFieldWriter<'a> {
    buffer: &'a mut [u8],
    position: usize,
}

impl<'a> DataFieldWriter<'a> {
    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub(crate) fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer, position: 0 }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub(crate) fn take_mut(&mut self, length: usize) -> Result<&mut [u8], ExtendedProceduresDataFieldError> {
        let field_start = self.position;
        let field_end = field_start + length;

        match self.buffer.get_mut(field_start..field_end) {
            Some(field) => {
                self.position = field_end;

                Ok(field)
            },
            None => Err(ExtendedProceduresDataFieldError::InsufficientBufferLength),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub(crate) fn put(&mut self, octets: &[u8]) -> Result<(), ExtendedProceduresDataFieldError> {
        match self.take_mut(octets.len()) {
            Ok(field) => {
                field.copy_from_slice(octets);

                Ok(())
            },
            Err(extended_procedures_data_field_error) => Err(extended_procedures_data_field_error),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub(crate) fn put_unsigned(&mut self, value: u64, length: usize) -> Result<(), ExtendedProceduresDataFieldError> {
        match self.take_mut(length) {
            Ok(field) => encode_unsigned(value, field),
            Err(extended_procedures_data_field_error) => Err(extended_procedures_data_field_error),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    pub(crate) fn position(&self) -> usize {
        self.position
    }
}

/// CCSDS 355.1-B-1 - 5.3.2.1.2 General
pub(crate) fn decode_unsigned(octets: &[u8]) -> Result<u64, ExtendedProceduresDataFieldError> {
    if octets.len() > core::mem::size_of::<u64>() {
        return Err(ExtendedProceduresDataFieldError::InvalidLength);
    }

    let mut value = 0u64;

    for octet in octets.iter() {
        value = (value << 8) | u64::from(*octet);
    }

    Ok(value)
}

/// CCSDS 355.1-B-1 - 5.3.2.1.2 General
pub(crate) fn encode_unsigned(value: u64, octets: &mut [u8]) -> Result<(), ExtendedProceduresDataFieldError> {
    let value_octets = value.to_be_bytes();

    let unused_length = match value_octets.len().checked_sub(octets.len()) {
        Some(unused_length) => unused_length,
        None => {
            let padding_length = octets.len() - value_octets.len();
            let (padding, value_field) = octets.split_at_mut(padding_length);

            padding.fill(0);
            value_field.copy_from_slice(&value_octets);

            return Ok(());
        },
    };

    let (unused_octets, used_octets) = value_octets.split_at(unused_length);

    if unused_octets.iter().any(|octet| *octet != 0) {
        return Err(ExtendedProceduresDataFieldError::InvalidValue);
    }

    octets.copy_from_slice(used_octets);

    Ok(())
}

/// CCSDS 355.1-B-1 - 5.4.2.2.2.2 Key Activation Command PDU
pub(crate) fn decode_key_identifier<Parameters: SpaceDataLinkSecurityParameters>(octets: &[u8]) -> Result<Parameters::KeyIdentifier, ExtendedProceduresDataFieldError> {
    let key_identifier = match decode_unsigned(octets) {
        Ok(key_identifier) => key_identifier,
        Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
    };

    match Parameters::KeyIdentifier::try_from(key_identifier) {
        Ok(key_identifier) => Ok(key_identifier),
        Err(_) => Err(ExtendedProceduresDataFieldError::InvalidKeyIdentifier),
    }
}

/// CCSDS 355.1-B-1 - 5.4.2.2.2.2 Key Activation Command PDU
pub(crate) fn encode_key_identifier<Parameters: SpaceDataLinkSecurityParameters>(key_identifier: Parameters::KeyIdentifier, octets: &mut [u8]) -> Result<(), ExtendedProceduresDataFieldError> {
    let key_identifier: u64 = key_identifier.into();

    match encode_unsigned(key_identifier, octets) {
        Ok(()) => Ok(()),
        Err(_) => Err(ExtendedProceduresDataFieldError::InvalidKeyIdentifier),
    }
}

#[cfg(test)]
mod test {
    use crate::service::DataFieldReader;
    use crate::service::DataFieldWriter;
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::decode_key_identifier;
    use crate::service::decode_unsigned;
    use crate::service::encode_key_identifier;
    use crate::service::encode_unsigned;
    use crate::service::security_association_management_service::test::TestParameters;

    #[test]
    fn encodes_and_decodes_unsigned_values() {
        let mut octets = [0u8; 3];
        let mut wide_octets = [0xFFu8; 10];

        assert_eq!(encode_unsigned(0x01_0203, &mut octets), Ok(()));
        assert_eq!(octets, [1, 2, 3]);
        assert_eq!(decode_unsigned(&octets), Ok(0x01_0203));
        assert_eq!(encode_unsigned(0x0100_0000, &mut octets), Err(ExtendedProceduresDataFieldError::InvalidValue));
        assert_eq!(encode_unsigned(7, &mut wide_octets), Ok(()));
        assert_eq!(wide_octets, [0, 0, 0, 0, 0, 0, 0, 0, 0, 7]);
        assert_eq!(decode_unsigned(&wide_octets), Err(ExtendedProceduresDataFieldError::InvalidLength));
    }

    #[test]
    fn encodes_and_decodes_key_identifiers() {
        let mut octets = [0u8; 2];
        let mut short_octets = [0u8; 1];

        assert_eq!(encode_key_identifier::<TestParameters>(0x1234, &mut octets), Ok(()));
        assert_eq!(decode_key_identifier::<TestParameters>(&octets), Ok(0x1234));
        assert_eq!(encode_key_identifier::<TestParameters>(0x1234, &mut short_octets), Err(ExtendedProceduresDataFieldError::InvalidKeyIdentifier));
        assert_eq!(decode_key_identifier::<TestParameters>(&[1, 0, 0]), Err(ExtendedProceduresDataFieldError::InvalidKeyIdentifier));
    }

    #[test]
    fn reads_and_writes_fields() {
        let mut buffer = [0u8; 4];
        let mut data_field_writer = DataFieldWriter::new(&mut buffer);

        assert_eq!(data_field_writer.put(&[1]), Ok(()));
        assert_eq!(data_field_writer.put_unsigned(0x0203, 2), Ok(()));
        assert_eq!(data_field_writer.put(&[4, 5]), Err(ExtendedProceduresDataFieldError::InsufficientBufferLength));
        assert_eq!(data_field_writer.position(), 3);

        let mut data_field_reader = DataFieldReader::new(&buffer);

        assert_eq!(data_field_reader.take(1), Ok(&[1u8][..]));
        assert_eq!(data_field_reader.take_unsigned(2), Ok(0x0203));
        assert_eq!(data_field_reader.finish(), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(data_field_reader.remaining_length(), 1);
        assert_eq!(data_field_reader.take(2), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(data_field_reader.take_remaining(), &[0]);
        assert_eq!(data_field_reader.finish(), Ok(()));
    }
}
