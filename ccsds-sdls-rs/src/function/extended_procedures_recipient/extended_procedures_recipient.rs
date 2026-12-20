use core::cell::RefCell;

use ccsds_skm_rs::function::Cryptography;
use ccsds_skm_rs::function::key_store::KeyStoreError;
use ccsds_skm_rs::function::key_store::key_store::KeyStore;
use ccsds_skm_rs::service::key_activation::KeyActivationMessage;
use ccsds_skm_rs::service::key_deactivation::KeyDeactivationMessage;
use ccsds_skm_rs::service::key_destruction::KeyDestructionMessage;
use ccsds_skm_rs::service::key_verification::KeyVerificationMessage;
use ccsds_skm_rs::service::over_the_air_rekeying::OverTheAirRekeyingMessage;

pub use crate::function::extended_procedures_recipient::AuthenticationBitMaskStorage;
pub use crate::function::extended_procedures_recipient::ExtendedProceduresRecipientError;
pub use crate::function::extended_procedures_recipient::ExtendedProceduresRecipientOutcome;
pub use crate::function::extended_procedures_recipient::SecurityAssociationAuthorization;
pub use crate::function::extended_procedures_recipient::SelfTest;

use crate::function::check_new_session_keys;
use crate::function::extended_procedures_protocol_data_unit_data_field;
use crate::function::extended_procedures_recipient::SECURITY_PARAMETER_INDEX_RESERVED_ALL_ONES;
use crate::function::extended_procedures_recipient::SECURITY_PARAMETER_INDEX_RESERVED_ALL_ZEROS;
use crate::function::managed_parameters::ManagedParameters;
use crate::function::security_log::security_log::SecurityLog;
use crate::function::write_extended_procedures_protocol_data_unit_header;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit::ExtendedProceduresProtocolDataUnit;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::KeyManagementProcedure;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ProcedureType;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::SecurityAssociationManagementProcedure;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::SecurityMonitoringAndControlProcedure;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ServiceGroup;
use crate::protocol_data_unit::frame_security_report::FRAME_SECURITY_REPORT_LENGTH;
use crate::protocol_data_unit::frame_security_report::frame_security_report_mut::FrameSecurityReportMut;
use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::decode_unsigned;
use crate::service::encode_key_identifier;
use crate::service::key_management_service::encode_key_state;
use crate::service::key_management_service::key_activation::KeyActivationCommand;
use crate::service::key_management_service::key_deactivation::KeyDeactivationCommand;
use crate::service::key_management_service::key_destruction::KeyDestructionCommand;
use crate::service::key_management_service::key_inventory::KeyInventoryCommand;
use crate::service::key_management_service::key_inventory::TOTAL_NUMBER_OF_KEY_IDENTIFIERS_RETURNED_LENGTH;
use crate::service::key_management_service::key_verification::KeyVerificationCommand;
use crate::service::key_management_service::key_verification::KeyVerificationReply;
use crate::service::key_management_service::over_the_air_rekeying::OverTheAirRekeyingCommand;
use crate::service::monitoring_and_control_service::dump_log::DumpLogReply;
use crate::service::monitoring_and_control_service::erase_log::EraseLogReply;
use crate::service::monitoring_and_control_service::log_status::LogStatusReply;
use crate::service::monitoring_and_control_service::self_test::SelfTestReply;
use crate::service::security_association_management_service::LENGTH_INITIALIZATION_VECTOR_MAXIMUM;
use crate::service::security_association_management_service::SecurityAssociationContext;
use crate::service::security_association_management_service::SecurityAssociationDataBaseError;
use crate::service::security_association_management_service::SecurityAssociationServiceType;
use crate::service::security_association_management_service::SecurityAssociationState;
use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;
use crate::service::security_association_management_service::create_security_association::CreateSecurityAssociation;
use crate::service::security_association_management_service::delete_security_association::DeleteSecurityAssociation;
use crate::service::security_association_management_service::expire_security_association::ExpireSecurityAssociation;
use crate::service::security_association_management_service::read_anti_replay_sequence_number::ReadAntiReplaySequenceNumber;
use crate::service::security_association_management_service::read_anti_replay_sequence_number::ReadAntiReplaySequenceNumberReply;
use crate::service::security_association_management_service::rekey_security_association::RekeySecurityAssociation;
use crate::service::security_association_management_service::security_association::AuthenticationParameters;
use crate::service::security_association_management_service::security_association::EncryptionParameters;
use crate::service::security_association_management_service::security_association::SecurityAssociation;
use crate::service::security_association_management_service::security_association_data_base::SecurityAssociationDataBase;
use crate::service::security_association_management_service::security_association_status_request::SecurityAssociationStatusRequest;
use crate::service::security_association_management_service::security_association_status_request::SecurityAssociationStatusRequestReply;
use crate::service::security_association_management_service::set_anti_replay_sequence_number::SetAntiReplaySequenceNumber;
use crate::service::security_association_management_service::set_anti_replay_sequence_number_window::SetAntiReplaySequenceNumberWindow;
use crate::service::security_association_management_service::start_security_association::StartSecurityAssociation;
use crate::service::security_association_management_service::stop_security_association::StopSecurityAssociation;

type ProcedureResult<CryptographyError> = Result<Option<usize>, ExtendedProceduresRecipientError<CryptographyError>>;

/// CCSDS 355.1-B-1 - 3.1 Overview
pub struct ExtendedProceduresRecipient<'s, 'k, 'm, 'l, Parameters: SpaceDataLinkSecurityParameters, KeyManagementCryptography, Authorization, Test, Storage> {
    pub managed_parameters: ManagedParameters,
    pub key_store: &'s RefCell<KeyStore<'k, 'm, Parameters>>,
    pub key_management_cryptography: KeyManagementCryptography,
    pub security_log: SecurityLog<'l>,
    pub security_association_authorization: Authorization,
    pub self_test: Test,
    pub authentication_bit_mask_storage: Storage,
    pub key_identifiers: &'s mut [Parameters::KeyIdentifier],
    pub challenges: &'s mut [Parameters::Challenge],
    pub challenge_responses: &'s mut [Parameters::ChallengeResponse],
    pub set_of_session_keys: &'s mut [u8],
    pub security_association_contexts: &'s mut [SecurityAssociationContext<Parameters>],
}

impl<'s, 'k, 'm, 'l, Parameters, KeyManagementCryptography, Authorization, Test, Storage> ExtendedProceduresRecipient<'s, 'k, 'm, 'l, Parameters, KeyManagementCryptography, Authorization, Test, Storage>
where
    Parameters: SpaceDataLinkSecurityParameters,
    KeyManagementCryptography: Cryptography<Parameters>,
    Authorization: SecurityAssociationAuthorization<Parameters>,
    Test: SelfTest,
{
    /// CCSDS 355.1-B-1 - 3.1 Overview
    pub fn execute<'r, 'u, 'c>(&mut self, extended_procedures_protocol_data_unit: &'u [u8], security_parameter_index: u16, initiator_to_recipient: &mut SecurityAssociationDataBase<'_, 'c, Parameters>, recipient_to_initiator: &mut SecurityAssociationDataBase<'_, 'c, Parameters>, frame_security_report: &mut [u8; FRAME_SECURITY_REPORT_LENGTH], reply: &'r mut [u8]) -> Result<ExtendedProceduresRecipientOutcome<'r, 'u>, ExtendedProceduresRecipientError<KeyManagementCryptography::Error>>
    where
        Storage: AuthenticationBitMaskStorage<'c>,
    {
        if security_parameter_index != SECURITY_PARAMETER_INDEX_RESERVED_ALL_ZEROS && security_parameter_index != SECURITY_PARAMETER_INDEX_RESERVED_ALL_ONES && !matches!(initiator_to_recipient.security_association(security_parameter_index), Some(security_association) if security_association.service_type.authentication()) {
            return Err(ExtendedProceduresRecipientError::UnauthenticatedSecurityAssociation);
        }

        let command = match ExtendedProceduresProtocolDataUnit::new(extended_procedures_protocol_data_unit) {
            Ok(command) => command,
            Err(extended_procedures_protocol_data_unit_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_protocol_data_unit_error)),
        };

        if let Err(extended_procedures_protocol_data_unit_error) = command.validate() {
            return Err(ExtendedProceduresRecipientError::from(extended_procedures_protocol_data_unit_error));
        }

        let extended_procedures_protocol_data_unit_header = command.extended_procedures_protocol_data_unit_header();
        let extended_procedures_tag = extended_procedures_protocol_data_unit_header.extended_procedures_tag();

        if extended_procedures_tag.user_flag() {
            return Ok(ExtendedProceduresRecipientOutcome::Undecoded(extended_procedures_protocol_data_unit));
        }

        if extended_procedures_tag.procedure_type() != ProcedureType::Command {
            return Err(ExtendedProceduresRecipientError::InvalidProcedureType);
        }

        let service_group = extended_procedures_tag.service_group();
        let procedure_identification = extended_procedures_tag.procedure_identification();
        let data_field = command.extended_procedures_protocol_data_unit_data_field();

        let reply_data_field = match extended_procedures_protocol_data_unit_data_field(reply) {
            Ok(reply_data_field) => reply_data_field,
            Err(extended_procedures_protocol_data_unit_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_protocol_data_unit_error)),
        };

        let result = match service_group {
            ServiceGroup::KeyManagement => match KeyManagementProcedure::try_from(procedure_identification) {
                Ok(procedure) => self.execute_key_management(procedure, data_field, reply_data_field),
                Err(_) => return Ok(ExtendedProceduresRecipientOutcome::Undecoded(extended_procedures_protocol_data_unit)),
            },
            ServiceGroup::SecurityAssociationManagementInitiatorToRecipient => match SecurityAssociationManagementProcedure::try_from(procedure_identification) {
                Ok(procedure) => self.execute_security_association_management(procedure, data_field, initiator_to_recipient, reply_data_field),
                Err(_) => return Ok(ExtendedProceduresRecipientOutcome::Undecoded(extended_procedures_protocol_data_unit)),
            },
            ServiceGroup::SecurityAssociationManagementRecipientToInitiator => match SecurityAssociationManagementProcedure::try_from(procedure_identification) {
                Ok(procedure) => self.execute_security_association_management(procedure, data_field, recipient_to_initiator, reply_data_field),
                Err(_) => return Ok(ExtendedProceduresRecipientOutcome::Undecoded(extended_procedures_protocol_data_unit)),
            },
            ServiceGroup::SecurityMonitoringAndControl => match SecurityMonitoringAndControlProcedure::try_from(procedure_identification) {
                Ok(procedure) => self.execute_monitoring_and_control(procedure, data_field, frame_security_report, reply_data_field),
                Err(_) => return Ok(ExtendedProceduresRecipientOutcome::Undecoded(extended_procedures_protocol_data_unit)),
            },
        };

        let reply_data_field_length = match result {
            Ok(Some(reply_data_field_length)) => reply_data_field_length,
            Ok(None) => return Ok(ExtendedProceduresRecipientOutcome::Executed),
            Err(extended_procedures_recipient_error) => return Err(extended_procedures_recipient_error),
        };

        match write_extended_procedures_protocol_data_unit_header(reply, ProcedureType::Reply, service_group, procedure_identification, reply_data_field_length) {
            Ok(reply_length) => Ok(ExtendedProceduresRecipientOutcome::Reply(&reply[..reply_length])),
            Err(extended_procedures_protocol_data_unit_error) => Err(ExtendedProceduresRecipientError::from(extended_procedures_protocol_data_unit_error)),
        }
    }

    /// CCSDS 355.1-B-1 - 3.2 Key Management Service
    fn execute_key_management(&mut self, procedure: KeyManagementProcedure, data_field: &[u8], reply_data_field: &mut [u8]) -> ProcedureResult<KeyManagementCryptography::Error> {
        let mut key_store = match self.key_store.try_borrow_mut() {
            Ok(key_store) => key_store,
            Err(_) => return Err(ExtendedProceduresRecipientError::KeyStoreUnavailable),
        };

        match procedure {
            KeyManagementProcedure::OverTheAirRekeying => {
                let over_the_air_rekeying_command = match OverTheAirRekeyingCommand::<Parameters>::decode(data_field, &self.managed_parameters) {
                    Ok(over_the_air_rekeying_command) => over_the_air_rekeying_command,
                    Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
                };

                let over_the_air_rekeying_message = OverTheAirRekeyingMessage::new(over_the_air_rekeying_command.master_key_identifier, over_the_air_rekeying_command.protected_set_of_upload_session_keys);

                match key_store.process_set_of_protected_session_keys(&over_the_air_rekeying_message, &mut self.key_management_cryptography, self.set_of_session_keys) {
                    Ok(()) => Ok(None),
                    Err(key_store_error) => Err(ExtendedProceduresRecipientError::KeyStoreError(key_store_error)),
                }
            },
            KeyManagementProcedure::KeyActivation => {
                let key_activation_command = match KeyActivationCommand::<Parameters>::decode(data_field, &self.managed_parameters, self.key_identifiers) {
                    Ok(key_activation_command) => key_activation_command,
                    Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
                };

                match key_store.activate_recipient_session_keys(&KeyActivationMessage::new(key_activation_command.key_identifiers)) {
                    Ok(()) => Ok(None),
                    Err(key_store_error) => Err(ExtendedProceduresRecipientError::from(key_store_error)),
                }
            },
            KeyManagementProcedure::KeyDeactivation => {
                let key_deactivation_command = match KeyDeactivationCommand::<Parameters>::decode(data_field, &self.managed_parameters, self.key_identifiers) {
                    Ok(key_deactivation_command) => key_deactivation_command,
                    Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
                };

                match key_store.deactivate_recipient_keys(&KeyDeactivationMessage::new(key_deactivation_command.key_identifiers)) {
                    Ok(()) => Ok(None),
                    Err(key_store_error) => Err(ExtendedProceduresRecipientError::from(key_store_error)),
                }
            },
            KeyManagementProcedure::KeyDestruction => {
                let key_destruction_command = match KeyDestructionCommand::<Parameters>::decode(data_field, &self.managed_parameters, self.key_identifiers) {
                    Ok(key_destruction_command) => key_destruction_command,
                    Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
                };

                match key_store.destroy_recipient_session_keys(&KeyDestructionMessage::new(key_destruction_command.key_identifiers)) {
                    Ok(()) => Ok(None),
                    Err(key_store_error) => Err(ExtendedProceduresRecipientError::from(key_store_error)),
                }
            },
            KeyManagementProcedure::KeyVerification => {
                let key_verification_command = match KeyVerificationCommand::<Parameters>::decode(data_field, &self.managed_parameters, self.key_identifiers, self.challenges) {
                    Ok(key_verification_command) => key_verification_command,
                    Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
                };

                let key_verification_message = match KeyVerificationMessage::new(key_verification_command.key_identifiers, key_verification_command.challenges) {
                    Ok(key_verification_message) => key_verification_message,
                    Err(key_verification_error) => return Err(ExtendedProceduresRecipientError::KeyStoreError(KeyStoreError::KeyVerificationError(key_verification_error))),
                };

                let key_verification_response_message = match key_store.compute_challenge_responses(&key_verification_message, &mut self.key_management_cryptography, self.challenge_responses) {
                    Ok(key_verification_response_message) => key_verification_response_message,
                    Err(key_store_error) => return Err(ExtendedProceduresRecipientError::KeyStoreError(key_store_error)),
                };

                let key_verification_reply = KeyVerificationReply::<Parameters> {
                    key_identifiers: key_verification_response_message.key_identifiers,
                    challenge_responses: key_verification_response_message.challenge_responses,
                };

                match key_verification_reply.encode(&self.managed_parameters, reply_data_field) {
                    Ok(reply_data_field_length) => Ok(Some(reply_data_field_length)),
                    Err(extended_procedures_data_field_error) => Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
                }
            },
            KeyManagementProcedure::KeyInventory => {
                let key_inventory_command = match KeyInventoryCommand::<Parameters>::decode(data_field, &self.managed_parameters) {
                    Ok(key_inventory_command) => key_inventory_command,
                    Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
                };

                match key_inventory_reply(&key_store, &key_inventory_command, &self.managed_parameters, reply_data_field) {
                    Ok(reply_data_field_length) => Ok(Some(reply_data_field_length)),
                    Err(extended_procedures_data_field_error) => Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
                }
            },
        }
    }

    /// CCSDS 355.1-B-1 - 3.3 Security Association Management Service
    fn execute_security_association_management<'c>(&mut self, procedure: SecurityAssociationManagementProcedure, data_field: &[u8], security_association_data_base: &mut SecurityAssociationDataBase<'_, 'c, Parameters>, reply_data_field: &mut [u8]) -> ProcedureResult<KeyManagementCryptography::Error>
    where
        Storage: AuthenticationBitMaskStorage<'c>,
    {
        let result = match procedure {
            SecurityAssociationManagementProcedure::StartSecurityAssociation => {
                let start_security_association = match StartSecurityAssociation::<Parameters>::decode(data_field, self.security_association_contexts) {
                    Ok(start_security_association) => start_security_association,
                    Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
                };

                for security_association_context in start_security_association.security_association_contexts.iter() {
                    if !self.security_association_authorization.authorized(start_security_association.security_parameter_index, security_association_context) {
                        return Err(ExtendedProceduresRecipientError::UnauthorizedSecurityAssociationContext);
                    }
                }

                security_association_data_base.start(start_security_association.security_parameter_index, start_security_association.security_association_contexts)
            },
            SecurityAssociationManagementProcedure::StopSecurityAssociation => match StopSecurityAssociation::decode(data_field) {
                Ok(stop_security_association) => security_association_data_base.stop(stop_security_association.security_parameter_index),
                Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
            },
            SecurityAssociationManagementProcedure::RekeySecurityAssociation => return self.rekey_security_association(data_field, security_association_data_base),
            SecurityAssociationManagementProcedure::ExpireSecurityAssociation => match ExpireSecurityAssociation::decode(data_field) {
                Ok(expire_security_association) => security_association_data_base.expire(expire_security_association.security_parameter_index),
                Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
            },
            SecurityAssociationManagementProcedure::CreateSecurityAssociation => return self.create_security_association(data_field, security_association_data_base),
            SecurityAssociationManagementProcedure::DeleteSecurityAssociation => {
                let delete_security_association = match DeleteSecurityAssociation::decode(data_field) {
                    Ok(delete_security_association) => delete_security_association,
                    Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
                };

                match security_association_data_base.delete(delete_security_association.security_parameter_index) {
                    Ok(security_association) => {
                        if let Some(authentication) = security_association.authentication {
                            self.authentication_bit_mask_storage.release(authentication.authentication_mask);
                        }

                        Ok(())
                    },
                    Err(security_association_data_base_error) => Err(security_association_data_base_error),
                }
            },
            SecurityAssociationManagementProcedure::SetAntiReplaySequenceNumber => match SetAntiReplaySequenceNumber::decode(data_field) {
                Ok(set_anti_replay_sequence_number) => security_association_data_base.set_anti_replay_sequence_number(set_anti_replay_sequence_number.security_parameter_index, set_anti_replay_sequence_number.anti_replay_sequence_number),
                Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
            },
            SecurityAssociationManagementProcedure::SetAntiReplaySequenceNumberWindow => match SetAntiReplaySequenceNumberWindow::decode(data_field) {
                Ok(set_anti_replay_sequence_number_window) => security_association_data_base.set_anti_replay_sequence_number_window(set_anti_replay_sequence_number_window.security_parameter_index, set_anti_replay_sequence_number_window.anti_replay_sequence_number_window),
                Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
            },
            SecurityAssociationManagementProcedure::SecurityAssociationStatusRequest => {
                let security_association_status_request = match SecurityAssociationStatusRequest::decode(data_field) {
                    Ok(security_association_status_request) => security_association_status_request,
                    Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
                };

                let state_transition_directive = match security_association_data_base.status(security_association_status_request.security_parameter_index) {
                    Ok(state_transition_directive) => state_transition_directive,
                    Err(security_association_data_base_error) => return Err(ExtendedProceduresRecipientError::from(security_association_data_base_error)),
                };

                let security_association_status_request_reply = SecurityAssociationStatusRequestReply {
                    security_parameter_index: security_association_status_request.security_parameter_index,
                    state_transition_directive,
                };

                return match security_association_status_request_reply.encode(reply_data_field) {
                    Ok(reply_data_field_length) => Ok(Some(reply_data_field_length)),
                    Err(extended_procedures_data_field_error) => Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
                };
            },
            SecurityAssociationManagementProcedure::ReadAntiReplaySequenceNumber => {
                let read_anti_replay_sequence_number = match ReadAntiReplaySequenceNumber::decode(data_field) {
                    Ok(read_anti_replay_sequence_number) => read_anti_replay_sequence_number,
                    Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
                };

                let mut anti_replay_sequence_number = [0u8; LENGTH_INITIALIZATION_VECTOR_MAXIMUM];

                let anti_replay_sequence_number_length = match security_association_data_base.anti_replay_sequence_number(read_anti_replay_sequence_number.security_parameter_index, &mut anti_replay_sequence_number) {
                    Ok(anti_replay_sequence_number_length) => anti_replay_sequence_number_length,
                    Err(security_association_data_base_error) => return Err(ExtendedProceduresRecipientError::from(security_association_data_base_error)),
                };

                let read_anti_replay_sequence_number_reply = ReadAntiReplaySequenceNumberReply {
                    security_parameter_index: read_anti_replay_sequence_number.security_parameter_index,
                    anti_replay_sequence_number: &anti_replay_sequence_number[..anti_replay_sequence_number_length],
                };

                return match read_anti_replay_sequence_number_reply.encode(reply_data_field) {
                    Ok(reply_data_field_length) => Ok(Some(reply_data_field_length)),
                    Err(extended_procedures_data_field_error) => Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
                };
            },
        };

        match result {
            Ok(()) => Ok(None),
            Err(security_association_data_base_error) => Err(ExtendedProceduresRecipientError::from(security_association_data_base_error)),
        }
    }

    /// CCSDS 355.1-B-1 - 3.3.3.3.3.4 Execution of Rekey SA
    fn rekey_security_association(&mut self, data_field: &[u8], security_association_data_base: &mut SecurityAssociationDataBase<'_, '_, Parameters>) -> ProcedureResult<KeyManagementCryptography::Error> {
        let security_parameter_index = match RekeySecurityAssociation::<Parameters>::security_parameter_index(data_field) {
            Ok(security_parameter_index) => security_parameter_index,
            Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
        };

        let service_type = match security_association_data_base.security_association(security_parameter_index) {
            Some(security_association) => security_association.service_type,
            None => return Err(ExtendedProceduresRecipientError::from(SecurityAssociationDataBaseError::UnknownSecurityParameterIndex)),
        };

        let rekey_security_association = match RekeySecurityAssociation::<Parameters>::decode(data_field, &self.managed_parameters, service_type) {
            Ok(rekey_security_association) => rekey_security_association,
            Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
        };

        {
            let key_store = match self.key_store.try_borrow() {
                Ok(key_store) => key_store,
                Err(_) => return Err(ExtendedProceduresRecipientError::KeyStoreUnavailable),
            };

            if let Err(key_store_error) = check_new_session_keys(&key_store, service_type, rekey_security_association.new_encryption_key_identifier, rekey_security_association.new_authentication_key_identifier) {
                return Err(ExtendedProceduresRecipientError::from(key_store_error));
            }
        }

        match security_association_data_base.rekey(security_parameter_index, rekey_security_association.new_encryption_key_identifier, rekey_security_association.new_authentication_key_identifier, rekey_security_association.new_anti_replay_sequence_number, rekey_security_association.new_initialization_vector) {
            Ok(()) => Ok(None),
            Err(security_association_data_base_error) => Err(ExtendedProceduresRecipientError::from(security_association_data_base_error)),
        }
    }

    /// CCSDS 355.1-B-1 - 3.3.3.5.3.4 Execution of Create SA
    fn create_security_association<'c>(&mut self, data_field: &[u8], security_association_data_base: &mut SecurityAssociationDataBase<'_, 'c, Parameters>) -> ProcedureResult<KeyManagementCryptography::Error>
    where
        Storage: AuthenticationBitMaskStorage<'c>,
    {
        let create_security_association = match CreateSecurityAssociation::decode(data_field) {
            Ok(create_security_association) => create_security_association,
            Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
        };

        if security_association_data_base.security_association(create_security_association.security_parameter_index).is_some() {
            return Err(ExtendedProceduresRecipientError::from(SecurityAssociationDataBaseError::DuplicateSecurityParameterIndex));
        }

        let service_type = match (create_security_association.encryption_service_type, create_security_association.authentication_service_type) {
            (true, false) => SecurityAssociationServiceType::Encryption,
            (false, true) => SecurityAssociationServiceType::Authentication,
            (true, true) => SecurityAssociationServiceType::AuthenticatedEncryption,
            (false, false) => return Err(ExtendedProceduresRecipientError::InvalidSecurityAssociationServiceType),
        };

        let length_initialization_vector = usize::from(create_security_association.security_header_initialization_vector_field_length);
        let mut initialization_vector = [0u8; LENGTH_INITIALIZATION_VECTOR_MAXIMUM];

        if !create_security_association.initialization_vector.is_empty() {
            match initialization_vector.get_mut(..length_initialization_vector) {
                Some(managed_initialization_vector) if managed_initialization_vector.len() == create_security_association.initialization_vector.len() => managed_initialization_vector.copy_from_slice(create_security_association.initialization_vector),
                _ => return Err(ExtendedProceduresRecipientError::InvalidLength),
            }
        }

        let encryption = if service_type.encryption() {
            match Parameters::decode_encryption_algorithm(create_security_association.encryption_cipher_suite) {
                Some(encryption_algorithm) => Some(EncryptionParameters { encryption_algorithm, encryption_key_identifier: None }),
                None => return Err(ExtendedProceduresRecipientError::UnsupportedAlgorithm),
            }
        } else {
            None
        };

        let authentication = if service_type.authentication() {
            let authentication_algorithm = match Parameters::decode_authentication_algorithm(create_security_association.authentication_cipher_suite) {
                Some(authentication_algorithm) => authentication_algorithm,
                None => return Err(ExtendedProceduresRecipientError::UnsupportedAlgorithm),
            };

            let sequence_number = match decode_unsigned(create_security_association.anti_replay_sequence_number) {
                Ok(sequence_number) => sequence_number,
                Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
            };

            let sequence_window = match decode_unsigned(create_security_association.anti_replay_sequence_number_window) {
                Ok(sequence_window) => sequence_window,
                Err(extended_procedures_data_field_error) => return Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
            };

            let authentication_mask = match self.authentication_bit_mask_storage.store(create_security_association.authentication_bit_mask) {
                Some(authentication_mask) => authentication_mask,
                None => return Err(ExtendedProceduresRecipientError::AuthenticationBitMaskStorageUnavailable),
            };

            Some(AuthenticationParameters {
                authentication_algorithm,
                authentication_key_identifier: None,
                authentication_mask,
                sequence_number,
                sequence_window,
            })
        } else {
            None
        };

        let security_association = SecurityAssociation {
            security_parameter_index: create_security_association.security_parameter_index,
            state: SecurityAssociationState::Unkeyed,
            previous_state: None,
            service_type,
            length_sequence_number: usize::from(create_security_association.security_header_sequence_number_field_length),
            length_initialization_vector,
            length_pad_length: usize::from(create_security_association.security_header_pad_length_field_length),
            length_message_authentication_code: usize::from(create_security_association.security_trailer_message_authentication_code_field_length),
            authentication,
            encryption,
            initialization_vector,
            remove_fill_bytes: self.managed_parameters.remove_fill_bytes,
        };

        let authentication_mask = security_association.authentication.as_ref().map(|authentication| authentication.authentication_mask);

        match security_association_data_base.create(security_association) {
            Ok(()) => Ok(None),
            Err(security_association_data_base_error) => {
                if let Some(authentication_mask) = authentication_mask {
                    self.authentication_bit_mask_storage.release(authentication_mask);
                }

                Err(ExtendedProceduresRecipientError::from(security_association_data_base_error))
            },
        }
    }

    /// CCSDS 355.1-B-1 - 3.4 SDLS Monitoring and Control Service
    fn execute_monitoring_and_control(&mut self, procedure: SecurityMonitoringAndControlProcedure, data_field: &[u8], frame_security_report: &mut [u8; FRAME_SECURITY_REPORT_LENGTH], reply_data_field: &mut [u8]) -> ProcedureResult<KeyManagementCryptography::Error> {
        if !data_field.is_empty() {
            return Err(ExtendedProceduresRecipientError::InvalidLength);
        }

        let result = match procedure {
            SecurityMonitoringAndControlProcedure::Ping => Ok(0),
            SecurityMonitoringAndControlProcedure::LogStatusRequest => LogStatusReply { number_of_events: self.security_log.number_of_events(), remaining_space: self.security_log.remaining_space() }.encode(&self.managed_parameters, reply_data_field),
            SecurityMonitoringAndControlProcedure::DumpLog => DumpLogReply { security_event_messages: self.security_log.security_event_messages() }.encode(reply_data_field),
            SecurityMonitoringAndControlProcedure::EraseLog => {
                self.security_log.erase();

                EraseLogReply { number_of_events: self.security_log.number_of_events(), remaining_space: self.security_log.remaining_space() }.encode(&self.managed_parameters, reply_data_field)
            },
            SecurityMonitoringAndControlProcedure::SelfTest => SelfTestReply { self_test_result: self.self_test.self_test() }.encode(reply_data_field),
            SecurityMonitoringAndControlProcedure::ResetAlarmFlag => {
                let mut frame_security_report = match FrameSecurityReportMut::new(frame_security_report) {
                    Ok(frame_security_report) => frame_security_report,
                    Err(_) => unreachable!(),
                };

                frame_security_report.set_alarm_flag(false);

                return Ok(None);
            },
        };

        match result {
            Ok(reply_data_field_length) => Ok(Some(reply_data_field_length)),
            Err(extended_procedures_data_field_error) => Err(ExtendedProceduresRecipientError::from(extended_procedures_data_field_error)),
        }
    }
}

/// CCSDS 355.1-B-1 - 3.2.3.6.3.3 Generation of the Key Inventory Response
fn key_inventory_reply<Parameters: SpaceDataLinkSecurityParameters>(key_store: &KeyStore<'_, '_, Parameters>, key_inventory_command: &KeyInventoryCommand<Parameters>, managed_parameters: &ManagedParameters, reply_data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
    let first_key_identifier: u64 = key_inventory_command.first_key_identifier.into();
    let last_key_identifier: u64 = key_inventory_command.last_key_identifier.into();

    let in_range = |key_identifier: Parameters::KeyIdentifier| {
        let key_identifier: u64 = key_identifier.into();

        (first_key_identifier..=last_key_identifier).contains(&key_identifier)
    };

    let total_number_of_key_identifiers_returned = key_store.keys().iter().filter(|key| in_range(key.key_identifier)).count() as u64;
    let mut data_field_writer = DataFieldWriter::new(reply_data_field);

    if let Err(extended_procedures_data_field_error) = data_field_writer.put_unsigned(total_number_of_key_identifiers_returned, TOTAL_NUMBER_OF_KEY_IDENTIFIERS_RETURNED_LENGTH) {
        return Err(extended_procedures_data_field_error);
    }

    for key in key_store.keys().iter().filter(|key| in_range(key.key_identifier)) {
        match data_field_writer.take_mut(managed_parameters.key_identifier_length) {
            Ok(field) => {
                if let Err(extended_procedures_data_field_error) = encode_key_identifier::<Parameters>(key.key_identifier, field) {
                    return Err(extended_procedures_data_field_error);
                }
            },
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        }

        let key_state = match encode_key_state(key.state()) {
            Ok(key_state) => key_state,
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        if let Err(extended_procedures_data_field_error) = data_field_writer.put_unsigned(key_state, managed_parameters.key_state_length) {
            return Err(extended_procedures_data_field_error);
        }
    }

    Ok(data_field_writer.position())
}

#[cfg(test)]
mod test {
    use core::cell::RefCell;

    use ccsds_skm_rs::function::key::KeyType;
    use ccsds_skm_rs::function::key::SessionKeyPurpose;
    use ccsds_skm_rs::function::key::key::Key;
    use ccsds_skm_rs::function::key_store::key_store::KeyStore;
    use ccsds_skm_rs::function::managed_parameters::ManagedParameters;

    use crate::function::extended_procedures_recipient::AuthenticationBitMaskStorage;
    use crate::function::extended_procedures_recipient::ExtendedProceduresRecipientError;
    use crate::function::extended_procedures_recipient::ExtendedProceduresRecipientOutcome;
    use crate::function::extended_procedures_recipient::SecurityAssociationAuthorization;
    use crate::function::extended_procedures_recipient::SelfTest;
    use crate::function::extended_procedures_recipient::extended_procedures_recipient::ExtendedProceduresRecipient;
    use crate::function::key_management_cryptography::key_management_cryptography::test::key_management_cryptography;
    use crate::function::managed_parameters::test::managed_parameters;
    use crate::function::security_log::security_log::SecurityLog;
    use crate::function::write_extended_procedures_protocol_data_unit_header;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ProcedureType;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::SecurityMonitoringAndControlProcedure;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ServiceGroup;
    use crate::protocol_data_unit::frame_security_report::FRAME_SECURITY_REPORT_LENGTH;
    use crate::service::monitoring_and_control_service::SelfTestResult;
    use crate::service::security_association_management_service::SecurityAssociationContext;
    use crate::service::security_association_management_service::SecurityAssociationServiceType;
    use crate::service::security_association_management_service::security_association::SecurityAssociation;
    use crate::service::security_association_management_service::security_association::test::AUTHENTICATION_KEY_IDENTIFIER;
    use crate::service::security_association_management_service::security_association::test::security_association;
    use crate::service::security_association_management_service::security_association_data_base::End;
    use crate::service::security_association_management_service::security_association_data_base::SecurityAssociationDataBase;
    use crate::service::security_association_management_service::test::TestParameters;

    const AUTHENTICATED_SECURITY_PARAMETER_INDEX: u16 = 1;
    const ENCRYPTED_SECURITY_PARAMETER_INDEX: u16 = 2;
    const UNKNOWN_SECURITY_PARAMETER_INDEX: u16 = 3;
    const BUFFER_LENGTH: usize = 64;
    const POOL_LENGTH: usize = 2;

    struct TestAuthorization;

    impl SecurityAssociationAuthorization<TestParameters> for TestAuthorization {
        fn authorized(&mut self, _security_parameter_index: u16, _security_association_context: &SecurityAssociationContext<TestParameters>) -> bool {
            true
        }
    }

    struct TestSelfTest;

    impl SelfTest for TestSelfTest {
        fn self_test(&mut self) -> SelfTestResult {
            SelfTestResult::NotOk
        }
    }

    struct TestStorage;

    impl AuthenticationBitMaskStorage<'static> for TestStorage {
        fn store(&mut self, _authentication_bit_mask: &[u8]) -> Option<&'static [u8]> {
            None
        }

        fn release(&mut self, _authentication_bit_mask: &'static [u8]) {}
    }

    macro_rules! fixture {
        ($recipient:ident, $initiator_to_recipient:ident, $recipient_to_initiator:ident) => {
            let mut key_buffer = [0x44u8; 4];
            let mut keys = [Key::<TestParameters>::new(AUTHENTICATION_KEY_IDENTIFIER, KeyType::SessionKey(SessionKeyPurpose::Authentication), &mut key_buffer).unwrap()];
            let key_store = RefCell::new(KeyStore::new(ManagedParameters { maximum_number_of_key_identifiers: 1, suspended_state_used: false }, &mut keys).unwrap());

            let mut security_log_buffer = [0u8; BUFFER_LENGTH];
            let mut key_identifiers = [0u16; POOL_LENGTH];
            let mut challenges = [[0u8; 4]; POOL_LENGTH];
            let mut challenge_responses = [[0u8; 12]; POOL_LENGTH];
            let mut set_of_session_keys = [0u8; BUFFER_LENGTH];
            let mut security_association_contexts = [SecurityAssociationContext::GlobalVirtualChannelIdentifier(0); POOL_LENGTH];

            let mut $recipient = ExtendedProceduresRecipient {
                managed_parameters: managed_parameters(),
                key_store: &key_store,
                key_management_cryptography: key_management_cryptography(),
                security_log: SecurityLog::new(1, 1, &mut security_log_buffer).unwrap(),
                security_association_authorization: TestAuthorization,
                self_test: TestSelfTest,
                authentication_bit_mask_storage: TestStorage,
                key_identifiers: &mut key_identifiers,
                challenges: &mut challenges,
                challenge_responses: &mut challenge_responses,
                set_of_session_keys: &mut set_of_session_keys,
                security_association_contexts: &mut security_association_contexts,
            };

            let mut initiator_to_recipient_security_associations: [Option<SecurityAssociation<'static, TestParameters>>; POOL_LENGTH] = [const { None }; POOL_LENGTH];
            let mut initiator_to_recipient_security_association_contexts = [None; POOL_LENGTH];
            let mut $initiator_to_recipient = SecurityAssociationDataBase::new(End::Receiving, &mut initiator_to_recipient_security_associations, &mut initiator_to_recipient_security_association_contexts);

            let mut recipient_to_initiator_security_associations: [Option<SecurityAssociation<'static, TestParameters>>; POOL_LENGTH] = [const { None }; POOL_LENGTH];
            let mut recipient_to_initiator_security_association_contexts = [None; POOL_LENGTH];
            let mut $recipient_to_initiator = SecurityAssociationDataBase::new(End::Sending, &mut recipient_to_initiator_security_associations, &mut recipient_to_initiator_security_association_contexts);

            $initiator_to_recipient.insert(security_association(AUTHENTICATED_SECURITY_PARAMETER_INDEX, SecurityAssociationServiceType::Authentication)).unwrap();
            $initiator_to_recipient.insert(security_association(ENCRYPTED_SECURITY_PARAMETER_INDEX, SecurityAssociationServiceType::Encryption)).unwrap();
        };
    }

    fn command(buffer: &mut [u8], procedure_type: ProcedureType, service_group: ServiceGroup, procedure_identification: u8) -> usize {
        write_extended_procedures_protocol_data_unit_header(buffer, procedure_type, service_group, procedure_identification, 0).unwrap()
    }

    #[test]
    fn accepts_commands_on_authenticated_and_reserved_security_associations() {
        fixture!(recipient, initiator_to_recipient, recipient_to_initiator);

        let mut buffer = [0u8; BUFFER_LENGTH];
        let mut reply = [0u8; BUFFER_LENGTH];
        let mut frame_security_report = [0u8; FRAME_SECURITY_REPORT_LENGTH];
        let length = command(&mut buffer, ProcedureType::Command, ServiceGroup::SecurityMonitoringAndControl, u8::from(SecurityMonitoringAndControlProcedure::SelfTest));

        for security_parameter_index in [AUTHENTICATED_SECURITY_PARAMETER_INDEX, 0, 65535] {
            assert_eq!(recipient.execute(&buffer[..length], security_parameter_index, &mut initiator_to_recipient, &mut recipient_to_initiator, &mut frame_security_report, &mut reply), Ok(ExtendedProceduresRecipientOutcome::Reply(&[0b1011_0101, 0x00, 0x08, 0b1000_0000][..])));
        }
    }

    #[test]
    fn rejects_commands_on_unauthenticated_security_associations() {
        fixture!(recipient, initiator_to_recipient, recipient_to_initiator);

        let mut buffer = [0u8; BUFFER_LENGTH];
        let mut reply = [0u8; BUFFER_LENGTH];
        let mut frame_security_report = [0u8; FRAME_SECURITY_REPORT_LENGTH];
        let length = command(&mut buffer, ProcedureType::Command, ServiceGroup::SecurityMonitoringAndControl, u8::from(SecurityMonitoringAndControlProcedure::Ping));

        for security_parameter_index in [ENCRYPTED_SECURITY_PARAMETER_INDEX, UNKNOWN_SECURITY_PARAMETER_INDEX] {
            assert_eq!(recipient.execute(&buffer[..length], security_parameter_index, &mut initiator_to_recipient, &mut recipient_to_initiator, &mut frame_security_report, &mut reply), Err(ExtendedProceduresRecipientError::UnauthenticatedSecurityAssociation));
        }
    }

    #[test]
    fn passes_undecoded_procedures_to_the_user() {
        fixture!(recipient, initiator_to_recipient, recipient_to_initiator);

        let mut buffer = [0u8; BUFFER_LENGTH];
        let mut reply = [0u8; BUFFER_LENGTH];
        let mut frame_security_report = [0u8; FRAME_SECURITY_REPORT_LENGTH];
        let length = command(&mut buffer, ProcedureType::Command, ServiceGroup::KeyManagement, 0b1111);

        assert_eq!(recipient.execute(&buffer[..length], AUTHENTICATED_SECURITY_PARAMETER_INDEX, &mut initiator_to_recipient, &mut recipient_to_initiator, &mut frame_security_report, &mut reply), Ok(ExtendedProceduresRecipientOutcome::Undecoded(&buffer[..length])));

        buffer[0] |= 0b0100_0000;

        assert_eq!(recipient.execute(&buffer[..length], AUTHENTICATED_SECURITY_PARAMETER_INDEX, &mut initiator_to_recipient, &mut recipient_to_initiator, &mut frame_security_report, &mut reply), Ok(ExtendedProceduresRecipientOutcome::Undecoded(&buffer[..length])));
    }

    #[test]
    fn rejects_replies() {
        fixture!(recipient, initiator_to_recipient, recipient_to_initiator);

        let mut buffer = [0u8; BUFFER_LENGTH];
        let mut reply = [0u8; BUFFER_LENGTH];
        let mut frame_security_report = [0u8; FRAME_SECURITY_REPORT_LENGTH];
        let length = command(&mut buffer, ProcedureType::Reply, ServiceGroup::SecurityMonitoringAndControl, u8::from(SecurityMonitoringAndControlProcedure::Ping));

        assert_eq!(recipient.execute(&buffer[..length], AUTHENTICATED_SECURITY_PARAMETER_INDEX, &mut initiator_to_recipient, &mut recipient_to_initiator, &mut frame_security_report, &mut reply), Err(ExtendedProceduresRecipientError::InvalidProcedureType));
    }

    #[test]
    fn rejects_monitoring_and_control_data_fields() {
        fixture!(recipient, initiator_to_recipient, recipient_to_initiator);

        let mut buffer = [0u8; BUFFER_LENGTH];
        let mut reply = [0u8; BUFFER_LENGTH];
        let mut frame_security_report = [0u8; FRAME_SECURITY_REPORT_LENGTH];
        let length = write_extended_procedures_protocol_data_unit_header(&mut buffer, ProcedureType::Command, ServiceGroup::SecurityMonitoringAndControl, u8::from(SecurityMonitoringAndControlProcedure::Ping), 1).unwrap();

        assert_eq!(recipient.execute(&buffer[..length], AUTHENTICATED_SECURITY_PARAMETER_INDEX, &mut initiator_to_recipient, &mut recipient_to_initiator, &mut frame_security_report, &mut reply), Err(ExtendedProceduresRecipientError::InvalidLength));
    }
}
