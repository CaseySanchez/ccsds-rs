use crate::function::managed_parameters::ManagedParameters;
use crate::service::DataFieldReader;
use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::decode_key_identifier;
use crate::service::encode_key_identifier;
use crate::service::security_association_management_service::SecurityAssociationServiceType;
use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;
use crate::service::security_association_management_service::decode_security_parameter_index;
use crate::service::security_association_management_service::encode_security_parameter_index;

/// CCSDS 355.1-B-1 - 5.5.1.4.2 Rekey SA PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RekeySecurityAssociation<'a, Parameters: SpaceDataLinkSecurityParameters> {
    pub security_parameter_index: u16,
    pub new_encryption_key_identifier: Option<Parameters::KeyIdentifier>,
    pub new_authentication_key_identifier: Option<Parameters::KeyIdentifier>,
    pub new_anti_replay_sequence_number: &'a [u8],
    pub new_initialization_vector: Option<&'a [u8]>,
}

impl<'a, Parameters: SpaceDataLinkSecurityParameters> RekeySecurityAssociation<'a, Parameters> {
    /// CCSDS 355.1-B-1 - 5.5.1.4.2.2 Rekey SA PDU
    pub fn security_parameter_index(data_field: &[u8]) -> Result<u16, ExtendedProceduresDataFieldError> {
        decode_security_parameter_index(&mut DataFieldReader::new(data_field))
    }

    /// CCSDS 355.1-B-1 - 5.5.1.4.2.2 Rekey SA PDU
    pub fn decode(data_field: &'a [u8], managed_parameters: &ManagedParameters, service_type: SecurityAssociationServiceType) -> Result<Self, ExtendedProceduresDataFieldError> {
        let mut data_field_reader = DataFieldReader::new(data_field);

        let security_parameter_index = match decode_security_parameter_index(&mut data_field_reader) {
            Ok(security_parameter_index) => security_parameter_index,
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        let new_encryption_key_identifier = if service_type == SecurityAssociationServiceType::Encryption {
            match decode_optional_key_identifier::<Parameters>(&mut data_field_reader, managed_parameters) {
                Ok(new_encryption_key_identifier) => Some(new_encryption_key_identifier),
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            }
        } else {
            None
        };

        let new_authentication_key_identifier = if service_type.authentication() {
            match decode_optional_key_identifier::<Parameters>(&mut data_field_reader, managed_parameters) {
                Ok(new_authentication_key_identifier) => Some(new_authentication_key_identifier),
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            }
        } else {
            None
        };

        let new_anti_replay_sequence_number = match data_field_reader.take(managed_parameters.anti_replay_sequence_number_length) {
            Ok(new_anti_replay_sequence_number) => new_anti_replay_sequence_number,
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        let new_initialization_vector = if service_type.encryption() && managed_parameters.initialization_vector_length > 0 {
            match data_field_reader.take(managed_parameters.initialization_vector_length) {
                Ok(new_initialization_vector) => Some(new_initialization_vector),
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            }
        } else {
            None
        };

        if let Err(extended_procedures_data_field_error) = data_field_reader.finish() {
            return Err(extended_procedures_data_field_error);
        }

        Ok(Self {
            security_parameter_index,
            new_encryption_key_identifier,
            new_authentication_key_identifier,
            new_anti_replay_sequence_number,
            new_initialization_vector,
        })
    }

    /// CCSDS 355.1-B-1 - 5.5.1.4.2.2 Rekey SA PDU
    pub fn encode(&self, managed_parameters: &ManagedParameters, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        if self.new_anti_replay_sequence_number.len() != managed_parameters.anti_replay_sequence_number_length {
            return Err(ExtendedProceduresDataFieldError::InvalidLength);
        }

        if let Some(new_initialization_vector) = self.new_initialization_vector
            && new_initialization_vector.len() != managed_parameters.initialization_vector_length
        {
            return Err(ExtendedProceduresDataFieldError::InvalidLength);
        }

        let mut data_field_writer = DataFieldWriter::new(data_field);

        if let Err(extended_procedures_data_field_error) = encode_security_parameter_index(self.security_parameter_index, &mut data_field_writer) {
            return Err(extended_procedures_data_field_error);
        }

        for key_identifier in [self.new_encryption_key_identifier, self.new_authentication_key_identifier].into_iter().flatten() {
            match data_field_writer.take_mut(managed_parameters.key_identifier_length) {
                Ok(field) => {
                    if let Err(extended_procedures_data_field_error) = encode_key_identifier::<Parameters>(key_identifier, field) {
                        return Err(extended_procedures_data_field_error);
                    }
                },
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            }
        }

        if let Err(extended_procedures_data_field_error) = data_field_writer.put(self.new_anti_replay_sequence_number) {
            return Err(extended_procedures_data_field_error);
        }

        if let Some(new_initialization_vector) = self.new_initialization_vector
            && let Err(extended_procedures_data_field_error) = data_field_writer.put(new_initialization_vector)
        {
            return Err(extended_procedures_data_field_error);
        }

        Ok(data_field_writer.position())
    }
}

/// CCSDS 355.1-B-1 - 5.5.1.4.2.2 Rekey SA PDU
fn decode_optional_key_identifier<Parameters: SpaceDataLinkSecurityParameters>(data_field_reader: &mut DataFieldReader<'_>, managed_parameters: &ManagedParameters) -> Result<Parameters::KeyIdentifier, ExtendedProceduresDataFieldError> {
    match data_field_reader.take(managed_parameters.key_identifier_length) {
        Ok(field) => decode_key_identifier::<Parameters>(field),
        Err(extended_procedures_data_field_error) => Err(extended_procedures_data_field_error),
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::ManagedParameters;
    use crate::function::managed_parameters::test::managed_parameters;
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::security_association_management_service::SecurityAssociationServiceType;
    use crate::service::security_association_management_service::rekey_security_association::RekeySecurityAssociation;
    use crate::service::security_association_management_service::test::TestParameters;

    #[test]
    fn encodes_and_decodes_each_service_type() {
        let managed_parameters = managed_parameters();
        let cases = [
            (SecurityAssociationServiceType::Encryption, RekeySecurityAssociation::<TestParameters> { security_parameter_index: 1, new_encryption_key_identifier: Some(21), new_authentication_key_identifier: None, new_anti_replay_sequence_number: &[0, 0, 0, 5], new_initialization_vector: Some(&[1, 2]) }, 10),
            (SecurityAssociationServiceType::Authentication, RekeySecurityAssociation::<TestParameters> { security_parameter_index: 1, new_encryption_key_identifier: None, new_authentication_key_identifier: Some(20), new_anti_replay_sequence_number: &[0, 0, 0, 5], new_initialization_vector: None }, 8),
            (SecurityAssociationServiceType::AuthenticatedEncryption, RekeySecurityAssociation::<TestParameters> { security_parameter_index: 1, new_encryption_key_identifier: None, new_authentication_key_identifier: Some(22), new_anti_replay_sequence_number: &[0, 0, 0, 5], new_initialization_vector: Some(&[1, 2]) }, 10),
        ];

        for (service_type, rekey_security_association, length) in cases {
            let mut data_field = [0u8; 16];

            assert_eq!(rekey_security_association.encode(&managed_parameters, &mut data_field), Ok(length));
            assert_eq!(RekeySecurityAssociation::<TestParameters>::security_parameter_index(&data_field), Ok(1));
            assert_eq!(RekeySecurityAssociation::<TestParameters>::decode(&data_field[..length], &managed_parameters, service_type), Ok(rekey_security_association));
        }
    }

    #[test]
    fn omits_an_initialization_vector_of_managed_length_0() {
        let managed_parameters = ManagedParameters { initialization_vector_length: 0, ..managed_parameters() };
        let rekey_security_association = RekeySecurityAssociation::<TestParameters> { security_parameter_index: 1, new_encryption_key_identifier: None, new_authentication_key_identifier: Some(22), new_anti_replay_sequence_number: &[0, 0, 0, 5], new_initialization_vector: None };
        let mut data_field = [0u8; 16];

        assert_eq!(rekey_security_association.encode(&managed_parameters, &mut data_field), Ok(8));
        assert_eq!(RekeySecurityAssociation::<TestParameters>::decode(&data_field[..8], &managed_parameters, SecurityAssociationServiceType::AuthenticatedEncryption), Ok(rekey_security_association));
    }

    #[test]
    fn rejects_invalid_data_fields() {
        let managed_parameters = managed_parameters();

        assert_eq!(RekeySecurityAssociation::<TestParameters>::decode(&[0, 1, 0, 20, 0, 0, 0, 5, 9], &managed_parameters, SecurityAssociationServiceType::Authentication).err(), Some(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(RekeySecurityAssociation::<TestParameters>::decode(&[0, 1, 0, 20, 0, 0, 0], &managed_parameters, SecurityAssociationServiceType::Authentication).err(), Some(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(RekeySecurityAssociation::<TestParameters> { security_parameter_index: 1, new_encryption_key_identifier: None, new_authentication_key_identifier: Some(20), new_anti_replay_sequence_number: &[5], new_initialization_vector: None }.encode(&managed_parameters, &mut [0u8; 16]), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(RekeySecurityAssociation::<TestParameters> { security_parameter_index: 1, new_encryption_key_identifier: Some(21), new_authentication_key_identifier: None, new_anti_replay_sequence_number: &[0, 0, 0, 5], new_initialization_vector: Some(&[1]) }.encode(&managed_parameters, &mut [0u8; 16]), Err(ExtendedProceduresDataFieldError::InvalidLength));
    }
}
