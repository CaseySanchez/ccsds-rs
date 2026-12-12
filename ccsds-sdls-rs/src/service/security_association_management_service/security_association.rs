use ccsds_skm_rs::function::key::KeyType;
use ccsds_skm_rs::function::key::SessionKeyPurpose;

pub use crate::service::security_association_management_service::SecurityAssociationServiceType;
pub use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;

use crate::protocol_data_unit::security_header::SECURITY_HEADER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::security_header::SecurityHeaderLengths;
use crate::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH;
use crate::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH;
use crate::service::security_association_management_service::LENGTH_INITIALIZATION_VECTOR_MAXIMUM;
use crate::service::security_association_management_service::LENGTH_INITIALIZATION_VECTOR_MINIMUM;
use crate::service::security_association_management_service::LENGTH_PAD_LENGTH_MAXIMUM;
use crate::service::security_association_management_service::LENGTH_PAD_LENGTH_MINIMUM;
use crate::service::security_association_management_service::LENGTH_SEQUENCE_NUMBER_MAXIMUM;
use crate::service::security_association_management_service::LENGTH_SEQUENCE_NUMBER_MINIMUM;
use crate::service::security_association_management_service::SECURITY_PARAMETER_INDEX_MAXIMUM;
use crate::service::security_association_management_service::SECURITY_PARAMETER_INDEX_MINIMUM;
use crate::service::security_association_management_service::SecurityAssociationState;
use crate::service::security_association_management_service::SEQUENCE_WINDOW_MINIMUM;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityAssociationError {
    InvalidSecurityParameterIndex,
    InvalidSecurityAssociationState,
    MissingKeyIdentifier,
    UnexpectedKeyIdentifier,
    InvalidLengthInitializationVector,
    InvalidLengthSequenceNumber,
    InvalidLengthPadLength,
    InvalidLengthMessageAuthenticationCode,
    InvalidSecurityHeaderLength,
    MissingAuthenticationParameters,
    UnexpectedAuthenticationParameters,
    MissingEncryptionParameters,
    UnexpectedEncryptionParameters,
    MissingSequenceNumberLocation,
    InvalidSequenceWindow,
}

/// CCSDS 355.0-B-2 - 3.4.2.3 Security Association Parameters Specific to Authentication
pub struct AuthenticationParameters<'c, Parameters: SpaceDataLinkSecurityParameters> {
    pub authentication_algorithm: Parameters::AuthenticationAlgorithm,
    pub authentication_key_identifier: Option<Parameters::KeyIdentifier>,
    pub authentication_mask: &'c [u8],
    pub sequence_number: u64,
    pub sequence_window: u64,
}

/// CCSDS 355.0-B-2 - 3.4.2.4 Security Association Parameters Specific to Encryption
pub struct EncryptionParameters<Parameters: SpaceDataLinkSecurityParameters> {
    pub encryption_algorithm: Parameters::EncryptionAlgorithm,
    pub encryption_key_identifier: Option<Parameters::KeyIdentifier>,
}

/// CCSDS 355.0-B-2 - 3.4.2 SA Management Service Parameters
pub struct SecurityAssociation<'c, Parameters: SpaceDataLinkSecurityParameters> {
    pub security_parameter_index: u16,
    pub state: SecurityAssociationState,
    pub previous_state: Option<SecurityAssociationState>,
    pub service_type: SecurityAssociationServiceType,
    pub length_sequence_number: usize,
    pub length_initialization_vector: usize,
    pub length_pad_length: usize,
    pub length_message_authentication_code: usize,
    pub authentication: Option<AuthenticationParameters<'c, Parameters>>,
    pub encryption: Option<EncryptionParameters<Parameters>>,
    pub initialization_vector: [u8; LENGTH_INITIALIZATION_VECTOR_MAXIMUM],
    pub remove_fill_bytes: bool,
}

impl<'c, Parameters: SpaceDataLinkSecurityParameters> SecurityAssociation<'c, Parameters> {
    /// CCSDS 355.0-B-2 - 4.2.2 Security Association Management Procedures
    pub fn validate(&self) -> Result<(), SecurityAssociationError> {
        if !(SECURITY_PARAMETER_INDEX_MINIMUM..=SECURITY_PARAMETER_INDEX_MAXIMUM).contains(&self.security_parameter_index) {
            return Err(SecurityAssociationError::InvalidSecurityParameterIndex);
        }

        if !is_absent_or_within(self.length_initialization_vector, LENGTH_INITIALIZATION_VECTOR_MINIMUM, LENGTH_INITIALIZATION_VECTOR_MAXIMUM) {
            return Err(SecurityAssociationError::InvalidLengthInitializationVector);
        }

        if !is_absent_or_within(self.length_sequence_number, LENGTH_SEQUENCE_NUMBER_MINIMUM, LENGTH_SEQUENCE_NUMBER_MAXIMUM) {
            return Err(SecurityAssociationError::InvalidLengthSequenceNumber);
        }

        if !is_absent_or_within(self.length_pad_length, LENGTH_PAD_LENGTH_MINIMUM, LENGTH_PAD_LENGTH_MAXIMUM) {
            return Err(SecurityAssociationError::InvalidLengthPadLength);
        }

        if self.security_header_lengths().security_header_length() > SECURITY_HEADER_MAXIMUM_LENGTH {
            return Err(SecurityAssociationError::InvalidSecurityHeaderLength);
        }

        if self.service_type.authentication() {
            if let Err(security_association_error) = self.validate_authentication() {
                return Err(security_association_error);
            }
        } else {
            if self.authentication.is_some() {
                return Err(SecurityAssociationError::UnexpectedAuthenticationParameters);
            }

            if self.length_sequence_number != 0 {
                return Err(SecurityAssociationError::InvalidLengthSequenceNumber);
            }

            if self.length_message_authentication_code != 0 {
                return Err(SecurityAssociationError::InvalidLengthMessageAuthenticationCode);
            }
        }

        if self.service_type.encryption() && self.encryption.is_none() {
            return Err(SecurityAssociationError::MissingEncryptionParameters);
        }

        if !self.service_type.encryption() && self.encryption.is_some() {
            return Err(SecurityAssociationError::UnexpectedEncryptionParameters);
        }

        self.validate_key_identifiers()
    }

    /// CCSDS 355.1-B-1 - 5.5.1.1 Overview
    fn validate_key_identifiers(&self) -> Result<(), SecurityAssociationError> {
        let authentication_key_identifier = self.authentication.as_ref().and_then(|authentication| authentication.authentication_key_identifier);
        let encryption_key_identifier = self.encryption.as_ref().and_then(|encryption| encryption.encryption_key_identifier);

        match self.state {
            SecurityAssociationState::Null => Err(SecurityAssociationError::InvalidSecurityAssociationState),
            SecurityAssociationState::Unkeyed => {
                if authentication_key_identifier.is_some() || encryption_key_identifier.is_some() {
                    return Err(SecurityAssociationError::UnexpectedKeyIdentifier);
                }

                Ok(())
            },
            SecurityAssociationState::Keyed | SecurityAssociationState::Operational => match self.service_type {
                SecurityAssociationServiceType::Authentication => match authentication_key_identifier {
                    Some(_) => Ok(()),
                    None => Err(SecurityAssociationError::MissingKeyIdentifier),
                },
                SecurityAssociationServiceType::Encryption => match encryption_key_identifier {
                    Some(_) => Ok(()),
                    None => Err(SecurityAssociationError::MissingKeyIdentifier),
                },
                SecurityAssociationServiceType::AuthenticatedEncryption => match (authentication_key_identifier, encryption_key_identifier) {
                    (Some(_), None) => Ok(()),
                    (None, _) => Err(SecurityAssociationError::MissingKeyIdentifier),
                    (Some(_), Some(_)) => Err(SecurityAssociationError::UnexpectedKeyIdentifier),
                },
            },
        }
    }

    /// CCSDS 355.1-B-1 - 5.5.1.4.2 Rekey SA PDU
    pub fn encryption_key(&self) -> Option<(Parameters::KeyIdentifier, KeyType)> {
        match self.service_type {
            SecurityAssociationServiceType::Authentication => None,
            SecurityAssociationServiceType::Encryption => self.encryption.as_ref().and_then(|encryption| encryption.encryption_key_identifier).map(|encryption_key_identifier| (encryption_key_identifier, KeyType::SessionKey(SessionKeyPurpose::Encryption))),
            SecurityAssociationServiceType::AuthenticatedEncryption => self.authentication_key(),
        }
    }

    /// CCSDS 355.1-B-1 - 5.5.1.4.2 Rekey SA PDU
    pub fn authentication_key(&self) -> Option<(Parameters::KeyIdentifier, KeyType)> {
        let purpose = match self.service_type {
            SecurityAssociationServiceType::Authentication => SessionKeyPurpose::Authentication,
            SecurityAssociationServiceType::Encryption => return None,
            SecurityAssociationServiceType::AuthenticatedEncryption => SessionKeyPurpose::AuthenticatedEncryption,
        };

        self.authentication.as_ref().and_then(|authentication| authentication.authentication_key_identifier).map(|authentication_key_identifier| (authentication_key_identifier, KeyType::SessionKey(purpose)))
    }

    /// CCSDS 355.0-B-2 - 4.2.2.6 Parameters for Authentication SAs
    fn validate_authentication(&self) -> Result<(), SecurityAssociationError> {
        let authentication = match &self.authentication {
            Some(authentication) => authentication,
            None => return Err(SecurityAssociationError::MissingAuthenticationParameters),
        };

        if !(MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH..=MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH).contains(&self.length_message_authentication_code) {
            return Err(SecurityAssociationError::InvalidLengthMessageAuthenticationCode);
        }

        if self.length_sequence_number == 0 && self.length_initialization_vector == 0 {
            return Err(SecurityAssociationError::MissingSequenceNumberLocation);
        }

        if authentication.sequence_window < SEQUENCE_WINDOW_MINIMUM {
            return Err(SecurityAssociationError::InvalidSequenceWindow);
        }

        Ok(())
    }

    /// CCSDS 355.0-B-2 - 4.1.1 Security Header
    pub fn security_header_lengths(&self) -> SecurityHeaderLengths {
        SecurityHeaderLengths {
            initialization_vector_length: self.length_initialization_vector,
            sequence_number_length: self.length_sequence_number,
            pad_length_length: self.length_pad_length,
        }
    }

    /// CCSDS 355.0-B-2 - 2.3.2.3.4 Sequence Number Location
    pub fn sequence_number_in_initialization_vector(&self) -> bool {
        self.service_type.authentication() && self.length_sequence_number == 0
    }

    /// CCSDS 355.0-B-2 - 3.4.2.4.3 SA_initialization_vector
    pub fn managed_initialization_vector(&self) -> &[u8] {
        let initialization_vector_start = 0usize;
        let initialization_vector_end = initialization_vector_start + self.length_initialization_vector;

        &self.initialization_vector[initialization_vector_start..initialization_vector_end]
    }

    /// CCSDS 355.0-B-2 - 3.4.2.4.3 SA_initialization_vector
    pub fn managed_initialization_vector_mut(&mut self) -> &mut [u8] {
        let initialization_vector_start = 0usize;
        let initialization_vector_end = initialization_vector_start + self.length_initialization_vector;

        &mut self.initialization_vector[initialization_vector_start..initialization_vector_end]
    }
}

/// CCSDS 355.0-B-2 - 6.2 Requirements
fn is_absent_or_within(length: usize, minimum: usize, maximum: usize) -> bool {
    length == 0 || (minimum..=maximum).contains(&length)
}

#[cfg(test)]
pub(crate) mod test {
    use crate::service::security_association_management_service::SecurityAssociationServiceType;
    use crate::service::security_association_management_service::SecurityAssociationState;
    use crate::service::security_association_management_service::security_association::AuthenticationParameters;
    use crate::service::security_association_management_service::security_association::EncryptionParameters;
    use crate::service::security_association_management_service::security_association::SecurityAssociation;
    use crate::service::security_association_management_service::security_association::SecurityAssociationError;
    use crate::service::security_association_management_service::test::TestParameters;

    pub(crate) const AUTHENTICATION_KEY_IDENTIFIER: u16 = 20;
    pub(crate) const ENCRYPTION_KEY_IDENTIFIER: u16 = 21;
    pub(crate) const AUTHENTICATED_ENCRYPTION_KEY_IDENTIFIER: u16 = 22;
    pub(crate) const AUTHENTICATION_MASK: [u8; 64] = [0xFF; 64];

    pub(crate) fn security_association(security_parameter_index: u16, service_type: SecurityAssociationServiceType) -> SecurityAssociation<'static, TestParameters> {
        let authentication = if service_type.authentication() {
            Some(AuthenticationParameters {
                authentication_algorithm: (),
                authentication_key_identifier: Some(if service_type.encryption() { AUTHENTICATED_ENCRYPTION_KEY_IDENTIFIER } else { AUTHENTICATION_KEY_IDENTIFIER }),
                authentication_mask: &AUTHENTICATION_MASK,
                sequence_number: 0,
                sequence_window: 4,
            })
        } else {
            None
        };

        let encryption = if service_type.encryption() {
            Some(EncryptionParameters {
                encryption_algorithm: (),
                encryption_key_identifier: if service_type.authentication() { None } else { Some(ENCRYPTION_KEY_IDENTIFIER) },
            })
        } else {
            None
        };

        SecurityAssociation {
            security_parameter_index,
            state: SecurityAssociationState::Keyed,
            previous_state: None,
            service_type,
            length_sequence_number: if service_type.authentication() { 4 } else { 0 },
            length_initialization_vector: 2,
            length_pad_length: 1,
            length_message_authentication_code: if service_type.authentication() { 8 } else { 0 },
            authentication,
            encryption,
            initialization_vector: [0u8; 32],
            remove_fill_bytes: true,
        }
    }

    #[test]
    fn accepts_each_service_type() {
        assert_eq!(security_association(1, SecurityAssociationServiceType::Authentication).validate(), Ok(()));
        assert_eq!(security_association(2, SecurityAssociationServiceType::Encryption).validate(), Ok(()));
        assert_eq!(security_association(65534, SecurityAssociationServiceType::AuthenticatedEncryption).validate(), Ok(()));
    }

    #[test]
    fn rejects_invalid_security_parameter_index() {
        assert_eq!(security_association(0, SecurityAssociationServiceType::Encryption).validate(), Err(SecurityAssociationError::InvalidSecurityParameterIndex));
        assert_eq!(security_association(65535, SecurityAssociationServiceType::Encryption).validate(), Err(SecurityAssociationError::InvalidSecurityParameterIndex));
    }

    #[test]
    fn rejects_invalid_lengths() {
        let mut security_association_1 = security_association(1, SecurityAssociationServiceType::Authentication);

        security_association_1.length_initialization_vector = 33;
        assert_eq!(security_association_1.validate(), Err(SecurityAssociationError::InvalidLengthInitializationVector));

        let mut security_association_2 = security_association(1, SecurityAssociationServiceType::Authentication);

        security_association_2.length_sequence_number = 1;
        assert_eq!(security_association_2.validate(), Err(SecurityAssociationError::InvalidLengthSequenceNumber));

        let mut security_association_3 = security_association(1, SecurityAssociationServiceType::Authentication);

        security_association_3.length_pad_length = 3;
        assert_eq!(security_association_3.validate(), Err(SecurityAssociationError::InvalidLengthPadLength));

        let mut security_association_4 = security_association(1, SecurityAssociationServiceType::Authentication);

        security_association_4.length_message_authentication_code = 7;
        assert_eq!(security_association_4.validate(), Err(SecurityAssociationError::InvalidLengthMessageAuthenticationCode));

        let mut security_association_5 = security_association(1, SecurityAssociationServiceType::Encryption);

        security_association_5.length_sequence_number = 4;
        assert_eq!(security_association_5.validate(), Err(SecurityAssociationError::InvalidLengthSequenceNumber));
    }

    #[test]
    fn rejects_missing_parameters() {
        let mut security_association_1 = security_association(1, SecurityAssociationServiceType::Authentication);

        security_association_1.length_sequence_number = 0;
        security_association_1.length_initialization_vector = 0;
        assert_eq!(security_association_1.validate(), Err(SecurityAssociationError::MissingSequenceNumberLocation));

        let mut security_association_2 = security_association(1, SecurityAssociationServiceType::AuthenticatedEncryption);

        security_association_2.encryption = None;
        assert_eq!(security_association_2.validate(), Err(SecurityAssociationError::MissingEncryptionParameters));

        let mut security_association_3 = security_association(1, SecurityAssociationServiceType::Authentication);

        security_association_3.authentication = None;
        assert_eq!(security_association_3.validate(), Err(SecurityAssociationError::MissingAuthenticationParameters));

        let mut security_association_4 = security_association(1, SecurityAssociationServiceType::Encryption);

        security_association_4.encryption = security_association_4.encryption.map(|mut encryption| {
            encryption.encryption_key_identifier = None;
            encryption
        });
        assert_eq!(security_association_4.validate(), Err(SecurityAssociationError::MissingKeyIdentifier));
    }

    #[test]
    fn validates_key_identifiers_against_state() {
        let mut unkeyed_security_association = security_association(1, SecurityAssociationServiceType::Authentication);

        unkeyed_security_association.state = SecurityAssociationState::Unkeyed;
        assert_eq!(unkeyed_security_association.validate(), Err(SecurityAssociationError::UnexpectedKeyIdentifier));

        unkeyed_security_association.authentication = unkeyed_security_association.authentication.map(|mut authentication| {
            authentication.authentication_key_identifier = None;
            authentication
        });
        assert_eq!(unkeyed_security_association.validate(), Ok(()));

        unkeyed_security_association.state = SecurityAssociationState::Null;
        assert_eq!(unkeyed_security_association.validate(), Err(SecurityAssociationError::InvalidSecurityAssociationState));

        let mut authenticated_encryption_security_association = security_association(1, SecurityAssociationServiceType::AuthenticatedEncryption);

        assert_eq!(authenticated_encryption_security_association.encryption_key(), authenticated_encryption_security_association.authentication_key());

        authenticated_encryption_security_association.encryption = authenticated_encryption_security_association.encryption.map(|mut encryption| {
            encryption.encryption_key_identifier = Some(ENCRYPTION_KEY_IDENTIFIER);
            encryption
        });
        assert_eq!(authenticated_encryption_security_association.validate(), Err(SecurityAssociationError::UnexpectedKeyIdentifier));
        assert_eq!(security_association(1, SecurityAssociationServiceType::Encryption).authentication_key(), None);
    }

    #[test]
    fn rejects_zero_sequence_window() {
        let mut security_association = security_association(1, SecurityAssociationServiceType::Authentication);

        if let Some(authentication) = &mut security_association.authentication {
            authentication.sequence_window = 0;
        }

        assert_eq!(security_association.validate(), Err(SecurityAssociationError::InvalidSequenceWindow));
    }
}
