use core::cell::RefCell;

use ccsds_skm_rs::function::Cryptography;
use ccsds_skm_rs::function::key_store::KeyStoreError;
use ccsds_skm_rs::function::key_store::key_store::KeyStore;
use ccsds_skm_rs::service::key_verification::KeyVerificationMessage;
use ccsds_skm_rs::service::key_verification::KeyVerificationResponseMessage;

pub use crate::function::extended_procedures_initiator::ExtendedProceduresInitiatorError;
pub use crate::function::extended_procedures_recipient::SecurityAssociationAuthorization;

use crate::function::check_new_session_keys;
use crate::function::extended_procedures_protocol_data_unit_data_field;
use crate::function::managed_parameters::ManagedParameters;
use crate::function::write_extended_procedures_protocol_data_unit_header;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit::ExtendedProceduresProtocolDataUnit;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::KeyManagementProcedure;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ProcedureType;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::SecurityAssociationManagementProcedure;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::SecurityMonitoringAndControlProcedure;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ServiceGroup;
use crate::service::encode_key_identifier;
use crate::service::encode_unsigned;
use crate::service::key_management_service::key_activation::KeyActivationCommand;
use crate::service::key_management_service::key_deactivation::KeyDeactivationCommand;
use crate::service::key_management_service::key_destruction::KeyDestructionCommand;
use crate::service::key_management_service::key_inventory::KeyInventoryCommand;
use crate::service::key_management_service::key_verification::KeyVerificationCommand;
use crate::service::key_management_service::key_verification::KeyVerificationReply;
use crate::service::security_association_management_service::LENGTH_SEQUENCE_NUMBER_MAXIMUM;
use crate::service::security_association_management_service::SecurityAssociationContext;
use crate::service::security_association_management_service::SecurityAssociationDataBaseError;
use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;
use crate::service::security_association_management_service::create_security_association::CreateSecurityAssociation;
use crate::service::security_association_management_service::delete_security_association::DeleteSecurityAssociation;
use crate::service::security_association_management_service::expire_security_association::ExpireSecurityAssociation;
use crate::service::security_association_management_service::read_anti_replay_sequence_number::ReadAntiReplaySequenceNumber;
use crate::service::security_association_management_service::rekey_security_association::RekeySecurityAssociation;
use crate::service::security_association_management_service::security_association::SecurityAssociation;
use crate::service::security_association_management_service::security_association_data_base::SecurityAssociationDataBase;
use crate::service::security_association_management_service::security_association_status_request::SecurityAssociationStatusRequest;
use crate::service::security_association_management_service::set_anti_replay_sequence_number::SetAntiReplaySequenceNumber;
use crate::service::security_association_management_service::set_anti_replay_sequence_number_window::SetAntiReplaySequenceNumberWindow;
use crate::service::security_association_management_service::start_security_association::StartSecurityAssociation;
use crate::service::security_association_management_service::stop_security_association::StopSecurityAssociation;

/// CCSDS 355.1-B-1 - 5.5.1.6.2 Create SA PDU
const CIPHER_SUITE_MAXIMUM_LENGTH: usize = 255;

type InitiatorResult<'b, CryptographyError> = Result<&'b [u8], ExtendedProceduresInitiatorError<CryptographyError>>;

/// CCSDS 355.1-B-1 - 3.1 Overview
pub struct ExtendedProceduresInitiator<'s, 'k, 'm, Parameters: SpaceDataLinkSecurityParameters, KeyManagementCryptography, Authorization> {
    pub managed_parameters: ManagedParameters,
    pub key_store: &'s RefCell<KeyStore<'k, 'm, Parameters>>,
    pub key_management_cryptography: KeyManagementCryptography,
    pub security_association_authorization: Authorization,
}

impl<'s, 'k, 'm, Parameters, KeyManagementCryptography, Authorization> ExtendedProceduresInitiator<'s, 'k, 'm, Parameters, KeyManagementCryptography, Authorization>
where
    Parameters: SpaceDataLinkSecurityParameters,
    KeyManagementCryptography: Cryptography<Parameters>,
    Authorization: SecurityAssociationAuthorization<Parameters>,
{
    /// CCSDS 355.1-B-1 - 5.3.2 Extended Procedures PDU
    pub fn reply_data_field<'b>(&self, reply: &'b [u8], service_group: ServiceGroup, procedure_identification: u8) -> Result<&'b [u8], ExtendedProceduresInitiatorError<KeyManagementCryptography::Error>> {
        let extended_procedures_protocol_data_unit = match ExtendedProceduresProtocolDataUnit::new(reply) {
            Ok(extended_procedures_protocol_data_unit) => extended_procedures_protocol_data_unit,
            Err(error) => return Err(ExtendedProceduresInitiatorError::from(error)),
        };

        if let Err(extended_procedures_protocol_data_unit_error) = extended_procedures_protocol_data_unit.validate() {
            return Err(ExtendedProceduresInitiatorError::from(extended_procedures_protocol_data_unit_error));
        }

        let extended_procedures_protocol_data_unit_header = extended_procedures_protocol_data_unit.extended_procedures_protocol_data_unit_header();
        let extended_procedures_tag = extended_procedures_protocol_data_unit_header.extended_procedures_tag();

        if extended_procedures_tag.user_flag() || extended_procedures_tag.procedure_type() != ProcedureType::Reply || extended_procedures_tag.service_group() != service_group || extended_procedures_tag.procedure_identification() != procedure_identification {
            return Err(ExtendedProceduresInitiatorError::UnexpectedReply);
        }

        let extended_procedures_protocol_data_unit_data_field_start = reply.len() - extended_procedures_protocol_data_unit.extended_procedures_protocol_data_unit_data_field().len();
        let extended_procedures_protocol_data_unit_data_field_end = reply.len();

        Ok(&reply[extended_procedures_protocol_data_unit_data_field_start..extended_procedures_protocol_data_unit_data_field_end])
    }

    /// CCSDS 355.1-B-1 - 5.3.2 Extended Procedures PDU
    fn command<'b>(buffer: &'b mut [u8], service_group: ServiceGroup, procedure_identification: u8, encode: impl FnOnce(&mut [u8]) -> Result<usize, ExtendedProceduresInitiatorError<KeyManagementCryptography::Error>>) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        let data_field = match extended_procedures_protocol_data_unit_data_field(buffer) {
            Ok(data_field) => data_field,
            Err(error) => return Err(ExtendedProceduresInitiatorError::from(error)),
        };

        let data_field_length = match encode(data_field) {
            Ok(data_field_length) => data_field_length,
            Err(error) => return Err(error),
        };

        match write_extended_procedures_protocol_data_unit_header(buffer, ProcedureType::Command, service_group, procedure_identification, data_field_length) {
            Ok(extended_procedures_protocol_data_unit_length) => Ok(&buffer[..extended_procedures_protocol_data_unit_length]),
            Err(extended_procedures_protocol_data_unit_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_protocol_data_unit_error)),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.2.3 Service Group Field
    fn check_security_association_management_service_group(service_group: ServiceGroup) -> Result<(), ExtendedProceduresInitiatorError<KeyManagementCryptography::Error>> {
        match service_group {
            ServiceGroup::SecurityAssociationManagementInitiatorToRecipient | ServiceGroup::SecurityAssociationManagementRecipientToInitiator => Ok(()),
            ServiceGroup::KeyManagement | ServiceGroup::SecurityMonitoringAndControl => Err(ExtendedProceduresInitiatorError::InvalidServiceGroup),
        }
    }

    /// CCSDS 355.1-B-1 - 3.2.3.1.3.3 Signaling of Protected Set of Upload Session Keys
    pub fn over_the_air_rekeying<'b>(&mut self, master_key_identifier: Parameters::KeyIdentifier, session_key_identifiers: &[Parameters::KeyIdentifier], buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        let key_identifier_length = self.managed_parameters.key_identifier_length;

        Self::command(buffer, ServiceGroup::KeyManagement, u8::from(KeyManagementProcedure::OverTheAirRekeying), |data_field| {
            let (master_key_identifier_field, protected_set_of_upload_session_keys) = match data_field.split_at_mut_checked(key_identifier_length) {
                Some(fields) => fields,
                None => return Err(ExtendedProceduresInitiatorError::from(crate::service::ExtendedProceduresDataFieldError::InsufficientBufferLength)),
            };

            if let Err(extended_procedures_data_field_error) = encode_key_identifier::<Parameters>(master_key_identifier, master_key_identifier_field) {
                return Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error));
            }

            let mut key_store = match self.key_store.try_borrow_mut() {
                Ok(key_store) => key_store,
                Err(_) => return Err(ExtendedProceduresInitiatorError::KeyStoreUnavailable),
            };

            match key_store.protect_set_of_session_keys(master_key_identifier, session_key_identifiers, &mut self.key_management_cryptography, protected_set_of_upload_session_keys) {
                Ok(over_the_air_rekeying_message) => Ok(key_identifier_length + over_the_air_rekeying_message.protected_set_of_session_keys.len()),
                Err(key_store_error) => Err(ExtendedProceduresInitiatorError::KeyStoreError(key_store_error)),
            }
        })
    }

    /// CCSDS 355.1-B-1 - 3.2.3.2.3.3 Signaling of Keys to Be Activated
    pub fn activate_keys<'b>(&mut self, key_identifiers: &[Parameters::KeyIdentifier], buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        let managed_parameters = self.managed_parameters;

        Self::command(buffer, ServiceGroup::KeyManagement, u8::from(KeyManagementProcedure::KeyActivation), |data_field| {
            let mut key_store = match self.key_store.try_borrow_mut() {
                Ok(key_store) => key_store,
                Err(_) => return Err(ExtendedProceduresInitiatorError::KeyStoreUnavailable),
            };

        let message = match key_store.activate_initiator_session_keys(key_identifiers) {
            Ok(message) => message,
            Err(error) => return Err(ExtendedProceduresInitiatorError::from(error)),
        };

            match (KeyActivationCommand::<Parameters> { key_identifiers: message.key_identifiers }).encode(&managed_parameters, data_field) {
                Ok(data_field_length) => Ok(data_field_length),
                Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
            }
        })
    }

    /// CCSDS 355.1-B-1 - 3.2.3.3.3.3 Signaling of Keys to be deactivated
    pub fn deactivate_keys<'b>(&mut self, key_identifiers: &[Parameters::KeyIdentifier], buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        let managed_parameters = self.managed_parameters;

        Self::command(buffer, ServiceGroup::KeyManagement, u8::from(KeyManagementProcedure::KeyDeactivation), |data_field| {
            let mut key_store = match self.key_store.try_borrow_mut() {
                Ok(key_store) => key_store,
                Err(_) => return Err(ExtendedProceduresInitiatorError::KeyStoreUnavailable),
            };

        let message = match key_store.deactivate_initiator_keys(key_identifiers) {
            Ok(message) => message,
            Err(error) => return Err(ExtendedProceduresInitiatorError::from(error)),
        };

            match (KeyDeactivationCommand::<Parameters> { key_identifiers: message.key_identifiers }).encode(&managed_parameters, data_field) {
                Ok(data_field_length) => Ok(data_field_length),
                Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
            }
        })
    }

    /// CCSDS 355.1-B-1 - 3.2.3.4.3.3 Signaling of Keys to Be Destroyed
    pub fn destroy_keys<'b>(&mut self, key_identifiers: &[Parameters::KeyIdentifier], buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        let managed_parameters = self.managed_parameters;

        Self::command(buffer, ServiceGroup::KeyManagement, u8::from(KeyManagementProcedure::KeyDestruction), |data_field| {
            let mut key_store = match self.key_store.try_borrow_mut() {
                Ok(key_store) => key_store,
                Err(_) => return Err(ExtendedProceduresInitiatorError::KeyStoreUnavailable),
            };

        let message = match key_store.destroy_initiator_session_keys(key_identifiers) {
            Ok(message) => message,
            Err(error) => return Err(ExtendedProceduresInitiatorError::from(error)),
        };

            match (KeyDestructionCommand::<Parameters> { key_identifiers: message.key_identifiers }).encode(&managed_parameters, data_field) {
                Ok(data_field_length) => Ok(data_field_length),
                Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
            }
        })
    }

    /// CCSDS 355.1-B-1 - 3.2.3.5.3.3 Signaling of Challenges and Key IDs to Be Verified
    pub fn verify_keys<'b>(&mut self, key_identifiers: &[Parameters::KeyIdentifier], challenges: &mut [Parameters::Challenge], buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        let managed_parameters = self.managed_parameters;

        Self::command(buffer, ServiceGroup::KeyManagement, u8::from(KeyManagementProcedure::KeyVerification), |data_field| {
            let key_store = match self.key_store.try_borrow() {
                Ok(key_store) => key_store,
                Err(_) => return Err(ExtendedProceduresInitiatorError::KeyStoreUnavailable),
            };

            let key_verification_message = match key_store.create_challenges(key_identifiers, &mut self.key_management_cryptography, challenges) {
                Ok(key_verification_message) => key_verification_message,
                Err(key_store_error) => return Err(ExtendedProceduresInitiatorError::KeyStoreError(key_store_error)),
            };

            match (KeyVerificationCommand::<Parameters> { key_identifiers: key_verification_message.key_identifiers, challenges: key_verification_message.challenges }).encode(&managed_parameters, data_field) {
                Ok(data_field_length) => Ok(data_field_length),
                Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
            }
        })
    }

    /// CCSDS 355.1-B-1 - 3.2.3.5.3.6 Challenge Response Verification
    #[allow(clippy::too_many_arguments)]
    pub fn verify_challenge_responses(&mut self, key_identifiers: &[Parameters::KeyIdentifier], challenges: &[Parameters::Challenge], reply: &[u8], reply_key_identifiers: &mut [Parameters::KeyIdentifier], challenge_responses: &mut [Parameters::ChallengeResponse], verification_results: &mut [bool]) -> Result<(), ExtendedProceduresInitiatorError<KeyManagementCryptography::Error>> {
        let reply_data_field = match self.reply_data_field(reply, ServiceGroup::KeyManagement, u8::from(KeyManagementProcedure::KeyVerification)) {
            Ok(reply_data_field) => reply_data_field,
            Err(error) => return Err(error),
        };

        let key_verification_reply = match KeyVerificationReply::<Parameters>::decode(reply_data_field, &self.managed_parameters, reply_key_identifiers, challenge_responses) {
            Ok(key_verification_reply) => key_verification_reply,
            Err(error) => return Err(ExtendedProceduresInitiatorError::from(error)),
        };

        let key_verification_message = match KeyVerificationMessage::<Parameters>::new(key_identifiers, challenges) {
            Ok(key_verification_message) => key_verification_message,
            Err(key_verification_error) => return Err(ExtendedProceduresInitiatorError::KeyStoreError(KeyStoreError::KeyVerificationError(key_verification_error))),
        };

        let key_verification_response_message = match KeyVerificationResponseMessage::<Parameters>::new(key_verification_reply.key_identifiers, key_verification_reply.challenge_responses) {
            Ok(key_verification_response_message) => key_verification_response_message,
            Err(key_verification_error) => return Err(ExtendedProceduresInitiatorError::KeyStoreError(KeyStoreError::KeyVerificationError(key_verification_error))),
        };

        let key_store = match self.key_store.try_borrow() {
            Ok(key_store) => key_store,
            Err(_) => return Err(ExtendedProceduresInitiatorError::KeyStoreUnavailable),
        };

        match key_store.verify_challenge_responses(&key_verification_message, &key_verification_response_message, &mut self.key_management_cryptography, verification_results) {
            Ok(()) => Ok(()),
            Err(key_store_error) => Err(ExtendedProceduresInitiatorError::KeyStoreError(key_store_error)),
        }
    }

    /// CCSDS 355.1-B-1 - 3.2.3.6.3.2 Signaling of the Key Inventory Request
    pub fn request_key_inventory<'b>(&mut self, first_key_identifier: Parameters::KeyIdentifier, last_key_identifier: Parameters::KeyIdentifier, buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        let managed_parameters = self.managed_parameters;

        Self::command(buffer, ServiceGroup::KeyManagement, u8::from(KeyManagementProcedure::KeyInventory), |data_field| match (KeyInventoryCommand::<Parameters> { first_key_identifier, last_key_identifier }).encode(&managed_parameters, data_field) {
            Ok(data_field_length) => Ok(data_field_length),
            Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
        })
    }

    /// CCSDS 355.1-B-1 - 3.3.3.1.3.3 Signaling of Start SA Request
    pub fn start_security_association<'b>(&mut self, security_association_data_base: &mut SecurityAssociationDataBase<'_, '_, Parameters>, service_group: ServiceGroup, security_parameter_index: u16, security_association_contexts: &[SecurityAssociationContext<Parameters>], buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        if let Err(extended_procedures_initiator_error) = Self::check_security_association_management_service_group(service_group) {
            return Err(extended_procedures_initiator_error);
        }

        for security_association_context in security_association_contexts.iter() {
            if !self.security_association_authorization.authorized(security_parameter_index, security_association_context) {
                return Err(ExtendedProceduresInitiatorError::UnauthorizedSecurityAssociationContext);
            }
        }

        if let Err(security_association_data_base_error) = security_association_data_base.start(security_parameter_index, security_association_contexts) {
            return Err(ExtendedProceduresInitiatorError::from(security_association_data_base_error));
        }

        Self::command(buffer, service_group, u8::from(SecurityAssociationManagementProcedure::StartSecurityAssociation), |data_field| match (StartSecurityAssociation::<Parameters> { security_parameter_index, security_association_contexts }).encode(data_field) {
            Ok(data_field_length) => Ok(data_field_length),
            Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
        })
    }

    /// CCSDS 355.1-B-1 - 3.3.3.3.3.3 Signaling of Rekey SA Request
    #[allow(clippy::too_many_arguments)]
    pub fn rekey_security_association<'b>(&mut self, security_association_data_base: &mut SecurityAssociationDataBase<'_, '_, Parameters>, service_group: ServiceGroup, security_parameter_index: u16, new_encryption_key_identifier: Option<Parameters::KeyIdentifier>, new_authentication_key_identifier: Option<Parameters::KeyIdentifier>, new_anti_replay_sequence_number: &[u8], new_initialization_vector: Option<&[u8]>, buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        if let Err(extended_procedures_initiator_error) = Self::check_security_association_management_service_group(service_group) {
            return Err(extended_procedures_initiator_error);
        }

        let service_type = match security_association_data_base.security_association(security_parameter_index) {
            Some(security_association) => security_association.service_type,
            None => return Err(ExtendedProceduresInitiatorError::from(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex)),
        };

        {
            let key_store = match self.key_store.try_borrow() {
                Ok(key_store) => key_store,
                Err(_) => return Err(ExtendedProceduresInitiatorError::KeyStoreUnavailable),
            };

            if let Err(key_store_error) = check_new_session_keys(&key_store, service_type, new_encryption_key_identifier, new_authentication_key_identifier) {
                return Err(ExtendedProceduresInitiatorError::from(key_store_error));
            }
        }

        if let Err(security_association_data_base_error) = security_association_data_base.rekey(security_parameter_index, new_encryption_key_identifier, new_authentication_key_identifier, new_anti_replay_sequence_number, new_initialization_vector) {
            return Err(ExtendedProceduresInitiatorError::from(security_association_data_base_error));
        }

        let rekey_security_association = RekeySecurityAssociation::<Parameters> {
            security_parameter_index,
            new_encryption_key_identifier,
            new_authentication_key_identifier,
            new_anti_replay_sequence_number,
            new_initialization_vector,
        };

        let managed_parameters = self.managed_parameters;

        Self::command(buffer, service_group, u8::from(SecurityAssociationManagementProcedure::RekeySecurityAssociation), |data_field| match rekey_security_association.encode(&managed_parameters, data_field) {
            Ok(data_field_length) => Ok(data_field_length),
            Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
        })
    }

    /// CCSDS 355.1-B-1 - 3.3.3.5.3.3 Signaling of Create SA Request
    pub fn create_security_association<'b, 'c>(&mut self, security_association_data_base: &mut SecurityAssociationDataBase<'_, 'c, Parameters>, service_group: ServiceGroup, security_association: SecurityAssociation<'c, Parameters>, buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        if let Err(extended_procedures_initiator_error) = Self::check_security_association_management_service_group(service_group) {
            return Err(extended_procedures_initiator_error);
        }

        if security_association_data_base.security_association(security_association.security_parameter_index).is_some() {
            return Err(ExtendedProceduresInitiatorError::from(SecurityAssociationDataBaseError::DuplicateSecurityParameterIndex));
        }

        let mut encryption_cipher_suite = [0u8; CIPHER_SUITE_MAXIMUM_LENGTH];
        let mut authentication_cipher_suite = [0u8; CIPHER_SUITE_MAXIMUM_LENGTH];
        let mut anti_replay_sequence_number = [0u8; LENGTH_SEQUENCE_NUMBER_MAXIMUM];
        let mut anti_replay_sequence_number_window = [0u8; LENGTH_SEQUENCE_NUMBER_MAXIMUM];

        let encryption_cipher_suite_length = match &security_association.encryption {
            Some(encryption) => match Parameters::encode_encryption_algorithm(&encryption.encryption_algorithm, &mut encryption_cipher_suite) {
                Some(encryption_cipher_suite_length) => encryption_cipher_suite_length,
                None => return Err(ExtendedProceduresInitiatorError::UnsupportedAlgorithm),
            },
            None => 0,
        };

        let (authentication_cipher_suite_length, authentication_bit_mask, anti_replay_sequence_number_length, anti_replay_sequence_number_window_length) = match &security_association.authentication {
            Some(authentication) => {
                let authentication_cipher_suite_length = match Parameters::encode_authentication_algorithm(&authentication.authentication_algorithm, &mut authentication_cipher_suite) {
                    Some(authentication_cipher_suite_length) => authentication_cipher_suite_length,
                    None => return Err(ExtendedProceduresInitiatorError::UnsupportedAlgorithm),
                };

                let anti_replay_sequence_number_length = security_association.length_sequence_number;

                if let Err(extended_procedures_data_field_error) = encode_unsigned(authentication.sequence_number, &mut anti_replay_sequence_number[..anti_replay_sequence_number_length]) {
                    return Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error));
                }

                if let Err(extended_procedures_data_field_error) = encode_unsigned(authentication.sequence_window, &mut anti_replay_sequence_number_window) {
                    return Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error));
                }

                (authentication_cipher_suite_length, authentication.authentication_mask, anti_replay_sequence_number_length, LENGTH_SEQUENCE_NUMBER_MAXIMUM)
            },
            None => (0, &[][..], 0, 0),
        };

        let create_security_association = CreateSecurityAssociation {
            security_parameter_index: security_association.security_parameter_index,
            encryption_service_type: security_association.service_type.encryption(),
            authentication_service_type: security_association.service_type.authentication(),
            security_header_initialization_vector_field_length: security_association.length_initialization_vector as u8,
            security_header_sequence_number_field_length: security_association.length_sequence_number as u8,
            security_header_pad_length_field_length: security_association.length_pad_length as u8,
            security_trailer_message_authentication_code_field_length: security_association.length_message_authentication_code as u8,
            encryption_cipher_suite: &encryption_cipher_suite[..encryption_cipher_suite_length],
            initialization_vector: security_association.managed_initialization_vector(),
            authentication_cipher_suite: &authentication_cipher_suite[..authentication_cipher_suite_length],
            authentication_bit_mask,
            anti_replay_sequence_number: &anti_replay_sequence_number[..anti_replay_sequence_number_length],
            anti_replay_sequence_number_window: &anti_replay_sequence_number_window[..anti_replay_sequence_number_window_length],
        };

        let command = Self::command(buffer, service_group, u8::from(SecurityAssociationManagementProcedure::CreateSecurityAssociation), |data_field| match create_security_association.encode(data_field) {
            Ok(data_field_length) => Ok(data_field_length),
            Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
        });

        let command = match command {
            Ok(command) => command,
            Err(extended_procedures_initiator_error) => return Err(extended_procedures_initiator_error),
        };

        match security_association_data_base.create(security_association) {
            Ok(()) => Ok(command),
            Err(security_association_data_base_error) => Err(ExtendedProceduresInitiatorError::from(security_association_data_base_error)),
        }
    }

    /// CCSDS 355.1-B-1 - 3.3.3.2.3.3 Signaling of Stop SA Request
    pub fn stop_security_association<'b>(&mut self, security_association_data_base: &mut SecurityAssociationDataBase<'_, '_, Parameters>, service_group: ServiceGroup, security_parameter_index: u16, buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        if let Err(extended_procedures_initiator_error) = Self::check_security_association_management_service_group(service_group) {
            return Err(extended_procedures_initiator_error);
        }

        if let Err(security_association_data_base_error) = security_association_data_base.stop(security_parameter_index) {
            return Err(ExtendedProceduresInitiatorError::from(security_association_data_base_error));
        }

        Self::command(buffer, service_group, u8::from(SecurityAssociationManagementProcedure::StopSecurityAssociation), |data_field| match (StopSecurityAssociation { security_parameter_index }).encode(data_field) {
            Ok(data_field_length) => Ok(data_field_length),
            Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
        })
    }

    /// CCSDS 355.1-B-1 - 3.3.3.4.3.3 Signaling of Expire SA Request
    pub fn expire_security_association<'b>(&mut self, security_association_data_base: &mut SecurityAssociationDataBase<'_, '_, Parameters>, service_group: ServiceGroup, security_parameter_index: u16, buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        if let Err(extended_procedures_initiator_error) = Self::check_security_association_management_service_group(service_group) {
            return Err(extended_procedures_initiator_error);
        }

        if let Err(security_association_data_base_error) = security_association_data_base.expire(security_parameter_index) {
            return Err(ExtendedProceduresInitiatorError::from(security_association_data_base_error));
        }

        Self::command(buffer, service_group, u8::from(SecurityAssociationManagementProcedure::ExpireSecurityAssociation), |data_field| match (ExpireSecurityAssociation { security_parameter_index }).encode(data_field) {
            Ok(data_field_length) => Ok(data_field_length),
            Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
        })
    }

    /// CCSDS 355.1-B-1 - 3.3.3.6.3.3 Signaling of Delete SA Request
    pub fn delete_security_association<'b>(&mut self, security_association_data_base: &mut SecurityAssociationDataBase<'_, '_, Parameters>, service_group: ServiceGroup, security_parameter_index: u16, buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        if let Err(extended_procedures_initiator_error) = Self::check_security_association_management_service_group(service_group) {
            return Err(extended_procedures_initiator_error);
        }

        if let Err(security_association_data_base_error) = security_association_data_base.delete(security_parameter_index).map(|_| ()) {
            return Err(ExtendedProceduresInitiatorError::from(security_association_data_base_error));
        }

        Self::command(buffer, service_group, u8::from(SecurityAssociationManagementProcedure::DeleteSecurityAssociation), |data_field| match (DeleteSecurityAssociation { security_parameter_index }).encode(data_field) {
            Ok(data_field_length) => Ok(data_field_length),
            Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
        })
    }

    /// CCSDS 355.1-B-1 - 3.3.3.7.3.3 Signaling of Set ARSN Request
    pub fn set_anti_replay_sequence_number<'b>(&mut self, security_association_data_base: &mut SecurityAssociationDataBase<'_, '_, Parameters>, service_group: ServiceGroup, security_parameter_index: u16, anti_replay_sequence_number: &[u8], buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        if let Err(extended_procedures_initiator_error) = Self::check_security_association_management_service_group(service_group) {
            return Err(extended_procedures_initiator_error);
        }

        if let Err(security_association_data_base_error) = security_association_data_base.set_anti_replay_sequence_number(security_parameter_index, anti_replay_sequence_number) {
            return Err(ExtendedProceduresInitiatorError::from(security_association_data_base_error));
        }

        Self::command(buffer, service_group, u8::from(SecurityAssociationManagementProcedure::SetAntiReplaySequenceNumber), |data_field| match (SetAntiReplaySequenceNumber { security_parameter_index, anti_replay_sequence_number }).encode(data_field) {
            Ok(data_field_length) => Ok(data_field_length),
            Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
        })
    }

    /// CCSDS 355.1-B-1 - 3.3.3.8.3.3 Signaling of Set ARSNW Request
    pub fn set_anti_replay_sequence_number_window<'b>(&mut self, security_association_data_base: &mut SecurityAssociationDataBase<'_, '_, Parameters>, service_group: ServiceGroup, security_parameter_index: u16, anti_replay_sequence_number_window: &[u8], buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        if let Err(extended_procedures_initiator_error) = Self::check_security_association_management_service_group(service_group) {
            return Err(extended_procedures_initiator_error);
        }

        if let Err(security_association_data_base_error) = security_association_data_base.set_anti_replay_sequence_number_window(security_parameter_index, anti_replay_sequence_number_window) {
            return Err(ExtendedProceduresInitiatorError::from(security_association_data_base_error));
        }

        Self::command(buffer, service_group, u8::from(SecurityAssociationManagementProcedure::SetAntiReplaySequenceNumberWindow), |data_field| match (SetAntiReplaySequenceNumberWindow { security_parameter_index, anti_replay_sequence_number_window }).encode(data_field) {
            Ok(data_field_length) => Ok(data_field_length),
            Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
        })
    }

    /// CCSDS 355.1-B-1 - 3.3.3.9.3.2 Signaling of SA Status Request
    pub fn request_security_association_status<'b>(&mut self, service_group: ServiceGroup, security_parameter_index: u16, buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        if let Err(extended_procedures_initiator_error) = Self::check_security_association_management_service_group(service_group) {
            return Err(extended_procedures_initiator_error);
        }

        Self::command(buffer, service_group, u8::from(SecurityAssociationManagementProcedure::SecurityAssociationStatusRequest), |data_field| match (SecurityAssociationStatusRequest { security_parameter_index }).encode(data_field) {
            Ok(data_field_length) => Ok(data_field_length),
            Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
        })
    }

    /// CCSDS 355.1-B-1 - 3.3.3.10.3.2 Signaling of Read Anti-Replay Sequence Number Request
    pub fn read_anti_replay_sequence_number<'b>(&mut self, service_group: ServiceGroup, security_parameter_index: u16, buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        if let Err(extended_procedures_initiator_error) = Self::check_security_association_management_service_group(service_group) {
            return Err(extended_procedures_initiator_error);
        }

        Self::command(buffer, service_group, u8::from(SecurityAssociationManagementProcedure::ReadAntiReplaySequenceNumber), |data_field| match (ReadAntiReplaySequenceNumber { security_parameter_index }).encode(data_field) {
            Ok(data_field_length) => Ok(data_field_length),
            Err(extended_procedures_data_field_error) => Err(ExtendedProceduresInitiatorError::from(extended_procedures_data_field_error)),
        })
    }

    /// CCSDS 355.1-B-1 - 3.4.3 Service Procedures
    pub fn request_monitoring_and_control<'b>(&mut self, procedure: SecurityMonitoringAndControlProcedure, buffer: &'b mut [u8]) -> InitiatorResult<'b, KeyManagementCryptography::Error> {
        Self::command(buffer, ServiceGroup::SecurityMonitoringAndControl, u8::from(procedure), |_| Ok(0))
    }
}

#[cfg(test)]
mod test {
    use core::cell::RefCell;

    use ccsds_skm_rs::function::key::KeyState;
    use ccsds_skm_rs::function::key::KeyType;
    use ccsds_skm_rs::function::key::MasterKeyPurpose;
    use ccsds_skm_rs::function::key::SessionKeyPurpose;
    use ccsds_skm_rs::function::key::key::Key;
    use ccsds_skm_rs::function::key_store::KeyStoreError;
    use ccsds_skm_rs::function::key_store::key_store::KeyStore;
    use ccsds_skm_rs::function::managed_parameters::ManagedParameters;
    use ccsds_skm_rs::service::key_activation::KeyActivationMessage;

    use crate::function::extended_procedures_initiator::extended_procedures_initiator::ExtendedProceduresInitiator;
    use crate::function::extended_procedures_initiator::extended_procedures_initiator::ExtendedProceduresInitiatorError;
    use crate::function::extended_procedures_recipient::AuthenticationBitMaskStorage;
    use crate::function::extended_procedures_recipient::ExtendedProceduresRecipientError;
    use crate::function::extended_procedures_recipient::ExtendedProceduresRecipientOutcome;
    use crate::function::extended_procedures_recipient::SecurityAssociationAuthorization;
    use crate::function::extended_procedures_recipient::SelfTest;
    use crate::function::extended_procedures_recipient::extended_procedures_recipient::ExtendedProceduresRecipient;
    use crate::function::key_management_cryptography::key_management_cryptography::test::key_management_cryptography;
    use crate::function::managed_parameters::test::managed_parameters;
    use crate::function::security_log::security_log::SecurityLog;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::KeyManagementProcedure;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::SecurityAssociationManagementProcedure;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::SecurityMonitoringAndControlProcedure;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ServiceGroup;
    use crate::protocol_data_unit::frame_security_report::FRAME_SECURITY_REPORT_LENGTH;
    use crate::protocol_data_unit::frame_security_report::frame_security_report::FrameSecurityReport;
    use crate::service::key_management_service::key_inventory::KeyInventoryReply;
    use crate::service::monitoring_and_control_service::SelfTestResult;
    use crate::service::monitoring_and_control_service::log_status::LogStatusReply;
    use crate::service::monitoring_and_control_service::self_test::SelfTestReply;
    use crate::service::security_association_management_service::SecurityAssociationContext;
    use crate::service::security_association_management_service::SecurityAssociationDataBaseError;
    use crate::service::security_association_management_service::SecurityAssociationServiceType;
    use crate::service::security_association_management_service::SecurityAssociationState;
    use crate::service::security_association_management_service::read_anti_replay_sequence_number::ReadAntiReplaySequenceNumberReply;
    use crate::service::security_association_management_service::security_association::SecurityAssociation;
    use crate::service::security_association_management_service::security_association::test::AUTHENTICATED_ENCRYPTION_KEY_IDENTIFIER;
    use crate::service::security_association_management_service::security_association::test::AUTHENTICATION_KEY_IDENTIFIER;
    use crate::service::security_association_management_service::security_association::test::AUTHENTICATION_MASK;
    use crate::service::security_association_management_service::security_association::test::ENCRYPTION_KEY_IDENTIFIER;
    use crate::service::security_association_management_service::security_association::test::security_association;
    use crate::service::security_association_management_service::security_association_data_base::End;
    use crate::service::security_association_management_service::security_association_data_base::SecurityAssociationDataBase;
    use crate::service::security_association_management_service::security_association_status_request::SecurityAssociationStatusRequestReply;
    use crate::service::security_association_management_service::test::TestParameters;

    const MASTER_KEY_IDENTIFIER: u16 = 1;
    const UPLOAD_SESSION_KEY_IDENTIFIER: u16 = 30;
    const UNKNOWN_KEY_IDENTIFIER: u16 = 99;
    const COMMAND_SECURITY_PARAMETER_INDEX: u16 = 1;
    const CREATED_SECURITY_PARAMETER_INDEX: u16 = 9;
    const AUTHORIZED_GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER: u16 = 7;
    const UNAUTHORIZED_GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER: u16 = 99;
    const KEY_LENGTH: usize = 4;
    const BUFFER_LENGTH: usize = 256;
    const POOL_LENGTH: usize = 4;
    const ACTIVE_SESSION_KEY_IDENTIFIERS: [u16; 3] = [AUTHENTICATION_KEY_IDENTIFIER, ENCRYPTION_KEY_IDENTIFIER, AUTHENTICATED_ENCRYPTION_KEY_IDENTIFIER];

    struct TestAuthorization;

    impl SecurityAssociationAuthorization<TestParameters> for TestAuthorization {
        fn authorized(&mut self, _security_parameter_index: u16, security_association_context: &SecurityAssociationContext<TestParameters>) -> bool {
            *security_association_context != SecurityAssociationContext::GlobalVirtualChannelIdentifier(UNAUTHORIZED_GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER)
        }
    }

    struct PermissiveAuthorization;

    impl SecurityAssociationAuthorization<TestParameters> for PermissiveAuthorization {
        fn authorized(&mut self, _security_parameter_index: u16, _security_association_context: &SecurityAssociationContext<TestParameters>) -> bool {
            true
        }
    }

    struct TestSelfTest;

    impl SelfTest for TestSelfTest {
        fn self_test(&mut self) -> SelfTestResult {
            SelfTestResult::Ok
        }
    }

    struct TestStorage {
        releases: usize,
    }

    impl AuthenticationBitMaskStorage<'static> for TestStorage {
        fn store(&mut self, authentication_bit_mask: &[u8]) -> Option<&'static [u8]> {
            if authentication_bit_mask == AUTHENTICATION_MASK {
                Some(&AUTHENTICATION_MASK)
            } else {
                None
            }
        }

        fn release(&mut self, _authentication_bit_mask: &'static [u8]) {
            self.releases += 1;
        }
    }

    macro_rules! key_store_fixture {
        ($key_store:ident, $upload_session_key:expr) => {
            let mut key_buffers = [[0x11u8; KEY_LENGTH], [0x44u8; KEY_LENGTH], [0x33u8; KEY_LENGTH], [0x55u8; KEY_LENGTH], [0x66u8; KEY_LENGTH]];
            let [master_key_buffer, authentication_key_buffer, encryption_key_buffer, authenticated_encryption_key_buffer, upload_session_key_buffer] = key_buffers.each_mut();

            let mut keys = [
                Key::<TestParameters>::new(MASTER_KEY_IDENTIFIER, KeyType::MasterKey(MasterKeyPurpose::SessionKeyProtection), master_key_buffer).unwrap(),
                Key::new(AUTHENTICATION_KEY_IDENTIFIER, KeyType::SessionKey(SessionKeyPurpose::Authentication), authentication_key_buffer).unwrap(),
                Key::new(ENCRYPTION_KEY_IDENTIFIER, KeyType::SessionKey(SessionKeyPurpose::Encryption), encryption_key_buffer).unwrap(),
                Key::new(AUTHENTICATED_ENCRYPTION_KEY_IDENTIFIER, KeyType::SessionKey(SessionKeyPurpose::AuthenticatedEncryption), authenticated_encryption_key_buffer).unwrap(),
                $upload_session_key(upload_session_key_buffer),
            ];

            let mut key_store = KeyStore::new(ManagedParameters { maximum_number_of_key_identifiers: 4, suspended_state_used: false }, &mut keys).unwrap();

            key_store.activate_recipient_session_keys(&KeyActivationMessage::new(&ACTIVE_SESSION_KEY_IDENTIFIERS)).unwrap();

            let $key_store = RefCell::new(key_store);
        };
    }

    macro_rules! fixture {
        ($initiator:ident, $recipient:ident, $initiator_data_base:ident, $recipient_data_base:ident, $recipient_to_initiator_data_base:ident) => {
            key_store_fixture!(initiator_key_store, |buffer| Key::new(UPLOAD_SESSION_KEY_IDENTIFIER, KeyType::SessionKey(SessionKeyPurpose::Encryption), buffer).unwrap());
            key_store_fixture!(recipient_key_store, |buffer| Key::empty(UPLOAD_SESSION_KEY_IDENTIFIER, KeyType::SessionKey(SessionKeyPurpose::Encryption), buffer).unwrap());

            #[allow(unused_mut, unused_variables)]
            let mut $initiator = ExtendedProceduresInitiator {
                managed_parameters: managed_parameters(),
                key_store: &initiator_key_store,
                key_management_cryptography: key_management_cryptography(),
                security_association_authorization: PermissiveAuthorization,
            };

            let mut security_log_buffer = [0u8; 64];
            let mut key_identifiers = [0u16; POOL_LENGTH];
            let mut challenges = [[0u8; 4]; POOL_LENGTH];
            let mut challenge_responses = [[0u8; 12]; POOL_LENGTH];
            let mut set_of_session_keys = [0u8; BUFFER_LENGTH];
            let mut security_association_contexts = [SecurityAssociationContext::GlobalVirtualChannelIdentifier(0); POOL_LENGTH];

            #[allow(unused_mut, unused_variables)]
            let mut $recipient = ExtendedProceduresRecipient {
                managed_parameters: managed_parameters(),
                key_store: &recipient_key_store,
                key_management_cryptography: key_management_cryptography(),
                security_log: SecurityLog::new(1, 1, &mut security_log_buffer).unwrap(),
                security_association_authorization: TestAuthorization,
                self_test: TestSelfTest,
                authentication_bit_mask_storage: TestStorage { releases: 0 },
                key_identifiers: &mut key_identifiers,
                challenges: &mut challenges,
                challenge_responses: &mut challenge_responses,
                set_of_session_keys: &mut set_of_session_keys,
                security_association_contexts: &mut security_association_contexts,
            };

            let mut initiator_security_associations: [Option<SecurityAssociation<'static, TestParameters>>; POOL_LENGTH] = [const { None }; POOL_LENGTH];
            let mut initiator_security_association_contexts = [const { None }; POOL_LENGTH];
            #[allow(unused_mut, unused_variables)]
            let mut $initiator_data_base = SecurityAssociationDataBase::new(End::Sending, &mut initiator_security_associations, &mut initiator_security_association_contexts);

            let mut recipient_security_associations: [Option<SecurityAssociation<'static, TestParameters>>; POOL_LENGTH] = [const { None }; POOL_LENGTH];
            let mut recipient_security_association_contexts = [const { None }; POOL_LENGTH];
            #[allow(unused_mut, unused_variables)]
            let mut $recipient_data_base = SecurityAssociationDataBase::new(End::Receiving, &mut recipient_security_associations, &mut recipient_security_association_contexts);

            let mut recipient_to_initiator_security_associations: [Option<SecurityAssociation<'static, TestParameters>>; POOL_LENGTH] = [const { None }; POOL_LENGTH];
            let mut recipient_to_initiator_security_association_contexts = [const { None }; POOL_LENGTH];
            #[allow(unused_mut, unused_variables)]
            let mut $recipient_to_initiator_data_base = SecurityAssociationDataBase::new(End::Sending, &mut recipient_to_initiator_security_associations, &mut recipient_to_initiator_security_association_contexts);

            $recipient_data_base.insert(security_association(COMMAND_SECURITY_PARAMETER_INDEX, SecurityAssociationServiceType::Authentication)).unwrap();
            $recipient_data_base.start(COMMAND_SECURITY_PARAMETER_INDEX, &[SecurityAssociationContext::GlobalVirtualChannelIdentifier(AUTHORIZED_GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER)]).unwrap();
        };
    }

    macro_rules! execute {
        ($recipient:ident, $command:expr, $recipient_data_base:ident, $recipient_to_initiator_data_base:ident, $frame_security_report:ident, $reply:ident) => {
            $recipient.execute($command, COMMAND_SECURITY_PARAMETER_INDEX, &mut $recipient_data_base, &mut $recipient_to_initiator_data_base, &mut $frame_security_report, &mut $reply)
        };
    }

    #[test]
    fn executes_key_management_procedures() {
        fixture!(initiator, recipient, initiator_data_base, recipient_data_base, recipient_to_initiator_data_base);

        let mut command = [0u8; BUFFER_LENGTH];
        let mut reply = [0u8; BUFFER_LENGTH];
        let mut frame_security_report = [0u8; FRAME_SECURITY_REPORT_LENGTH];

        let over_the_air_rekeying = initiator.over_the_air_rekeying(MASTER_KEY_IDENTIFIER, &[UPLOAD_SESSION_KEY_IDENTIFIER], &mut command).unwrap();

        assert_eq!(execute!(recipient, over_the_air_rekeying, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply), Ok(ExtendedProceduresRecipientOutcome::Executed));
        assert_eq!(recipient.key_store.borrow().get(UPLOAD_SESSION_KEY_IDENTIFIER).unwrap().state(), KeyState::PreActivation);

        let key_activation = initiator.activate_keys(&[UPLOAD_SESSION_KEY_IDENTIFIER], &mut command).unwrap();

        assert_eq!(execute!(recipient, key_activation, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply), Ok(ExtendedProceduresRecipientOutcome::Executed));
        assert_eq!(initiator.key_store.borrow().get(UPLOAD_SESSION_KEY_IDENTIFIER).unwrap().state(), KeyState::Active);
        assert_eq!(recipient.key_store.borrow().get(UPLOAD_SESSION_KEY_IDENTIFIER).unwrap().state(), KeyState::Active);

        let mut challenges = [[0u8; 4]; 1];
        let key_verification = initiator.verify_keys(&[UPLOAD_SESSION_KEY_IDENTIFIER], &mut challenges, &mut command).unwrap();

        let key_verification_reply = match execute!(recipient, key_verification, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply) {
            Ok(ExtendedProceduresRecipientOutcome::Reply(key_verification_reply)) => key_verification_reply,
            outcome => panic!("{outcome:?}"),
        };

        let mut reply_key_identifiers = [0u16; 1];
        let mut challenge_responses = [[0u8; 12]; 1];
        let mut verification_results = [false; 1];

        assert_eq!(initiator.verify_challenge_responses(&[UPLOAD_SESSION_KEY_IDENTIFIER], &challenges, key_verification_reply, &mut reply_key_identifiers, &mut challenge_responses, &mut verification_results), Ok(()));
        assert_eq!(verification_results, [true]);

        let key_inventory = initiator.request_key_inventory(AUTHENTICATION_KEY_IDENTIFIER, UPLOAD_SESSION_KEY_IDENTIFIER, &mut command).unwrap();

        let key_inventory_reply = match execute!(recipient, key_inventory, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply) {
            Ok(ExtendedProceduresRecipientOutcome::Reply(key_inventory_reply)) => key_inventory_reply,
            outcome => panic!("{outcome:?}"),
        };

        let data_field = initiator.reply_data_field(key_inventory_reply, ServiceGroup::KeyManagement, u8::from(KeyManagementProcedure::KeyInventory)).unwrap();
        let mut inventory_key_identifiers = [0u16; POOL_LENGTH];
        let mut inventory_key_states = [KeyState::Destroyed; POOL_LENGTH];
        let key_inventory_reply = KeyInventoryReply::<TestParameters>::decode(data_field, &managed_parameters(), &mut inventory_key_identifiers, &mut inventory_key_states).unwrap();

        assert_eq!(key_inventory_reply.key_identifiers, &[AUTHENTICATION_KEY_IDENTIFIER, ENCRYPTION_KEY_IDENTIFIER, AUTHENTICATED_ENCRYPTION_KEY_IDENTIFIER, UPLOAD_SESSION_KEY_IDENTIFIER]);
        assert_eq!(key_inventory_reply.key_states, &[KeyState::Active; 4]);

        let key_deactivation = initiator.deactivate_keys(&[UPLOAD_SESSION_KEY_IDENTIFIER], &mut command).unwrap();

        assert_eq!(execute!(recipient, key_deactivation, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply), Ok(ExtendedProceduresRecipientOutcome::Executed));
        assert_eq!(recipient.key_store.borrow().get(UPLOAD_SESSION_KEY_IDENTIFIER).unwrap().state(), KeyState::Deactivated);

        let key_destruction = initiator.destroy_keys(&[UPLOAD_SESSION_KEY_IDENTIFIER], &mut command).unwrap();

        assert_eq!(execute!(recipient, key_destruction, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply), Ok(ExtendedProceduresRecipientOutcome::Executed));
        assert_eq!(initiator.key_store.borrow().get(UPLOAD_SESSION_KEY_IDENTIFIER).unwrap().state(), KeyState::Destroyed);
        assert_eq!(recipient.key_store.borrow().get(UPLOAD_SESSION_KEY_IDENTIFIER).unwrap().state(), KeyState::Destroyed);
    }

    #[test]
    fn executes_security_association_management_procedures() {
        fixture!(initiator, recipient, initiator_data_base, recipient_data_base, recipient_to_initiator_data_base);

        let mut command = [0u8; BUFFER_LENGTH];
        let mut reply = [0u8; BUFFER_LENGTH];
        let mut frame_security_report = [0u8; FRAME_SECURITY_REPORT_LENGTH];
        let service_group = ServiceGroup::SecurityAssociationManagementInitiatorToRecipient;

        let mut unkeyed_security_association = security_association(CREATED_SECURITY_PARAMETER_INDEX, SecurityAssociationServiceType::Authentication);

        if let Some(authentication) = &mut unkeyed_security_association.authentication {
            authentication.authentication_key_identifier = None;
        }

        let create_security_association = initiator.create_security_association(&mut initiator_data_base, service_group, unkeyed_security_association, &mut command).unwrap();

        assert_eq!(execute!(recipient, create_security_association, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply), Ok(ExtendedProceduresRecipientOutcome::Executed));
        assert_eq!(recipient_data_base.security_association(CREATED_SECURITY_PARAMETER_INDEX).unwrap().state, SecurityAssociationState::Unkeyed);
        assert_eq!(recipient_data_base.security_association(CREATED_SECURITY_PARAMETER_INDEX).unwrap().length_sequence_number, 4);

        let rekey_security_association = initiator.rekey_security_association(&mut initiator_data_base, service_group, CREATED_SECURITY_PARAMETER_INDEX, None, Some(AUTHENTICATION_KEY_IDENTIFIER), &[0, 0, 0, 5], None, &mut command).unwrap();

        assert_eq!(execute!(recipient, rekey_security_association, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply), Ok(ExtendedProceduresRecipientOutcome::Executed));
        assert_eq!(recipient_data_base.security_association(CREATED_SECURITY_PARAMETER_INDEX).unwrap().state, SecurityAssociationState::Keyed);

        let start_security_association = initiator.start_security_association(&mut initiator_data_base, service_group, CREATED_SECURITY_PARAMETER_INDEX, &[SecurityAssociationContext::GlobalVirtualChannelIdentifier(3)], &mut command).unwrap();

        assert_eq!(execute!(recipient, start_security_association, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply), Ok(ExtendedProceduresRecipientOutcome::Executed));
        assert_eq!(recipient_data_base.security_association(CREATED_SECURITY_PARAMETER_INDEX).unwrap().state, SecurityAssociationState::Operational);

        let set_anti_replay_sequence_number = initiator.set_anti_replay_sequence_number(&mut initiator_data_base, service_group, CREATED_SECURITY_PARAMETER_INDEX, &[0, 0, 0, 9], &mut command).unwrap();

        assert_eq!(execute!(recipient, set_anti_replay_sequence_number, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply), Ok(ExtendedProceduresRecipientOutcome::Executed));

        let set_anti_replay_sequence_number_window = initiator.set_anti_replay_sequence_number_window(&mut initiator_data_base, service_group, CREATED_SECURITY_PARAMETER_INDEX, &[0, 8], &mut command).unwrap();

        assert_eq!(execute!(recipient, set_anti_replay_sequence_number_window, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply), Ok(ExtendedProceduresRecipientOutcome::Executed));
        assert_eq!(recipient_data_base.security_association(CREATED_SECURITY_PARAMETER_INDEX).unwrap().authentication.as_ref().unwrap().sequence_window, 8);

        let security_association_status_request = initiator.request_security_association_status(service_group, CREATED_SECURITY_PARAMETER_INDEX, &mut command).unwrap();

        let security_association_status_request_reply = match execute!(recipient, security_association_status_request, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply) {
            Ok(ExtendedProceduresRecipientOutcome::Reply(security_association_status_request_reply)) => security_association_status_request_reply,
            outcome => panic!("{outcome:?}"),
        };

        let data_field = initiator.reply_data_field(security_association_status_request_reply, service_group, u8::from(SecurityAssociationManagementProcedure::SecurityAssociationStatusRequest)).unwrap();

        assert_eq!(SecurityAssociationStatusRequestReply::decode(data_field), Ok(SecurityAssociationStatusRequestReply { security_parameter_index: CREATED_SECURITY_PARAMETER_INDEX, state_transition_directive: initiator_data_base.status(CREATED_SECURITY_PARAMETER_INDEX).unwrap() }));

        let read_anti_replay_sequence_number = initiator.read_anti_replay_sequence_number(service_group, CREATED_SECURITY_PARAMETER_INDEX, &mut command).unwrap();

        let read_anti_replay_sequence_number_reply = match execute!(recipient, read_anti_replay_sequence_number, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply) {
            Ok(ExtendedProceduresRecipientOutcome::Reply(read_anti_replay_sequence_number_reply)) => read_anti_replay_sequence_number_reply,
            outcome => panic!("{outcome:?}"),
        };

        let data_field = initiator.reply_data_field(read_anti_replay_sequence_number_reply, service_group, u8::from(SecurityAssociationManagementProcedure::ReadAntiReplaySequenceNumber)).unwrap();

        assert_eq!(ReadAntiReplaySequenceNumberReply::decode(data_field).unwrap().anti_replay_sequence_number, &[0, 0, 0, 9]);

        let stop_security_association = initiator.stop_security_association(&mut initiator_data_base, service_group, CREATED_SECURITY_PARAMETER_INDEX, &mut command).unwrap();

        assert_eq!(execute!(recipient, stop_security_association, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply), Ok(ExtendedProceduresRecipientOutcome::Executed));
        assert_eq!(recipient_data_base.security_association(CREATED_SECURITY_PARAMETER_INDEX).unwrap().state, SecurityAssociationState::Keyed);

        let expire_security_association = initiator.expire_security_association(&mut initiator_data_base, service_group, CREATED_SECURITY_PARAMETER_INDEX, &mut command).unwrap();

        assert_eq!(execute!(recipient, expire_security_association, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply), Ok(ExtendedProceduresRecipientOutcome::Executed));
        assert_eq!(recipient_data_base.security_association(CREATED_SECURITY_PARAMETER_INDEX).unwrap().state, SecurityAssociationState::Unkeyed);

        let delete_security_association = initiator.delete_security_association(&mut initiator_data_base, service_group, CREATED_SECURITY_PARAMETER_INDEX, &mut command).unwrap();

        assert_eq!(execute!(recipient, delete_security_association, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply), Ok(ExtendedProceduresRecipientOutcome::Executed));
        assert!(recipient_data_base.security_association(CREATED_SECURITY_PARAMETER_INDEX).is_none());
        assert!(initiator_data_base.security_association(CREATED_SECURITY_PARAMETER_INDEX).is_none());
        assert_eq!(recipient.authentication_bit_mask_storage.releases, 1);
    }

    #[test]
    fn executes_monitoring_and_control_procedures() {
        fixture!(initiator, recipient, initiator_data_base, recipient_data_base, recipient_to_initiator_data_base);

        let mut command = [0u8; BUFFER_LENGTH];
        let mut reply = [0u8; BUFFER_LENGTH];
        let mut frame_security_report = [0xC0u8, 0, 0, 0];

        let ping = initiator.request_monitoring_and_control(SecurityMonitoringAndControlProcedure::Ping, &mut command).unwrap();

        let ping_reply = match execute!(recipient, ping, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply) {
            Ok(ExtendedProceduresRecipientOutcome::Reply(ping_reply)) => ping_reply,
            outcome => panic!("{outcome:?}"),
        };

        assert_eq!(initiator.reply_data_field(ping_reply, ServiceGroup::SecurityMonitoringAndControl, u8::from(SecurityMonitoringAndControlProcedure::Ping)), Ok(&[][..]));

        recipient.security_log.append(1, &[0xAB]).unwrap();

        let log_status_request = initiator.request_monitoring_and_control(SecurityMonitoringAndControlProcedure::LogStatusRequest, &mut command).unwrap();

        let log_status_reply = match execute!(recipient, log_status_request, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply) {
            Ok(ExtendedProceduresRecipientOutcome::Reply(log_status_reply)) => log_status_reply,
            outcome => panic!("{outcome:?}"),
        };

        let data_field = initiator.reply_data_field(log_status_reply, ServiceGroup::SecurityMonitoringAndControl, u8::from(SecurityMonitoringAndControlProcedure::LogStatusRequest)).unwrap();

        assert_eq!(LogStatusReply::decode(data_field, &managed_parameters()).unwrap().number_of_events, 1);

        let self_test = initiator.request_monitoring_and_control(SecurityMonitoringAndControlProcedure::SelfTest, &mut command).unwrap();

        let self_test_reply = match execute!(recipient, self_test, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply) {
            Ok(ExtendedProceduresRecipientOutcome::Reply(self_test_reply)) => self_test_reply,
            outcome => panic!("{outcome:?}"),
        };

        let data_field = initiator.reply_data_field(self_test_reply, ServiceGroup::SecurityMonitoringAndControl, u8::from(SecurityMonitoringAndControlProcedure::SelfTest)).unwrap();

        assert_eq!(SelfTestReply::decode(data_field), Ok(SelfTestReply { self_test_result: SelfTestResult::Ok }));

        let reset_alarm_flag = initiator.request_monitoring_and_control(SecurityMonitoringAndControlProcedure::ResetAlarmFlag, &mut command).unwrap();

        assert!(execute!(recipient, reset_alarm_flag, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply).is_ok());
        assert!(!FrameSecurityReport::new(&frame_security_report).unwrap().alarm_flag());
    }

    #[test]
    fn rejects_unauthorized_security_association_contexts() {
        fixture!(initiator, recipient, initiator_data_base, recipient_data_base, recipient_to_initiator_data_base);

        let mut command = [0u8; BUFFER_LENGTH];
        let mut reply = [0u8; BUFFER_LENGTH];
        let mut frame_security_report = [0u8; FRAME_SECURITY_REPORT_LENGTH];
        let service_group = ServiceGroup::SecurityAssociationManagementRecipientToInitiator;
        let mut keyed_security_association = security_association(CREATED_SECURITY_PARAMETER_INDEX, SecurityAssociationServiceType::Authentication);

        keyed_security_association.state = SecurityAssociationState::Keyed;
        initiator_data_base.insert(keyed_security_association).unwrap();

        let mut keyed_security_association = security_association(CREATED_SECURITY_PARAMETER_INDEX, SecurityAssociationServiceType::Authentication);

        keyed_security_association.state = SecurityAssociationState::Keyed;
        recipient_to_initiator_data_base.insert(keyed_security_association).unwrap();

        let start_security_association = initiator.start_security_association(&mut initiator_data_base, service_group, CREATED_SECURITY_PARAMETER_INDEX, &[SecurityAssociationContext::GlobalVirtualChannelIdentifier(UNAUTHORIZED_GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER)], &mut command).unwrap();

        assert_eq!(execute!(recipient, start_security_association, recipient_data_base, recipient_to_initiator_data_base, frame_security_report, reply), Err(ExtendedProceduresRecipientError::UnauthorizedSecurityAssociationContext));
        assert_eq!(recipient_to_initiator_data_base.security_association(CREATED_SECURITY_PARAMETER_INDEX).unwrap().state, SecurityAssociationState::Keyed);
    }

    #[test]
    fn rejects_invalid_initiator_requests() {
        fixture!(initiator, recipient, initiator_data_base, recipient_data_base, recipient_to_initiator_data_base);

        let mut command = [0u8; BUFFER_LENGTH];

        assert_eq!(initiator.stop_security_association(&mut initiator_data_base, ServiceGroup::KeyManagement, CREATED_SECURITY_PARAMETER_INDEX, &mut command), Err(ExtendedProceduresInitiatorError::InvalidServiceGroup));
        assert_eq!(initiator.stop_security_association(&mut initiator_data_base, ServiceGroup::SecurityAssociationManagementInitiatorToRecipient, CREATED_SECURITY_PARAMETER_INDEX, &mut command), Err(ExtendedProceduresInitiatorError::SecurityAssociationDataBaseError(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex)));
        assert_eq!(initiator.activate_keys(&[UNKNOWN_KEY_IDENTIFIER], &mut command), Err(ExtendedProceduresInitiatorError::KeyStoreError(KeyStoreError::UnknownKeyIdentifier)));

        let ping = initiator.request_monitoring_and_control(SecurityMonitoringAndControlProcedure::Ping, &mut command).unwrap();

        assert_eq!(initiator.reply_data_field(ping, ServiceGroup::SecurityMonitoringAndControl, u8::from(SecurityMonitoringAndControlProcedure::Ping)), Err(ExtendedProceduresInitiatorError::UnexpectedReply));

        let mut challenges = [[0u8; 4]; 1];
        let _borrow = initiator.key_store.borrow_mut();

        assert_eq!(initiator.verify_keys(&[AUTHENTICATION_KEY_IDENTIFIER], &mut challenges, &mut command), Err(ExtendedProceduresInitiatorError::KeyStoreUnavailable));
    }
}
