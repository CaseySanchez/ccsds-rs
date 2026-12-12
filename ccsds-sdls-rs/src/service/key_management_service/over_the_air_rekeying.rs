use crate::function::managed_parameters::ManagedParameters;
use crate::service::DataFieldReader;
use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::decode_key_identifier;
use crate::service::encode_key_identifier;
use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;

/// CCSDS 355.1-B-1 - 5.4.2.1.2 OTAR command PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverTheAirRekeyingCommand<'a, Parameters: SpaceDataLinkSecurityParameters> {
    pub master_key_identifier: Parameters::KeyIdentifier,
    pub protected_set_of_upload_session_keys: &'a [u8],
}

impl<'a, Parameters: SpaceDataLinkSecurityParameters> OverTheAirRekeyingCommand<'a, Parameters> {
    /// CCSDS 355.1-B-1 - 5.4.2.1.2 OTAR command PDU
    pub fn decode(data_field: &'a [u8], managed_parameters: &ManagedParameters) -> Result<Self, ExtendedProceduresDataFieldError> {
        let mut data_field_reader = DataFieldReader::new(data_field);

        let master_key_identifier = match data_field_reader.take(managed_parameters.key_identifier_length) {
            Ok(field) => match decode_key_identifier::<Parameters>(field) {
                Ok(master_key_identifier) => master_key_identifier,
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            },
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        let protected_set_of_upload_session_keys = data_field_reader.take_remaining();

        if protected_set_of_upload_session_keys.is_empty() {
            return Err(ExtendedProceduresDataFieldError::InvalidLength);
        }

        Ok(Self { master_key_identifier, protected_set_of_upload_session_keys })
    }

    /// CCSDS 355.1-B-1 - 5.4.2.1.2 OTAR command PDU
    pub fn encode(&self, managed_parameters: &ManagedParameters, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        let mut data_field_writer = DataFieldWriter::new(data_field);

        match data_field_writer.take_mut(managed_parameters.key_identifier_length) {
            Ok(field) => {
                if let Err(extended_procedures_data_field_error) = encode_key_identifier::<Parameters>(self.master_key_identifier, field) {
                    return Err(extended_procedures_data_field_error);
                }
            },
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        }

        if let Err(extended_procedures_data_field_error) = data_field_writer.put(self.protected_set_of_upload_session_keys) {
            return Err(extended_procedures_data_field_error);
        }

        Ok(data_field_writer.position())
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::test::managed_parameters;
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::key_management_service::over_the_air_rekeying::OverTheAirRekeyingCommand;
    use crate::service::security_association_management_service::test::TestParameters;

    #[test]
    fn encodes_and_decodes_over_the_air_rekeying_command() {
        let managed_parameters = managed_parameters();
        let mut data_field = [0u8; 5];
        let over_the_air_rekeying_command = OverTheAirRekeyingCommand::<TestParameters> { master_key_identifier: 0x0102, protected_set_of_upload_session_keys: &[7, 8, 9] };

        assert_eq!(over_the_air_rekeying_command.encode(&managed_parameters, &mut data_field), Ok(5));
        assert_eq!(data_field, [0x01, 0x02, 7, 8, 9]);
        assert_eq!(OverTheAirRekeyingCommand::<TestParameters>::decode(&data_field, &managed_parameters), Ok(over_the_air_rekeying_command));
    }

    #[test]
    fn rejects_invalid_data_fields() {
        let managed_parameters = managed_parameters();

        assert_eq!(OverTheAirRekeyingCommand::<TestParameters>::decode(&[1], &managed_parameters).err(), Some(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(OverTheAirRekeyingCommand::<TestParameters>::decode(&[1, 2], &managed_parameters).err(), Some(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(OverTheAirRekeyingCommand::<TestParameters> { master_key_identifier: 1, protected_set_of_upload_session_keys: &[1, 2] }.encode(&managed_parameters, &mut [0u8; 3]), Err(ExtendedProceduresDataFieldError::InsufficientBufferLength));
    }
}
