use crate::service::DataFieldReader;
use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::security_association_management_service::decode_security_parameter_index;
use crate::service::security_association_management_service::encode_security_parameter_index;

/// CCSDS 355.1-B-1 - 5.5.1.6.2.2 Create SA PDU
pub const SECURITY_ASSOCIATION_PARAMETERS_LENGTH: usize = 3;

/// CCSDS 355.1-B-1 - 5.5.1.6.2.2 Create SA PDU
pub const SECURITY_HEADER_INITIALIZATION_VECTOR_FIELD_LENGTH_MAXIMUM: u8 = 0b11_1111;

/// CCSDS 355.1-B-1 - 5.5.1.6.2.2 Create SA PDU
pub const SECURITY_HEADER_SEQUENCE_NUMBER_FIELD_LENGTH_MAXIMUM: u8 = 0b11_1111;

/// CCSDS 355.1-B-1 - 5.5.1.6.2.2 Create SA PDU
pub const SECURITY_HEADER_PAD_LENGTH_FIELD_LENGTH_MAXIMUM: u8 = 0b11;

/// CCSDS 355.1-B-1 - 5.5.1.6.2.2 Create SA PDU
pub const LENGTH_FIELD_LENGTH: usize = 1;

/// CCSDS 355.1-B-1 - 5.5.1.6.2.2 Create SA PDU
pub const AUTHENTICATION_BIT_MASK_LENGTH_FIELD_LENGTH: usize = 2;

/// CCSDS 355.1-B-1 - 5.5.1.6.2 Create SA PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreateSecurityAssociation<'a> {
    pub security_parameter_index: u16,
    pub encryption_service_type: bool,
    pub authentication_service_type: bool,
    pub security_header_initialization_vector_field_length: u8,
    pub security_header_sequence_number_field_length: u8,
    pub security_header_pad_length_field_length: u8,
    pub security_trailer_message_authentication_code_field_length: u8,
    pub encryption_cipher_suite: &'a [u8],
    pub initialization_vector: &'a [u8],
    pub authentication_cipher_suite: &'a [u8],
    pub authentication_bit_mask: &'a [u8],
    pub anti_replay_sequence_number: &'a [u8],
    pub anti_replay_sequence_number_window: &'a [u8],
}

impl<'a> CreateSecurityAssociation<'a> {
    /// CCSDS 355.1-B-1 - 5.5.1.6.2.2 Create SA PDU
    pub fn decode(data_field: &'a [u8]) -> Result<Self, ExtendedProceduresDataFieldError> {
        let mut data_field_reader = DataFieldReader::new(data_field);

        let security_parameter_index = match decode_security_parameter_index(&mut data_field_reader) {
            Ok(security_parameter_index) => security_parameter_index,
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        let security_association_parameters = match data_field_reader.take(SECURITY_ASSOCIATION_PARAMETERS_LENGTH) {
            Ok(security_association_parameters) => security_association_parameters,
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        let mut encryption_service_type = 0u8;
        let mut authentication_service_type = 0u8;
        let mut security_header_initialization_vector_field_length = 0u8;
        let mut security_header_sequence_number_field_length = 0u8;
        let mut security_header_pad_length_field_length = 0u8;
        let mut security_trailer_message_authentication_code_field_length = 0u8;

        encryption_service_type |= security_association_parameters[0] & 0b1000_0000;
        authentication_service_type |= security_association_parameters[0] & 0b0100_0000;
        security_header_initialization_vector_field_length |= security_association_parameters[0] & 0b0011_1111;
        security_header_sequence_number_field_length |= (security_association_parameters[1] & 0b1111_1100) >> 2;
        security_header_pad_length_field_length |= security_association_parameters[1] & 0b0000_0011;
        security_trailer_message_authentication_code_field_length |= security_association_parameters[2];

        let mut values: [&[u8]; 6] = [&[]; 6];

        for (index, value) in values.iter_mut().enumerate() {
            let length_field_length = if index == 3 { AUTHENTICATION_BIT_MASK_LENGTH_FIELD_LENGTH } else { LENGTH_FIELD_LENGTH };

            let length = match data_field_reader.take_unsigned(length_field_length) {
                Ok(length) => length,
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            };

            let length = match usize::try_from(length) {
                Ok(length) => length,
                Err(_) => return Err(ExtendedProceduresDataFieldError::InvalidLength),
            };

            *value = match data_field_reader.take(length) {
                Ok(field) => field,
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            };
        }

        if let Err(extended_procedures_data_field_error) = data_field_reader.finish() {
            return Err(extended_procedures_data_field_error);
        }

        let [encryption_cipher_suite, initialization_vector, authentication_cipher_suite, authentication_bit_mask, anti_replay_sequence_number, anti_replay_sequence_number_window] = values;

        Ok(Self {
            security_parameter_index,
            encryption_service_type: encryption_service_type != 0,
            authentication_service_type: authentication_service_type != 0,
            security_header_initialization_vector_field_length,
            security_header_sequence_number_field_length,
            security_header_pad_length_field_length,
            security_trailer_message_authentication_code_field_length,
            encryption_cipher_suite,
            initialization_vector,
            authentication_cipher_suite,
            authentication_bit_mask,
            anti_replay_sequence_number,
            anti_replay_sequence_number_window,
        })
    }

    /// CCSDS 355.1-B-1 - 5.5.1.6.2.2 Create SA PDU
    pub fn encode(&self, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        if self.security_header_initialization_vector_field_length > SECURITY_HEADER_INITIALIZATION_VECTOR_FIELD_LENGTH_MAXIMUM || self.security_header_sequence_number_field_length > SECURITY_HEADER_SEQUENCE_NUMBER_FIELD_LENGTH_MAXIMUM || self.security_header_pad_length_field_length > SECURITY_HEADER_PAD_LENGTH_FIELD_LENGTH_MAXIMUM {
            return Err(ExtendedProceduresDataFieldError::InvalidValue);
        }

        let mut data_field_writer = DataFieldWriter::new(data_field);

        if let Err(extended_procedures_data_field_error) = encode_security_parameter_index(self.security_parameter_index, &mut data_field_writer) {
            return Err(extended_procedures_data_field_error);
        }

        let encryption_service_type = u8::from(self.encryption_service_type);
        let authentication_service_type = u8::from(self.authentication_service_type);
        let security_association_parameters = [
            (encryption_service_type << 7) | (authentication_service_type << 6) | self.security_header_initialization_vector_field_length,
            (self.security_header_sequence_number_field_length << 2) | self.security_header_pad_length_field_length,
            self.security_trailer_message_authentication_code_field_length,
        ];

        if let Err(extended_procedures_data_field_error) = data_field_writer.put(&security_association_parameters) {
            return Err(extended_procedures_data_field_error);
        }

        let values = [self.encryption_cipher_suite, self.initialization_vector, self.authentication_cipher_suite, self.authentication_bit_mask, self.anti_replay_sequence_number, self.anti_replay_sequence_number_window];

        for (index, value) in values.iter().enumerate() {
            let length_field_length = if index == 3 { AUTHENTICATION_BIT_MASK_LENGTH_FIELD_LENGTH } else { LENGTH_FIELD_LENGTH };
            let length = value.len() as u64;

            if let Err(extended_procedures_data_field_error) = data_field_writer.put_unsigned(length, length_field_length) {
                return Err(extended_procedures_data_field_error);
            }

            if let Err(extended_procedures_data_field_error) = data_field_writer.put(value) {
                return Err(extended_procedures_data_field_error);
            }
        }

        Ok(data_field_writer.position())
    }
}

#[cfg(test)]
pub(crate) mod test {
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::security_association_management_service::create_security_association::CreateSecurityAssociation;

    pub(crate) const CREATE_SECURITY_ASSOCIATION: CreateSecurityAssociation<'static> = CreateSecurityAssociation {
        security_parameter_index: 9,
        encryption_service_type: false,
        authentication_service_type: true,
        security_header_initialization_vector_field_length: 2,
        security_header_sequence_number_field_length: 4,
        security_header_pad_length_field_length: 1,
        security_trailer_message_authentication_code_field_length: 8,
        encryption_cipher_suite: &[],
        initialization_vector: &[1, 2],
        authentication_cipher_suite: &[0xA1],
        authentication_bit_mask: &[0xFF; 64],
        anti_replay_sequence_number: &[0, 0, 0, 5],
        anti_replay_sequence_number_window: &[4],
    };

    #[test]
    fn encodes_and_decodes_create_security_association() {
        let mut data_field = [0u8; 96];

        match CREATE_SECURITY_ASSOCIATION.encode(&mut data_field) {
            Ok(length) => {
                assert_eq!(length, 2 + 3 + 1 + 1 + 2 + 1 + 1 + 2 + 64 + 1 + 4 + 1 + 1);
                assert_eq!(data_field[..5], [0, 9, 0b0100_0010, 0b0001_0001, 8]);
                assert_eq!(CreateSecurityAssociation::decode(&data_field[..length]), Ok(CREATE_SECURITY_ASSOCIATION));
                assert_eq!(CreateSecurityAssociation::decode(&data_field[..length - 1]).err(), Some(ExtendedProceduresDataFieldError::InvalidLength));
            },
            Err(extended_procedures_data_field_error) => panic!("invalid create security association: {:?}", extended_procedures_data_field_error),
        }
    }

    #[test]
    fn rejects_invalid_values() {
        let mut create_security_association = CREATE_SECURITY_ASSOCIATION;

        create_security_association.security_header_pad_length_field_length = 4;

        assert_eq!(create_security_association.encode(&mut [0u8; 96]), Err(ExtendedProceduresDataFieldError::InvalidValue));
        assert_eq!(CREATE_SECURITY_ASSOCIATION.encode(&mut [0u8; 16]), Err(ExtendedProceduresDataFieldError::InsufficientBufferLength));
    }
}
