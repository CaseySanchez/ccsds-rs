use crate::function::managed_parameters::ManagedParameters;
use crate::service::DataFieldReader;
use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::decode_key_identifier;
use crate::service::encode_key_identifier;
use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;

/// CCSDS 355.1-B-1 - 5.4.2.5.2 Key Verification Command PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyVerificationCommand<'a, Parameters: SpaceDataLinkSecurityParameters> {
    pub key_identifiers: &'a [Parameters::KeyIdentifier],
    pub challenges: &'a [Parameters::Challenge],
}

impl<'a, Parameters: SpaceDataLinkSecurityParameters> KeyVerificationCommand<'a, Parameters> {
    /// CCSDS 355.1-B-1 - 5.4.2.5.2 Key Verification Command PDU
    pub fn decode(data_field: &[u8], managed_parameters: &ManagedParameters, key_identifiers: &'a mut [Parameters::KeyIdentifier], challenges: &'a mut [Parameters::Challenge]) -> Result<Self, ExtendedProceduresDataFieldError> {
        match decode_pairs::<Parameters, Parameters::Challenge>(data_field, managed_parameters.key_identifier_length, managed_parameters.challenge_length, key_identifiers, challenges, ExtendedProceduresDataFieldError::InvalidChallenge) {
            Ok((key_identifiers, challenges)) => Ok(Self { key_identifiers, challenges }),
            Err(extended_procedures_data_field_error) => Err(extended_procedures_data_field_error),
        }
    }

    /// CCSDS 355.1-B-1 - 5.4.2.5.2 Key Verification Command PDU
    pub fn encode(&self, managed_parameters: &ManagedParameters, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        encode_pairs::<Parameters, Parameters::Challenge>(self.key_identifiers, self.challenges, managed_parameters.key_identifier_length, managed_parameters.challenge_length, data_field, ExtendedProceduresDataFieldError::InvalidChallenge)
    }
}

/// CCSDS 355.1-B-1 - 5.4.2.5.3 Key Verification Reply PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyVerificationReply<'a, Parameters: SpaceDataLinkSecurityParameters> {
    pub key_identifiers: &'a [Parameters::KeyIdentifier],
    pub challenge_responses: &'a [Parameters::ChallengeResponse],
}

impl<'a, Parameters: SpaceDataLinkSecurityParameters> KeyVerificationReply<'a, Parameters> {
    /// CCSDS 355.1-B-1 - 5.4.2.5.3 Key Verification Reply PDU
    pub fn decode(data_field: &[u8], managed_parameters: &ManagedParameters, key_identifiers: &'a mut [Parameters::KeyIdentifier], challenge_responses: &'a mut [Parameters::ChallengeResponse]) -> Result<Self, ExtendedProceduresDataFieldError> {
        match decode_pairs::<Parameters, Parameters::ChallengeResponse>(data_field, managed_parameters.key_identifier_length, managed_parameters.challenge_response_length, key_identifiers, challenge_responses, ExtendedProceduresDataFieldError::InvalidChallengeResponse) {
            Ok((key_identifiers, challenge_responses)) => Ok(Self { key_identifiers, challenge_responses }),
            Err(extended_procedures_data_field_error) => Err(extended_procedures_data_field_error),
        }
    }

    /// CCSDS 355.1-B-1 - 5.4.2.5.3 Key Verification Reply PDU
    pub fn encode(&self, managed_parameters: &ManagedParameters, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        encode_pairs::<Parameters, Parameters::ChallengeResponse>(self.key_identifiers, self.challenge_responses, managed_parameters.key_identifier_length, managed_parameters.challenge_response_length, data_field, ExtendedProceduresDataFieldError::InvalidChallengeResponse)
    }
}

/// CCSDS 355.1-B-1 - 5.4.2.5.2 Key Verification Command PDU
fn decode_pairs<'a, Parameters: SpaceDataLinkSecurityParameters, Value: for<'v> TryFrom<&'v [u8]>>(data_field: &[u8], key_identifier_length: usize, value_length: usize, key_identifiers: &'a mut [Parameters::KeyIdentifier], values: &'a mut [Value], value_error: ExtendedProceduresDataFieldError) -> Result<(&'a [Parameters::KeyIdentifier], &'a [Value]), ExtendedProceduresDataFieldError> {
    let pair_length = key_identifier_length + value_length;

    if data_field.is_empty() || !data_field.len().is_multiple_of(pair_length) {
        return Err(ExtendedProceduresDataFieldError::InvalidLength);
    }

    let number_of_pairs = data_field.len() / pair_length;

    let (key_identifiers, values) = match (key_identifiers.get_mut(..number_of_pairs), values.get_mut(..number_of_pairs)) {
        (Some(key_identifiers), Some(values)) => (key_identifiers, values),
        _ => return Err(ExtendedProceduresDataFieldError::InsufficientBufferLength),
    };

    let mut data_field_reader = DataFieldReader::new(data_field);

    for (key_identifier, value) in key_identifiers.iter_mut().zip(values.iter_mut()) {
        *key_identifier = match data_field_reader.take(key_identifier_length) {
            Ok(field) => match decode_key_identifier::<Parameters>(field) {
                Ok(decoded_key_identifier) => decoded_key_identifier,
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            },
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        *value = match data_field_reader.take(value_length) {
            Ok(field) => match Value::try_from(field) {
                Ok(decoded_value) => decoded_value,
                Err(_) => return Err(value_error),
            },
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };
    }

    Ok((key_identifiers, values))
}

/// CCSDS 355.1-B-1 - 5.4.2.5.2 Key Verification Command PDU
fn encode_pairs<Parameters: SpaceDataLinkSecurityParameters, Value: AsRef<[u8]>>(key_identifiers: &[Parameters::KeyIdentifier], values: &[Value], key_identifier_length: usize, value_length: usize, data_field: &mut [u8], value_error: ExtendedProceduresDataFieldError) -> Result<usize, ExtendedProceduresDataFieldError> {
    if key_identifiers.is_empty() || key_identifiers.len() != values.len() {
        return Err(ExtendedProceduresDataFieldError::InvalidLength);
    }

    let mut data_field_writer = DataFieldWriter::new(data_field);

    for (key_identifier, value) in key_identifiers.iter().zip(values.iter()) {
        match data_field_writer.take_mut(key_identifier_length) {
            Ok(field) => {
                if let Err(extended_procedures_data_field_error) = encode_key_identifier::<Parameters>(*key_identifier, field) {
                    return Err(extended_procedures_data_field_error);
                }
            },
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        }

        if value.as_ref().len() != value_length {
            return Err(value_error);
        }

        if let Err(extended_procedures_data_field_error) = data_field_writer.put(value.as_ref()) {
            return Err(extended_procedures_data_field_error);
        }
    }

    Ok(data_field_writer.position())
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::test::managed_parameters;
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::key_management_service::key_verification::KeyVerificationCommand;
    use crate::service::key_management_service::key_verification::KeyVerificationReply;
    use crate::service::security_association_management_service::test::TestParameters;

    #[test]
    fn encodes_and_decodes_key_verification_command() {
        let managed_parameters = managed_parameters();
        let mut data_field = [0u8; 12];
        let mut key_identifiers = [0u16; 2];
        let mut challenges = [[0u8; 4]; 2];
        let key_verification_command = KeyVerificationCommand::<TestParameters> { key_identifiers: &[1, 2], challenges: &[[1, 2, 3, 4], [5, 6, 7, 8]] };

        assert_eq!(key_verification_command.encode(&managed_parameters, &mut data_field), Ok(12));
        assert_eq!(data_field, [0, 1, 1, 2, 3, 4, 0, 2, 5, 6, 7, 8]);
        assert_eq!(KeyVerificationCommand::<TestParameters>::decode(&data_field, &managed_parameters, &mut key_identifiers, &mut challenges), Ok(key_verification_command));
    }

    #[test]
    fn encodes_and_decodes_key_verification_reply() {
        let managed_parameters = managed_parameters();
        let mut data_field = [0u8; 14];
        let mut key_identifiers = [0u16; 1];
        let mut challenge_responses = [[0u8; 12]; 1];
        let key_verification_reply = KeyVerificationReply::<TestParameters> { key_identifiers: &[3], challenge_responses: &[[9; 12]] };

        assert_eq!(key_verification_reply.encode(&managed_parameters, &mut data_field), Ok(14));
        assert_eq!(KeyVerificationReply::<TestParameters>::decode(&data_field, &managed_parameters, &mut key_identifiers, &mut challenge_responses), Ok(key_verification_reply));
    }

    #[test]
    fn rejects_invalid_data_fields() {
        let managed_parameters = managed_parameters();
        let mut key_identifiers = [0u16; 1];
        let mut challenges = [[0u8; 4]; 1];

        assert_eq!(KeyVerificationCommand::<TestParameters>::decode(&[0u8; 7], &managed_parameters, &mut key_identifiers, &mut challenges).err(), Some(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(KeyVerificationCommand::<TestParameters>::decode(&[0u8; 12], &managed_parameters, &mut key_identifiers, &mut challenges).err(), Some(ExtendedProceduresDataFieldError::InsufficientBufferLength));
        assert_eq!(KeyVerificationCommand::<TestParameters> { key_identifiers: &[1, 2], challenges: &[[0; 4]] }.encode(&managed_parameters, &mut [0u8; 12]), Err(ExtendedProceduresDataFieldError::InvalidLength));
    }
}
