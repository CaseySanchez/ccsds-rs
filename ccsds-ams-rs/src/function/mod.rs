pub mod management_information_base;
pub mod module_state;
pub mod meta_ams_module_state;
pub mod registrar_state;
pub mod configuration_server_state;
pub mod configuration_server_interrogation_procedure;
pub mod configuration_server_initialization_procedure;
pub mod registrar_initialization_procedure;
pub mod registrar_location_procedure;
pub mod module_registration_procedure;
pub mod unregistration_procedure;
pub mod heartbeat_procedure;
pub mod reconnection_procedure;
pub mod resynchronization_procedure;
pub mod subscription_assertion_procedure;
pub mod subscription_cancellation_procedure;
pub mod invitation_assertion_procedure;
pub mod invitation_cancellation_procedure;
pub mod message_transmission_procedure;
pub mod publish_procedure;
pub mod remote_ams_private_message_transmission_procedure;
pub mod send_procedure;
pub mod query_procedure;
pub mod reply_procedure;
pub mod announce_procedure;
pub mod receive_procedure;
pub mod remote_ams_gateway_state;
pub mod declaration_procedure;
pub mod petition_procedure;
pub mod assertion_reporting_procedure;
pub mod cancellation_reporting_procedure;
pub mod assertion_replication_procedure;
pub mod cancellation_replication_procedure;
pub mod private_and_announced_message_forwarding_procedure;
pub mod published_message_forwarding_procedure;
pub mod neighbor_forwarding_procedure;

use core::time::Duration;

use ccsds_time_code_rs::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCodeError;
use ccsds_time_code_rs::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;

use crate::function::management_information_base::CommonManagementInformationBase;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::module_state::NotedAssertion;
use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
use crate::function::module_state::ModuleStateError;
use crate::function::module_state::NUMBER_OF_DELIVERY_VECTORS;
use crate::function::module_state::NotedModule;
use crate::function::registrar_state::registrar_state::RegistrarState;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::ModuleIdentifier;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::INVITATION_ASSERTION_STRUCTURE_LENGTH;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::MODULE_NUMBER_LENGTH;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NUMBER_OF_ASSERTION_STRUCTURES_LENGTH;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NUMBER_OF_MODULE_STATUS_STRUCTURES_LENGTH;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::ROLE_NUMBER_LENGTH;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::UNIT_NUMBER_LENGTH;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::contact_summary::ContactSummary;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::delivery_point_name::DeliveryPointName;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::invitation_assertion_structure_mut::InvitationAssertionStructureMut;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::subscription_assertion_structure_mut::SubscriptionAssertionStructureMut;
use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
use crate::function::module_state::module_state::ModuleState;
use crate::protocol_data_unit::application_ams_message::ApplicationAmsMessageError;
use crate::protocol_data_unit::application_ams_message::CHECKSUM_LENGTH;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::ApplicationAmsMessageHeaderError;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::RESERVED;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::VERSION_NUMBER_APPLICATION_AMS;
use crate::protocol_data_unit::application_ams_message::application_ams_message_mut::ApplicationAmsMessageMut;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::MetaAmsProtocolDataUnitError;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit::MetaAmsProtocolDataUnit;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::LENGTH_OF_SUPPLEMENTARY_DATA_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitHeaderError;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::TIME_TAG_START;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::VERSION_NUMBER_META_AMS;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitHeader;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_mut::MetaAmsProtocolDataUnitMut;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
use crate::service::asynchronous_message_service::assert_invitation_indication::AssertInvitationIndication;
use crate::service::asynchronous_message_service::assert_subscription_indication::AssertSubscriptionIndication;
use crate::service::asynchronous_message_service::cancel_invitation_indication::CancelInvitationIndication;
use crate::service::asynchronous_message_service::cancel_subscription_indication::CancelSubscriptionIndication;
use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
use crate::service::asynchronous_message_service::module_is_dead_indication::ModuleIsDeadIndication;
use crate::service::asynchronous_message_service::register_indication::RegisterIndication;
use crate::service::asynchronous_message_service::unregister_indication::UnregisterIndication;
use crate::service::asynchronous_message_service::CONTINUUM_NUMBER_ALL_CONTINUA;
use crate::service::asynchronous_message_service::FaultExpression;
use crate::service::asynchronous_message_service::ROLE_NUMBER_ALL_ROLES;
use crate::service::asynchronous_message_service::SUBJECT_NUMBER_ALL_SUBJECTS;
use crate::function::management_information_base::RemoteAmsGatewayManagementInformationBase;
use crate::function::remote_ams_gateway_state::NetworkConfiguration;
use crate::function::remote_ams_gateway_state::RemoteAmsGatewayStateError;
use crate::function::remote_ams_gateway_state::SubscriptionSpecification;
use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::RemoteAmsGatewayState;
use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::neighbor_bit;
use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::pseudo_subject_number;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ENVELOPE_HEADER_LENGTH;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::EnvelopeHeaderError;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::FIRST_RESERVED;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::SECOND_RESERVED;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::VERSION_NUMBER_REMOTE_AMS;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::envelope_header_mut::EnvelopeHeaderMut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplicationAmsMessageConstructionError<ManagementInformationBaseError> {
    InvalidLength,
    InvalidApplicationDataLength,
    ManagementInformationBaseError(ManagementInformationBaseError),
    ApplicationAmsMessageError(ApplicationAmsMessageError),
    ApplicationAmsMessageHeaderError(ApplicationAmsMessageHeaderError),
}

/// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Destination {
    pub noted_module_index: usize,
    pub delivery_vector_number: u8,
    pub priority: u8,
    pub flow_label: u8,
}

/// CCSDS 735.1-B-1 - 4.3.3 Remote AMS Private Message Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivateMessageTransmission {
    Local(Destination),
    RemoteAms,
}

/// CCSDS 735.1-B-1 - 5.2.1 General
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageParameters<'a> {
    pub message_type: MessageType,
    pub priority: u8,
    pub flow_label: u8,
    pub source_continuum_number: u16,
    pub source_unit_number: u16,
    pub source_module_number: u8,
    pub context_number: u32,
    pub subject_number: i16,
    pub application_data: &'a [u8],
}

/// CCSDS 735.1-B-1 - 1.3.4.3 Terms Defined in This Recommended Standard
pub(crate) fn domain_includes<ManagementInformationBase: ModuleManagementInformationBase>(management_information_base: &ManagementInformationBase, continuum_number: u16, unit_number: u16, role_number: u8, module_continuum_number: u16, module_unit_number: u16, module_role_number: u8) -> bool {
    if continuum_number != CONTINUUM_NUMBER_ALL_CONTINUA && continuum_number != module_continuum_number {
        return false;
    }

    if !management_information_base.unit_contains(unit_number, module_unit_number) {
        return false;
    }

    role_number == ROLE_NUMBER_ALL_ROLES || role_number == module_role_number
}

/// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
#[allow(clippy::too_many_arguments)]
pub(crate) fn applicable_assertion<'s, ManagementInformationBase: ModuleManagementInformationBase>(management_information_base: &ManagementInformationBase, noted_assertions: &'s [Option<NotedAssertion>], asserting_unit_number: u16, asserting_module_number: u8, subject_number: i16, all_subjects: bool, module_unit_number: u16, module_role_number: u8) -> Option<&'s NotedAssertion> {
    let local_continuum_number = management_information_base.local_continuum_number();

    noted_assertions.iter().flatten().find(|noted_assertion| {
        noted_assertion.asserting_unit_number == asserting_unit_number
            && noted_assertion.asserting_module_number == asserting_module_number
            && (noted_assertion.subject_number == subject_number || (all_subjects && noted_assertion.subject_number == SUBJECT_NUMBER_ALL_SUBJECTS))
            && domain_includes(management_information_base, noted_assertion.continuum_number, noted_assertion.unit_number, noted_assertion.role_number, local_continuum_number, module_unit_number, module_role_number)
    })
}

/// CCSDS 735.1-B-1 - 4.3.4 Send
#[allow(clippy::too_many_arguments)]
pub(crate) fn private_message_transmission<ManagementInformationBase: ModuleManagementInformationBase, Address>(management_information_base: &ManagementInformationBase, module_state: &ModuleState<'_, Address>, continuum_number: u16, unit_number: u16, module_number: u8, subject_number: i16, priority: Option<u8>, flow_label: Option<u8>) -> Result<PrivateMessageTransmission, FaultExpression> {
    let local_continuum_number = management_information_base.local_continuum_number();

    let noted_module_index = if continuum_number == local_continuum_number { module_state.noted_module_index(unit_number, module_number) } else { None };

    let destination_role_number = match noted_module_index {
        Some(noted_module_index) => module_state.noted_module(noted_module_index).map(|noted_module| noted_module.role_number),
        None => None,
    };

    if !management_information_base.is_authorized_sender(subject_number, Some(module_state.role_number)) {
        return Err(FaultExpression::NotAuthorizedSender);
    }

    if !management_information_base.is_authorized_receiver(subject_number, destination_role_number) {
        return Err(FaultExpression::DestinationNotAuthorizedReceiver);
    }

    if continuum_number != local_continuum_number {
        return Ok(PrivateMessageTransmission::RemoteAms);
    }

    let noted_module_index = match noted_module_index {
        Some(noted_module_index) => noted_module_index,
        None => return Err(FaultExpression::NoInvitation),
    };

    match applicable_assertion(management_information_base, module_state.noted_invitations, unit_number, module_number, subject_number, true, module_state.unit_number, module_state.role_number) {
        Some(noted_invitation) => Ok(PrivateMessageTransmission::Local(Destination {
            noted_module_index,
            delivery_vector_number: noted_invitation.delivery_vector_number,
            priority: priority.unwrap_or(noted_invitation.priority),
            flow_label: flow_label.unwrap_or(noted_invitation.flow_label),
        })),
        None => Err(FaultExpression::NoInvitation),
    }
}

/// CCSDS 735.1-B-1 - 5.2.1 General
pub(crate) fn construct_application_ams_message<ManagementInformationBase: ModuleManagementInformationBase>(management_information_base: &ManagementInformationBase, message_parameters: &MessageParameters<'_>, checksum_flag: bool, buffer: &mut [u8]) -> Result<usize, ApplicationAmsMessageConstructionError<ManagementInformationBase::Error>> {
    let application_data_start = APPLICATION_AMS_MESSAGE_HEADER_LENGTH;

    let application_data_field = match buffer.get_mut(application_data_start..) {
        Some(application_data_field) => application_data_field,
        None => return Err(ApplicationAmsMessageConstructionError::InvalidLength),
    };

    let application_data_length = match management_information_base.encode_application_data(message_parameters.subject_number, message_parameters.application_data, application_data_field) {
        Ok(application_data_length) => application_data_length,
        Err(management_information_base_error) => return Err(ApplicationAmsMessageConstructionError::ManagementInformationBaseError(management_information_base_error)),
    };

    let application_data_length = match u16::try_from(application_data_length) {
        Ok(application_data_length) => application_data_length,
        Err(_) => return Err(ApplicationAmsMessageConstructionError::InvalidApplicationDataLength),
    };

    let application_data_end = application_data_start + usize::from(application_data_length);
    let application_ams_message_end = if checksum_flag { application_data_end + CHECKSUM_LENGTH } else { application_data_end };

    let application_ams_message_buffer = match buffer.get_mut(..application_ams_message_end) {
        Some(application_ams_message_buffer) => application_ams_message_buffer,
        None => return Err(ApplicationAmsMessageConstructionError::InvalidLength),
    };

    let mut application_ams_message = match ApplicationAmsMessageMut::new(application_ams_message_buffer) {
        Ok(application_ams_message) => application_ams_message,
        Err(application_ams_message_error) => return Err(ApplicationAmsMessageConstructionError::ApplicationAmsMessageError(application_ams_message_error)),
    };

    let mut application_ams_message_header = application_ams_message.application_ams_message_header_mut();

    if let Err(application_ams_message_header_error) = application_ams_message_header.set_version_number(VERSION_NUMBER_APPLICATION_AMS) {
        return Err(ApplicationAmsMessageConstructionError::ApplicationAmsMessageHeaderError(application_ams_message_header_error));
    }

    if let Err(application_ams_message_header_error) = application_ams_message_header.set_message_type(message_parameters.message_type) {
        return Err(ApplicationAmsMessageConstructionError::ApplicationAmsMessageHeaderError(application_ams_message_header_error));
    }

    if let Err(application_ams_message_header_error) = application_ams_message_header.set_priority(message_parameters.priority) {
        return Err(ApplicationAmsMessageConstructionError::ApplicationAmsMessageHeaderError(application_ams_message_header_error));
    }

    if let Err(application_ams_message_header_error) = application_ams_message_header.set_source_continuum_number(message_parameters.source_continuum_number) {
        return Err(ApplicationAmsMessageConstructionError::ApplicationAmsMessageHeaderError(application_ams_message_header_error));
    }

    application_ams_message_header.set_flow_label(message_parameters.flow_label);
    application_ams_message_header.set_checksum_flag(checksum_flag);
    application_ams_message_header.set_source_unit_number(message_parameters.source_unit_number);
    application_ams_message_header.set_source_module_number(message_parameters.source_module_number);
    application_ams_message_header.set_reserved(RESERVED);
    application_ams_message_header.set_context_number(message_parameters.context_number);
    application_ams_message_header.set_message_subject_number(message_parameters.subject_number);
    application_ams_message_header.set_application_data_length(application_data_length);

    if checksum_flag {
        let checksum = match application_ams_message.computed_checksum() {
            Ok(checksum) => checksum,
            Err(application_ams_message_error) => return Err(ApplicationAmsMessageConstructionError::ApplicationAmsMessageError(application_ams_message_error)),
        };

        if let Err(application_ams_message_error) = application_ams_message.set_checksum(checksum) {
            return Err(ApplicationAmsMessageConstructionError::ApplicationAmsMessageError(application_ams_message_error));
        }
    }

    Ok(application_ams_message_end)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaAmsProcedureError<ManagementInformationBaseError> {
    InvalidLength,
    OutboxFull,
    PoolFull,
    InvalidDigitalSignatureLength,
    InvalidSupplementaryDataLength,
    InvalidDeliverySpecification,
    InvalidMetaAmsEndpointName,
    UnknownVenture,
    InvalidContinuumNumber,
    Inauthentic,
    ManagementInformationBaseError(ManagementInformationBaseError),
    SupplementaryDataError(SupplementaryDataError),
    MetaAmsProtocolDataUnitError(MetaAmsProtocolDataUnitError),
    MetaAmsProtocolDataUnitHeaderError(MetaAmsProtocolDataUnitHeaderError),
    ModuleStateError(ModuleStateError),
    AsynchronousMessageServiceError(AsynchronousMessageServiceError),
}

/// CCSDS 735.1-B-1 - 3.1.1 Summary of Primitives
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaAmsIndication {
    RegisterIndication(RegisterIndication),
    UnregisterIndication(UnregisterIndication),
    AssertInvitationIndication(AssertInvitationIndication),
    CancelInvitationIndication(CancelInvitationIndication),
    AssertSubscriptionIndication(AssertSubscriptionIndication),
    CancelSubscriptionIndication(CancelSubscriptionIndication),
    FaultIndication(FaultIndication),
    ModuleIsDeadIndication(ModuleIsDeadIndication),
    CeaseOperations,
    RestartRegistrar { venture_number: u8, unit_number: u16 },
}

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transmission<Address> {
    pub address: Address,
    pub start: usize,
    pub end: usize,
}

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
pub struct Outbox<'o, Address> {
    pub buffer: &'o mut [u8],
    pub length: usize,
    pub transmissions: &'o mut [Option<Transmission<Address>>],
    pub indications: &'o mut [Option<MetaAmsIndication>],
}

impl<'o, Address> Outbox<'o, Address> {
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn new(buffer: &'o mut [u8], transmissions: &'o mut [Option<Transmission<Address>>], indications: &'o mut [Option<MetaAmsIndication>]) -> Self {
        Self {
            buffer,
            length: 0,
            transmissions,
            indications,
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn clear(&mut self) {
        self.length = 0;
        self.transmissions.iter_mut().for_each(|transmission| *transmission = None);
        self.indications.iter_mut().for_each(|indication| *indication = None);
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn message(&self, start: usize, end: usize) -> &[u8] {
        match self.buffer.get(start..end) {
            Some(message) => message,
            None => &[],
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn store<ManagementInformationBaseError>(&mut self, message: &[u8]) -> Result<(usize, usize), MetaAmsProcedureError<ManagementInformationBaseError>> {
        let message_start = self.length;
        let message_end = message_start + message.len();

        match self.buffer.get_mut(message_start..message_end) {
            Some(field) => field.copy_from_slice(message),
            None => return Err(MetaAmsProcedureError::OutboxFull),
        }

        self.length = message_end;

        Ok((message_start, message_end))
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn transmit<ManagementInformationBaseError>(&mut self, address: Address, start: usize, end: usize) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        match self.transmissions.iter_mut().find(|transmission| transmission.is_none()) {
            Some(transmission) => {
                *transmission = Some(Transmission { address, start, end });

                Ok(())
            },
            None => Err(MetaAmsProcedureError::OutboxFull),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn indicate<ManagementInformationBaseError>(&mut self, indication: MetaAmsIndication) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        match self.indications.iter_mut().find(|entry| entry.is_none()) {
            Some(entry) => {
                *entry = Some(indication);

                Ok(())
            },
            None => Err(MetaAmsProcedureError::OutboxFull),
        }
    }
}

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetaAmsConfiguration<'c> {
    pub checksum_flag: bool,
    pub time_code_preamble_field: &'c [u8],
}

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetaAmsHeader {
    pub meta_ams_protocol_data_unit_type: MetaAmsProtocolDataUnitType,
    pub senders_venture_number: u8,
    pub senders_unit_number: u16,
    pub senders_role_number: u8,
    pub reference: u32,
}

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetaAmsMessage<'a> {
    pub meta_ams_header: MetaAmsHeader,
    pub supplementary_data: &'a [u8],
    pub meta_ams_protocol_data_unit: &'a [u8],
}

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
pub(crate) fn construct_meta_ams_protocol_data_unit<ManagementInformationBase: CommonManagementInformationBase, SupplementaryData: FnOnce(&mut [u8]) -> Result<usize, SupplementaryDataError>>(management_information_base: &ManagementInformationBase, meta_ams_configuration: &MetaAmsConfiguration<'_>, meta_ams_header: &MetaAmsHeader, now: Duration, supplementary_data: SupplementaryData, buffer: &mut [u8]) -> Result<usize, MetaAmsProcedureError<ManagementInformationBase::Error>> {
    let time_code_preamble_field_start = TIME_TAG_START;
    let time_code_preamble_field_end = time_code_preamble_field_start + meta_ams_configuration.time_code_preamble_field.len();

    match buffer.get_mut(time_code_preamble_field_start..time_code_preamble_field_end) {
        Some(field) => field.copy_from_slice(meta_ams_configuration.time_code_preamble_field),
        None => return Err(MetaAmsProcedureError::InvalidLength),
    }

    let time_code_preamble_field = match TimeCodePreambleField::new(meta_ams_configuration.time_code_preamble_field) {
        Ok(time_code_preamble_field) => time_code_preamble_field,
        Err(time_code_preamble_field_error) => return Err(MetaAmsProcedureError::MetaAmsProtocolDataUnitHeaderError(MetaAmsProtocolDataUnitHeaderError::CcsdsUnsegmentedTimeCodeError(CcsdsUnsegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error)))),
    };

    let basic_time_unit_start = time_code_preamble_field_end;
    let basic_time_unit_end = basic_time_unit_start + time_code_preamble_field.basic_time_unit_length();
    let fractional_time_unit_start = basic_time_unit_end;
    let fractional_time_unit_end = fractional_time_unit_start + time_code_preamble_field.fractional_time_unit_length();

    let time_specification_field = match buffer.get_mut(basic_time_unit_start..fractional_time_unit_end) {
        Some(time_specification_field) => time_specification_field,
        None => return Err(MetaAmsProcedureError::InvalidLength),
    };

    let (basic_time_unit, fractional_time_unit) = time_specification_field.split_at_mut(time_code_preamble_field.basic_time_unit_length());
    let seconds = now.as_secs().to_be_bytes();

    for (index, octet) in basic_time_unit.iter_mut().rev().enumerate() {
        *octet = match seconds.len().checked_sub(index + 1) {
            Some(seconds_index) => seconds[seconds_index],
            None => 0,
        };
    }

    let nanoseconds = u128::from(now.subsec_nanos());
    let fractional_time_unit_bits = 8 * fractional_time_unit.len();
    // $fraction = \lfloor nanoseconds \cdot 2^{bits} / 10^9 \rfloor$
    let fraction = (nanoseconds << fractional_time_unit_bits) / 1_000_000_000;
    let fraction = fraction.to_be_bytes();

    for (index, octet) in fractional_time_unit.iter_mut().rev().enumerate() {
        *octet = match fraction.len().checked_sub(index + 1) {
            Some(fraction_index) => fraction[fraction_index],
            None => 0,
        };
    }

    let meta_ams_protocol_data_unit_header_end = fractional_time_unit_end;
    let digital_signature_start = meta_ams_protocol_data_unit_header_end;

    let length_of_digital_signature = match buffer.get_mut(digital_signature_start..) {
        Some(field) => match management_information_base.digital_signature(field) {
            Ok(length_of_digital_signature) => length_of_digital_signature,
            Err(management_information_base_error) => return Err(MetaAmsProcedureError::ManagementInformationBaseError(management_information_base_error)),
        },
        None => return Err(MetaAmsProcedureError::InvalidLength),
    };

    let length_of_digital_signature = match u8::try_from(length_of_digital_signature) {
        Ok(length_of_digital_signature) => length_of_digital_signature,
        Err(_) => return Err(MetaAmsProcedureError::InvalidDigitalSignatureLength),
    };

    let supplementary_data_start = digital_signature_start + usize::from(length_of_digital_signature);

    let length_of_supplementary_data = match buffer.get_mut(supplementary_data_start..) {
        Some(field) => match supplementary_data(field) {
            Ok(length_of_supplementary_data) => length_of_supplementary_data,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        },
        None => return Err(MetaAmsProcedureError::InvalidLength),
    };

    let length_of_supplementary_data = match u16::try_from(length_of_supplementary_data) {
        Ok(length_of_supplementary_data) if length_of_supplementary_data <= LENGTH_OF_SUPPLEMENTARY_DATA_MAXIMUM => length_of_supplementary_data,
        _ => return Err(MetaAmsProcedureError::InvalidSupplementaryDataLength),
    };

    let supplementary_data_end = supplementary_data_start + usize::from(length_of_supplementary_data);
    let meta_ams_protocol_data_unit_end = if meta_ams_configuration.checksum_flag { supplementary_data_end + crate::protocol_data_unit::meta_ams_protocol_data_unit::CHECKSUM_LENGTH } else { supplementary_data_end };

    let meta_ams_protocol_data_unit_buffer = match buffer.get_mut(..meta_ams_protocol_data_unit_end) {
        Some(meta_ams_protocol_data_unit_buffer) => meta_ams_protocol_data_unit_buffer,
        None => return Err(MetaAmsProcedureError::InvalidLength),
    };

    let mut meta_ams_protocol_data_unit = match MetaAmsProtocolDataUnitMut::new(meta_ams_protocol_data_unit_buffer) {
        Ok(meta_ams_protocol_data_unit) => meta_ams_protocol_data_unit,
        Err(meta_ams_protocol_data_unit_error) => return Err(MetaAmsProcedureError::MetaAmsProtocolDataUnitError(meta_ams_protocol_data_unit_error)),
    };

    let mut meta_ams_protocol_data_unit_header = match meta_ams_protocol_data_unit.meta_ams_protocol_data_unit_header_mut() {
        Ok(meta_ams_protocol_data_unit_header) => meta_ams_protocol_data_unit_header,
        Err(meta_ams_protocol_data_unit_error) => return Err(MetaAmsProcedureError::MetaAmsProtocolDataUnitError(meta_ams_protocol_data_unit_error)),
    };

    if let Err(meta_ams_protocol_data_unit_header_error) = meta_ams_protocol_data_unit_header.set_version_number(VERSION_NUMBER_META_AMS) {
        return Err(MetaAmsProcedureError::MetaAmsProtocolDataUnitHeaderError(meta_ams_protocol_data_unit_header_error));
    }

    if let Err(meta_ams_protocol_data_unit_header_error) = meta_ams_protocol_data_unit_header.set_meta_ams_protocol_data_unit_type(meta_ams_header.meta_ams_protocol_data_unit_type) {
        return Err(MetaAmsProcedureError::MetaAmsProtocolDataUnitHeaderError(meta_ams_protocol_data_unit_header_error));
    }

    meta_ams_protocol_data_unit_header.set_checksum_flag(meta_ams_configuration.checksum_flag);
    meta_ams_protocol_data_unit_header.set_senders_venture_number(meta_ams_header.senders_venture_number);
    meta_ams_protocol_data_unit_header.set_senders_unit_number(meta_ams_header.senders_unit_number);
    meta_ams_protocol_data_unit_header.set_senders_role_number(meta_ams_header.senders_role_number);
    meta_ams_protocol_data_unit_header.set_length_of_digital_signature(length_of_digital_signature);
    meta_ams_protocol_data_unit_header.set_reference(meta_ams_header.reference);

    meta_ams_protocol_data_unit_header.set_length_of_supplementary_data(length_of_supplementary_data);

    if meta_ams_configuration.checksum_flag {
        let checksum = match meta_ams_protocol_data_unit.computed_checksum() {
            Ok(checksum) => checksum,
            Err(meta_ams_protocol_data_unit_error) => return Err(MetaAmsProcedureError::MetaAmsProtocolDataUnitError(meta_ams_protocol_data_unit_error)),
        };

        if let Err(meta_ams_protocol_data_unit_error) = meta_ams_protocol_data_unit.set_checksum(checksum) {
            return Err(MetaAmsProcedureError::MetaAmsProtocolDataUnitError(meta_ams_protocol_data_unit_error));
        }
    }

    Ok(meta_ams_protocol_data_unit_end)
}

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
pub(crate) fn store_meta_ams_protocol_data_unit<ManagementInformationBase: CommonManagementInformationBase, SupplementaryData: FnOnce(&mut [u8]) -> Result<usize, SupplementaryDataError>>(management_information_base: &ManagementInformationBase, meta_ams_configuration: &MetaAmsConfiguration<'_>, meta_ams_header: &MetaAmsHeader, now: Duration, supplementary_data: SupplementaryData, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(usize, usize), MetaAmsProcedureError<ManagementInformationBase::Error>> {
    let message_start = outbox.length;

    let message_length = match outbox.buffer.get_mut(message_start..) {
        Some(field) => match construct_meta_ams_protocol_data_unit(management_information_base, meta_ams_configuration, meta_ams_header, now, supplementary_data, field) {
            Ok(message_length) => message_length,
            Err(MetaAmsProcedureError::InvalidLength) => return Err(MetaAmsProcedureError::OutboxFull),
            Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
        },
        None => return Err(MetaAmsProcedureError::OutboxFull),
    };

    let message_end = message_start + message_length;

    outbox.length = message_end;

    Ok((message_start, message_end))
}

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
#[allow(clippy::too_many_arguments)]
pub(crate) fn transmit_meta_ams_protocol_data_unit<ManagementInformationBase: CommonManagementInformationBase, SupplementaryData: FnOnce(&mut [u8]) -> Result<usize, SupplementaryDataError>>(management_information_base: &ManagementInformationBase, meta_ams_configuration: &MetaAmsConfiguration<'_>, meta_ams_header: &MetaAmsHeader, now: Duration, supplementary_data: SupplementaryData, address: ManagementInformationBase::Address, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
    let (message_start, message_end) = match store_meta_ams_protocol_data_unit(management_information_base, meta_ams_configuration, meta_ams_header, now, supplementary_data, outbox) {
        Ok(range) => range,
        Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
    };

    outbox.transmit(address, message_start, message_end)
}

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
pub(crate) fn transmit_to_cell<Address: Clone, ManagementInformationBaseError>(registrar_state: &RegistrarState<'_, Address>, message_start: usize, message_end: usize, excluded_module_number: Option<u8>, to_registrars: bool, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
    for registered_module in registrar_state.registered_modules.iter().flatten() {
        if Some(registered_module.module_number) != excluded_module_number
            && let Err(meta_ams_procedure_error) = outbox.transmit(registered_module.address.clone(), message_start, message_end)
        {
            return Err(meta_ams_procedure_error);
        }
    }

    if to_registrars {
        for noted_registrar in registrar_state.noted_registrars.iter().flatten() {
            if let Err(meta_ams_procedure_error) = outbox.transmit(noted_registrar.address.clone(), message_start, message_end) {
                return Err(meta_ams_procedure_error);
            }
        }
    }

    Ok(())
}

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
pub(crate) fn copy_supplementary_data(supplementary_data: &[u8], buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
    match buffer.get_mut(..supplementary_data.len()) {
        Some(field) => {
            field.copy_from_slice(supplementary_data);

            Ok(supplementary_data.len())
        },
        None => Err(SupplementaryDataError::InvalidLength),
    }
}

/// CCSDS 735.1-B-1 - 4.1 General
pub fn receive_meta_ams_protocol_data_unit<'a, ManagementInformationBase: CommonManagementInformationBase>(management_information_base: &ManagementInformationBase, transport_service_data_unit: &'a [u8]) -> Result<MetaAmsMessage<'a>, MetaAmsProcedureError<ManagementInformationBase::Error>> {
    let meta_ams_protocol_data_unit = match MetaAmsProtocolDataUnit::new(transport_service_data_unit) {
        Ok(meta_ams_protocol_data_unit) => meta_ams_protocol_data_unit,
        Err(meta_ams_protocol_data_unit_error) => return Err(MetaAmsProcedureError::MetaAmsProtocolDataUnitError(meta_ams_protocol_data_unit_error)),
    };

    if let Err(meta_ams_protocol_data_unit_error) = meta_ams_protocol_data_unit.validate() {
        return Err(MetaAmsProcedureError::MetaAmsProtocolDataUnitError(meta_ams_protocol_data_unit_error));
    }

    let meta_ams_protocol_data_unit_header = match meta_ams_protocol_data_unit.meta_ams_protocol_data_unit_header() {
        Ok(meta_ams_protocol_data_unit_header) => meta_ams_protocol_data_unit_header,
        Err(meta_ams_protocol_data_unit_error) => return Err(MetaAmsProcedureError::MetaAmsProtocolDataUnitError(meta_ams_protocol_data_unit_error)),
    };

    let meta_ams_header = MetaAmsHeader {
        meta_ams_protocol_data_unit_type: meta_ams_protocol_data_unit_header.meta_ams_protocol_data_unit_type(),
        senders_venture_number: meta_ams_protocol_data_unit_header.senders_venture_number(),
        senders_unit_number: meta_ams_protocol_data_unit_header.senders_unit_number(),
        senders_role_number: meta_ams_protocol_data_unit_header.senders_role_number(),
        reference: meta_ams_protocol_data_unit_header.reference(),
    };

    let digital_signature_start = match MetaAmsProtocolDataUnitHeader::length(transport_service_data_unit) {
        Ok(meta_ams_protocol_data_unit_header_length) => meta_ams_protocol_data_unit_header_length,
        Err(meta_ams_protocol_data_unit_header_error) => return Err(MetaAmsProcedureError::MetaAmsProtocolDataUnitHeaderError(meta_ams_protocol_data_unit_header_error)),
    };

    let digital_signature_end = digital_signature_start + usize::from(meta_ams_protocol_data_unit_header.length_of_digital_signature());
    let supplementary_data_start = digital_signature_end;
    let supplementary_data_end = supplementary_data_start + usize::from(meta_ams_protocol_data_unit_header.length_of_supplementary_data());

    let (digital_signature, supplementary_data) = match (transport_service_data_unit.get(digital_signature_start..digital_signature_end), transport_service_data_unit.get(supplementary_data_start..supplementary_data_end)) {
        (Some(digital_signature), Some(supplementary_data)) => (digital_signature, supplementary_data),
        _ => return Err(MetaAmsProcedureError::InvalidLength),
    };

    if !management_information_base.is_authentic(meta_ams_header.senders_venture_number, meta_ams_header.senders_unit_number, meta_ams_header.senders_role_number, digital_signature) {
        return Err(MetaAmsProcedureError::Inauthentic);
    }

    Ok(MetaAmsMessage {
        meta_ams_header,
        supplementary_data,
        meta_ams_protocol_data_unit: transport_service_data_unit,
    })
}

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaAmsSource {
    Member(u8),
    Registrar,
    Other,
}

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
pub(crate) fn meta_ams_source<Address>(registrar_state: &RegistrarState<'_, Address>, meta_ams_header: &MetaAmsHeader) -> MetaAmsSource {
    if meta_ams_header.senders_venture_number != registrar_state.venture_number {
        return MetaAmsSource::Other;
    }

    if meta_ams_header.senders_unit_number != registrar_state.unit_number {
        return MetaAmsSource::Registrar;
    }

    let module_identifier = ModuleIdentifier::from(meta_ams_header.reference);

    if meta_ams_header.senders_role_number != 0 && module_identifier.unit_number == registrar_state.unit_number && module_identifier.role_number == meta_ams_header.senders_role_number && registrar_state.registered_module_index(module_identifier.module_number).is_some() {
        return MetaAmsSource::Member(module_identifier.module_number);
    }

    MetaAmsSource::Other
}

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
pub(crate) fn forward_meta_ams_protocol_data_unit<Address: Clone, ManagementInformationBaseError>(registrar_state: &RegistrarState<'_, Address>, meta_ams_protocol_data_unit: &[u8], excluded_module_number: Option<u8>, to_registrars: bool, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
    let (message_start, message_end) = match outbox.store(meta_ams_protocol_data_unit) {
        Ok(range) => range,
        Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
    };

    transmit_to_cell(registrar_state, message_start, message_end, excluded_module_number, to_registrars, outbox)
}

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
pub(crate) fn forward_by_source<Address: Clone, ManagementInformationBaseError>(registrar_state: &RegistrarState<'_, Address>, meta_ams_message: &MetaAmsMessage<'_>, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
    match meta_ams_source(registrar_state, &meta_ams_message.meta_ams_header) {
        MetaAmsSource::Member(module_number) => forward_meta_ams_protocol_data_unit(registrar_state, meta_ams_message.meta_ams_protocol_data_unit, Some(module_number), true, outbox),
        MetaAmsSource::Registrar => forward_meta_ams_protocol_data_unit(registrar_state, meta_ams_message.meta_ams_protocol_data_unit, None, false, outbox),
        MetaAmsSource::Other => Ok(()),
    }
}

/// CCSDS 735.1-B-1 - 4.2.5.5.8 Module Registration
pub(crate) fn noted_module_from_contact_summary<ManagementInformationBase: ModuleManagementInformationBase>(management_information_base: &ManagementInformationBase, unit_number: u16, module_number: u8, role_number: u8, contact_summary: &ContactSummary<'_>) -> Result<NotedModule<ManagementInformationBase::Address>, MetaAmsProcedureError<ManagementInformationBase::Error>> {
    if let Err(supplementary_data_error) = contact_summary.validate() {
        return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error));
    }

    let mut best_fit_delivery_points: [Option<ManagementInformationBase::Address>; NUMBER_OF_DELIVERY_VECTORS] = core::array::from_fn(|_| None);

    for delivery_vector in contact_summary.delivery_vector_list().delivery_vectors() {
        let best_fit_delivery_point = delivery_vector.delivery_point_names().find_map(|delivery_point_name| match DeliveryPointName::decode(delivery_point_name) {
            Ok(delivery_point_name) => management_information_base.delivery_point_address(delivery_point_name.transport_service_name, delivery_point_name.endpoint_name),
            Err(_) => None,
        });

        if let Some(entry) = best_fit_delivery_points.get_mut(usize::from(delivery_vector.delivery_vector_number())) {
            *entry = best_fit_delivery_point;
        }
    }

    Ok(NotedModule {
        unit_number,
        module_number,
        role_number,
        meta_ams_address: management_information_base.meta_ams_address(contact_summary.meta_ams_endpoint_name().meta_ams_endpoint_name()),
        best_fit_delivery_points,
    })
}

/// CCSDS 735.1-B-1 - 4.2.10.4 Subscription Assertion
pub(crate) fn note_subscription<ManagementInformationBase: ModuleManagementInformationBase>(management_information_base: &ManagementInformationBase, module_state: &mut ModuleState<'_, ManagementInformationBase::Address>, noted_subscription: NotedAssertion, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
    if let Err(module_state_error) = module_state.note_subscription(noted_subscription) {
        return Err(MetaAmsProcedureError::ModuleStateError(module_state_error));
    }

    let service_mode = match management_information_base.service_mode(noted_subscription.delivery_vector_number) {
        Some(service_mode) => service_mode,
        None => return Ok(()),
    };

    match AssertSubscriptionIndication::new(noted_subscription.asserting_module_number, noted_subscription.asserting_unit_number, noted_subscription.subject_number, service_mode, noted_subscription.priority, noted_subscription.flow_label, noted_subscription.continuum_number, noted_subscription.unit_number, noted_subscription.role_number) {
        Ok(assert_subscription_indication) => outbox.indicate(MetaAmsIndication::AssertSubscriptionIndication(assert_subscription_indication)),
        Err(asynchronous_message_service_error) => Err(MetaAmsProcedureError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
    }
}

/// CCSDS 735.1-B-1 - 4.2.12.4 Invitation Assertion
pub(crate) fn note_invitation<ManagementInformationBase: ModuleManagementInformationBase>(management_information_base: &ManagementInformationBase, module_state: &mut ModuleState<'_, ManagementInformationBase::Address>, noted_invitation: NotedAssertion, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
    if let Err(module_state_error) = module_state.note_invitation(noted_invitation) {
        return Err(MetaAmsProcedureError::ModuleStateError(module_state_error));
    }

    let service_mode = match management_information_base.service_mode(noted_invitation.delivery_vector_number) {
        Some(service_mode) => service_mode,
        None => return Ok(()),
    };

    match AssertInvitationIndication::new(noted_invitation.asserting_module_number, noted_invitation.asserting_unit_number, noted_invitation.subject_number, service_mode, noted_invitation.priority, noted_invitation.flow_label, noted_invitation.continuum_number, noted_invitation.unit_number, noted_invitation.role_number) {
        Ok(assert_invitation_indication) => outbox.indicate(MetaAmsIndication::AssertInvitationIndication(assert_invitation_indication)),
        Err(asynchronous_message_service_error) => Err(MetaAmsProcedureError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
    }
}

/// CCSDS 735.1-B-1 - 4.2.11.4 Subscription Cancellation
pub(crate) fn forget_subscription<Address, ManagementInformationBaseError>(module_state: &mut ModuleState<'_, Address>, noted_subscription: &NotedAssertion, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
    let forgotten_subscription = match module_state.forget_subscription(noted_subscription) {
        Some(forgotten_subscription) => forgotten_subscription,
        None => return Ok(()),
    };

    match CancelSubscriptionIndication::new(forgotten_subscription.asserting_module_number, forgotten_subscription.asserting_unit_number, forgotten_subscription.subject_number, forgotten_subscription.continuum_number, forgotten_subscription.unit_number, forgotten_subscription.role_number) {
        Ok(cancel_subscription_indication) => outbox.indicate(MetaAmsIndication::CancelSubscriptionIndication(cancel_subscription_indication)),
        Err(asynchronous_message_service_error) => Err(MetaAmsProcedureError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
    }
}

/// CCSDS 735.1-B-1 - 4.2.13.4 Invitation Cancellation
pub(crate) fn forget_invitation<Address, ManagementInformationBaseError>(module_state: &mut ModuleState<'_, Address>, noted_invitation: &NotedAssertion, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
    let forgotten_invitation = match module_state.forget_invitation(noted_invitation) {
        Some(forgotten_invitation) => forgotten_invitation,
        None => return Ok(()),
    };

    match CancelInvitationIndication::new(forgotten_invitation.asserting_module_number, forgotten_invitation.asserting_unit_number, forgotten_invitation.subject_number, forgotten_invitation.continuum_number, forgotten_invitation.unit_number, forgotten_invitation.role_number) {
        Ok(cancel_invitation_indication) => outbox.indicate(MetaAmsIndication::CancelInvitationIndication(cancel_invitation_indication)),
        Err(asynchronous_message_service_error) => Err(MetaAmsProcedureError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
    }
}

/// CCSDS 735.1-B-1 - 4.2.6.4 Unregistration
pub(crate) fn forget_module<Address, ManagementInformationBaseError>(module_state: &mut ModuleState<'_, Address>, unit_number: u16, module_number: u8, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
    if module_state.forget_module(unit_number, module_number).is_some()
        && let Err(meta_ams_procedure_error) = outbox.indicate(MetaAmsIndication::UnregisterIndication(UnregisterIndication::new(module_number, unit_number)))
    {
        return Err(meta_ams_procedure_error);
    }

    for index in 0..module_state.noted_invitations.len() {
        if let Some(noted_invitation) = module_state.noted_invitations[index]
            && noted_invitation.asserting_unit_number == unit_number
            && noted_invitation.asserting_module_number == module_number
            && let Err(meta_ams_procedure_error) = forget_invitation(module_state, &noted_invitation, outbox)
        {
            return Err(meta_ams_procedure_error);
        }
    }

    for index in 0..module_state.noted_subscriptions.len() {
        if let Some(noted_subscription) = module_state.noted_subscriptions[index]
            && noted_subscription.asserting_unit_number == unit_number
            && noted_subscription.asserting_module_number == module_number
            && let Err(meta_ams_procedure_error) = forget_subscription(module_state, &noted_subscription, outbox)
        {
            return Err(meta_ams_procedure_error);
        }
    }

    Ok(())
}

/// CCSDS 735.1-B-1 - 5.1.5.10 Subscription Assertion Structure
pub(crate) fn encode_subscription_assertion_structure(noted_subscription: &NotedAssertion, buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
    let field = match buffer.get_mut(..SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH) {
        Some(field) => field,
        None => return Err(SupplementaryDataError::InvalidLength),
    };

    let mut subscription_assertion_structure = match SubscriptionAssertionStructureMut::new(field) {
        Ok(subscription_assertion_structure) => subscription_assertion_structure,
        Err(supplementary_data_error) => return Err(supplementary_data_error),
    };

    subscription_assertion_structure.set_subject_number(noted_subscription.subject_number);

    if let Err(supplementary_data_error) = subscription_assertion_structure.set_reserved(0) {
        return Err(supplementary_data_error);
    }

    if let Err(supplementary_data_error) = subscription_assertion_structure.set_continuum_number(noted_subscription.continuum_number) {
        return Err(supplementary_data_error);
    }

    subscription_assertion_structure.set_unit_number(noted_subscription.unit_number);
    subscription_assertion_structure.set_role_number(noted_subscription.role_number);

    if let Err(supplementary_data_error) = subscription_assertion_structure.set_delivery_vector_number(noted_subscription.delivery_vector_number) {
        return Err(supplementary_data_error);
    }

    if let Err(supplementary_data_error) = subscription_assertion_structure.set_priority(noted_subscription.priority) {
        return Err(supplementary_data_error);
    }

    subscription_assertion_structure.set_flow_label(noted_subscription.flow_label);

    Ok(SUBSCRIPTION_ASSERTION_STRUCTURE_LENGTH)
}

/// CCSDS 735.1-B-1 - 5.1.5.11 Invitation Assertion Structure
pub(crate) fn encode_invitation_assertion_structure(noted_invitation: &NotedAssertion, buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
    let field = match buffer.get_mut(..INVITATION_ASSERTION_STRUCTURE_LENGTH) {
        Some(field) => field,
        None => return Err(SupplementaryDataError::InvalidLength),
    };

    let mut invitation_assertion_structure = match InvitationAssertionStructureMut::new(field) {
        Ok(invitation_assertion_structure) => invitation_assertion_structure,
        Err(supplementary_data_error) => return Err(supplementary_data_error),
    };

    invitation_assertion_structure.set_subject_number(noted_invitation.subject_number);

    if let Err(supplementary_data_error) = invitation_assertion_structure.set_reserved(0) {
        return Err(supplementary_data_error);
    }

    if let Err(supplementary_data_error) = invitation_assertion_structure.set_continuum_number(noted_invitation.continuum_number) {
        return Err(supplementary_data_error);
    }

    invitation_assertion_structure.set_unit_number(noted_invitation.unit_number);
    invitation_assertion_structure.set_role_number(noted_invitation.role_number);

    if let Err(supplementary_data_error) = invitation_assertion_structure.set_delivery_vector_number(noted_invitation.delivery_vector_number) {
        return Err(supplementary_data_error);
    }

    if let Err(supplementary_data_error) = invitation_assertion_structure.set_priority(noted_invitation.priority) {
        return Err(supplementary_data_error);
    }

    invitation_assertion_structure.set_flow_label(noted_invitation.flow_label);

    Ok(INVITATION_ASSERTION_STRUCTURE_LENGTH)
}

/// CCSDS 735.1-B-1 - 5.1.5.15 Module Status Structure
pub(crate) fn encode_module_status_structure<Address>(module_state: &ModuleState<'_, Address>, contact_summary: &[u8], buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
    let unit_number_start = 0;
    let unit_number_end = unit_number_start + UNIT_NUMBER_LENGTH;
    let module_number_start = unit_number_end;
    let module_number_end = module_number_start + MODULE_NUMBER_LENGTH;
    let role_number_start = module_number_end;
    let role_number_end = role_number_start + ROLE_NUMBER_LENGTH;
    let contact_summary_start = role_number_end;
    let contact_summary_end = contact_summary_start + contact_summary.len();

    match buffer.get_mut(unit_number_start..contact_summary_end) {
        Some(field) => {
            field[unit_number_start..unit_number_end].copy_from_slice(&module_state.unit_number.to_be_bytes());
            field[module_number_start..module_number_end].copy_from_slice(&[module_state.module_number]);
            field[role_number_start..role_number_end].copy_from_slice(&[module_state.role_number]);
            field[contact_summary_start..contact_summary_end].copy_from_slice(contact_summary);
        },
        None => return Err(SupplementaryDataError::InvalidLength),
    }

    let subscription_list_start = contact_summary_end;

    let subscription_list_end = match encode_own_assertions(module_state, module_state.noted_subscriptions, encode_subscription_assertion_structure, buffer, subscription_list_start) {
        Ok(subscription_list_end) => subscription_list_end,
        Err(supplementary_data_error) => return Err(supplementary_data_error),
    };

    let invitation_list_start = subscription_list_end;

    encode_own_assertions(module_state, module_state.noted_invitations, encode_invitation_assertion_structure, buffer, invitation_list_start)
}

/// CCSDS 735.1-B-1 - 5.1.5.12 Subscription List
fn encode_own_assertions<Address>(module_state: &ModuleState<'_, Address>, noted_assertions: &[Option<NotedAssertion>], encode_assertion_structure: fn(&NotedAssertion, &mut [u8]) -> Result<usize, SupplementaryDataError>, buffer: &mut [u8], list_start: usize) -> Result<usize, SupplementaryDataError> {
    let number_of_assertion_structures_start = list_start;
    let number_of_assertion_structures_end = number_of_assertion_structures_start + NUMBER_OF_ASSERTION_STRUCTURES_LENGTH;
    let mut number_of_assertion_structures = 0u16;
    let mut list_end = number_of_assertion_structures_end;

    for noted_assertion in noted_assertions.iter().flatten() {
        if noted_assertion.asserting_unit_number != module_state.unit_number || noted_assertion.asserting_module_number != module_state.module_number {
            continue;
        }

        let assertion_structure = match buffer.get_mut(list_end..) {
            Some(assertion_structure) => assertion_structure,
            None => return Err(SupplementaryDataError::InvalidLength),
        };

        match encode_assertion_structure(noted_assertion, assertion_structure) {
            Ok(assertion_structure_length) => list_end += assertion_structure_length,
            Err(supplementary_data_error) => return Err(supplementary_data_error),
        }

        number_of_assertion_structures = match number_of_assertion_structures.checked_add(1) {
            Some(number_of_assertion_structures) => number_of_assertion_structures,
            None => return Err(SupplementaryDataError::InvalidNumberOfEntries),
        };
    }

    match buffer.get_mut(number_of_assertion_structures_start..number_of_assertion_structures_end) {
        Some(field) => field.copy_from_slice(&number_of_assertion_structures.to_be_bytes()),
        None => return Err(SupplementaryDataError::InvalidLength),
    }

    Ok(list_end)
}

/// CCSDS 735.1-B-1 - 5.1.5.16 Module Status List
pub(crate) fn encode_module_status_list<Address>(module_state: &ModuleState<'_, Address>, contact_summary: &[u8], buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
    let number_of_module_status_structures_start = 0;
    let number_of_module_status_structures_end = number_of_module_status_structures_start + NUMBER_OF_MODULE_STATUS_STRUCTURES_LENGTH;

    match buffer.get_mut(number_of_module_status_structures_start..number_of_module_status_structures_end) {
        Some(field) => field.copy_from_slice(&1u32.to_be_bytes()),
        None => return Err(SupplementaryDataError::InvalidLength),
    }

    let module_status_structure_start = number_of_module_status_structures_end;

    match buffer.get_mut(module_status_structure_start..) {
        Some(field) => match encode_module_status_structure(module_state, contact_summary, field) {
            Ok(module_status_structure_length) => Ok(module_status_structure_start + module_status_structure_length),
            Err(supplementary_data_error) => Err(supplementary_data_error),
        },
        None => Err(SupplementaryDataError::InvalidLength),
    }
}

/// CCSDS 735.1-B-1 - 4.2.10.4 Subscription Assertion
#[allow(clippy::too_many_arguments)]
pub(crate) fn noted_assertion(module_identifier: ModuleIdentifier, subject_number: i16, continuum_number: u16, unit_number: u16, role_number: u8, delivery_vector_number: u8, priority: u8, flow_label: u8) -> NotedAssertion {
    NotedAssertion {
        asserting_unit_number: module_identifier.unit_number,
        asserting_module_number: module_identifier.module_number,
        subject_number,
        continuum_number,
        unit_number,
        role_number,
        delivery_vector_number,
        priority,
        flow_label,
    }
}

/// CCSDS 735.1-B-1 - 5.1.3 Meta-AMS Reference Values
pub(crate) fn own_module_identifier<Address>(module_state: &ModuleState<'_, Address>) -> ModuleIdentifier {
    ModuleIdentifier {
        module_number: module_state.module_number,
        unit_number: module_state.unit_number,
        role_number: module_state.role_number,
    }
}

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
pub(crate) fn module_header<Address>(meta_ams_protocol_data_unit_type: MetaAmsProtocolDataUnitType, meta_ams_module_state: &MetaAmsModuleState<'_, Address>, module_state: &ModuleState<'_, Address>, reference: u32) -> MetaAmsHeader {
    MetaAmsHeader {
        meta_ams_protocol_data_unit_type,
        senders_venture_number: meta_ams_module_state.venture_number,
        senders_unit_number: module_state.unit_number,
        senders_role_number: module_state.role_number,
        reference,
    }
}

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
pub(crate) fn registrar_header<Address>(meta_ams_protocol_data_unit_type: MetaAmsProtocolDataUnitType, registrar_state: &RegistrarState<'_, Address>, reference: u32) -> MetaAmsHeader {
    MetaAmsHeader {
        meta_ams_protocol_data_unit_type,
        senders_venture_number: registrar_state.venture_number,
        senders_unit_number: registrar_state.unit_number,
        senders_role_number: 0,
        reference,
    }
}

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
pub(crate) fn configuration_server_header(meta_ams_protocol_data_unit_type: MetaAmsProtocolDataUnitType, reference: u32) -> MetaAmsHeader {
    MetaAmsHeader {
        meta_ams_protocol_data_unit_type,
        senders_venture_number: 0,
        senders_unit_number: 0,
        senders_role_number: 0,
        reference,
    }
}

/// CCSDS 735.1-B-1 - 5.1.3 Meta-AMS Reference Values
pub(crate) fn no_supplementary_data(_buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
    Ok(0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteAmsProcedureError<ManagementInformationBaseError> {
    OutboxFull,
    InvalidLengthOfContent,
    RemoteAmsGatewayStateError(RemoteAmsGatewayStateError),
    EnvelopeHeaderError(EnvelopeHeaderError),
    ApplicationAmsMessageConstructionError(ApplicationAmsMessageConstructionError<ManagementInformationBaseError>),
}

/// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteAmsRequest {
    AssertSubscription(SubscriptionSpecification),
    CancelSubscription(SubscriptionSpecification),
    Send { unit_number: u16, module_number: u8, start: usize, end: usize },
}

/// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
pub struct RemoteAmsOutbox<'o, Neighbor> {
    pub buffer: &'o mut [u8],
    pub length: usize,
    pub transmissions: &'o mut [Option<Transmission<Neighbor>>],
    pub requests: &'o mut [Option<RemoteAmsRequest>],
}

impl<'o, Neighbor> RemoteAmsOutbox<'o, Neighbor> {
    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    pub fn new(buffer: &'o mut [u8], transmissions: &'o mut [Option<Transmission<Neighbor>>], requests: &'o mut [Option<RemoteAmsRequest>]) -> Self {
        Self {
            buffer,
            length: 0,
            transmissions,
            requests,
        }
    }

    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    pub fn clear(&mut self) {
        self.length = 0;
        self.transmissions.iter_mut().for_each(|transmission| *transmission = None);
        self.requests.iter_mut().for_each(|request| *request = None);
    }

    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    pub fn message(&self, start: usize, end: usize) -> &[u8] {
        match self.buffer.get(start..end) {
            Some(message) => message,
            None => &[],
        }
    }

    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    pub fn store<ManagementInformationBaseError>(&mut self, message: &[u8]) -> Result<(usize, usize), RemoteAmsProcedureError<ManagementInformationBaseError>> {
        let message_start = self.length;
        let message_end = message_start + message.len();

        match self.buffer.get_mut(message_start..message_end) {
            Some(field) => field.copy_from_slice(message),
            None => return Err(RemoteAmsProcedureError::OutboxFull),
        }

        self.length = message_end;

        Ok((message_start, message_end))
    }

    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    pub fn transmit<ManagementInformationBaseError>(&mut self, neighbor: Neighbor, start: usize, end: usize) -> Result<(), RemoteAmsProcedureError<ManagementInformationBaseError>> {
        match self.transmissions.iter_mut().find(|transmission| transmission.is_none()) {
            Some(transmission) => {
                *transmission = Some(Transmission { address: neighbor, start, end });

                Ok(())
            },
            None => Err(RemoteAmsProcedureError::OutboxFull),
        }
    }

    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    pub fn request<ManagementInformationBaseError>(&mut self, request: RemoteAmsRequest) -> Result<(), RemoteAmsProcedureError<ManagementInformationBaseError>> {
        match self.requests.iter_mut().find(|entry| entry.is_none()) {
            Some(entry) => {
                *entry = Some(request);

                Ok(())
            },
            None => Err(RemoteAmsProcedureError::OutboxFull),
        }
    }
}

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Envelope {
    pub control_code: ControlCode,
    pub continuum_number: u16,
    pub unit_number: u16,
    pub source_identifier_number: u8,
    pub destination_identifier_number: u8,
    pub subject_number: i16,
}

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub(crate) fn petition_envelope(control_code: ControlCode, subscription_specification: &SubscriptionSpecification) -> Envelope {
    Envelope {
        control_code,
        continuum_number: subscription_specification.continuum_number,
        unit_number: subscription_specification.unit_number,
        source_identifier_number: subscription_specification.role_number,
        destination_identifier_number: 0,
        subject_number: subscription_specification.subject_number,
    }
}

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub(crate) fn store_remote_ams_protocol_data_unit<Neighbor, ManagementInformationBaseError, Content: FnOnce(&mut [u8]) -> Result<usize, RemoteAmsProcedureError<ManagementInformationBaseError>>>(envelope: &Envelope, content: Content, outbox: &mut RemoteAmsOutbox<'_, Neighbor>) -> Result<(usize, usize), RemoteAmsProcedureError<ManagementInformationBaseError>> {
    let envelope_header_start = outbox.length;
    let envelope_header_end = envelope_header_start + ENVELOPE_HEADER_LENGTH;

    let (envelope_header_field, content_field) = match outbox.buffer.get_mut(envelope_header_start..) {
        Some(field) => match field.split_at_mut_checked(ENVELOPE_HEADER_LENGTH) {
            Some(fields) => fields,
            None => return Err(RemoteAmsProcedureError::OutboxFull),
        },
        None => return Err(RemoteAmsProcedureError::OutboxFull),
    };

    let content_length = match content(content_field) {
        Ok(content_length) => content_length,
        Err(remote_ams_procedure_error) => return Err(remote_ams_procedure_error),
    };

    let length_of_content = match u16::try_from(content_length) {
        Ok(length_of_content) => length_of_content,
        Err(_) => return Err(RemoteAmsProcedureError::InvalidLengthOfContent),
    };

    let mut envelope_header = match EnvelopeHeaderMut::new(envelope_header_field) {
        Ok(envelope_header) => envelope_header,
        Err(envelope_header_error) => return Err(RemoteAmsProcedureError::EnvelopeHeaderError(envelope_header_error)),
    };

    if let Err(envelope_header_error) = envelope_header.set_version_number(VERSION_NUMBER_REMOTE_AMS) {
        return Err(RemoteAmsProcedureError::EnvelopeHeaderError(envelope_header_error));
    }

    if let Err(envelope_header_error) = envelope_header.set_first_reserved(FIRST_RESERVED) {
        return Err(RemoteAmsProcedureError::EnvelopeHeaderError(envelope_header_error));
    }

    if let Err(envelope_header_error) = envelope_header.set_control_code(envelope.control_code) {
        return Err(RemoteAmsProcedureError::EnvelopeHeaderError(envelope_header_error));
    }

    if let Err(envelope_header_error) = envelope_header.set_second_reserved(SECOND_RESERVED) {
        return Err(RemoteAmsProcedureError::EnvelopeHeaderError(envelope_header_error));
    }

    if let Err(envelope_header_error) = envelope_header.set_continuum_number(envelope.continuum_number) {
        return Err(RemoteAmsProcedureError::EnvelopeHeaderError(envelope_header_error));
    }

    envelope_header.set_unit_number(envelope.unit_number);
    envelope_header.set_source_identifier_number(envelope.source_identifier_number);
    envelope_header.set_destination_identifier_number(envelope.destination_identifier_number);
    envelope_header.set_subject_number(envelope.subject_number);
    envelope_header.set_length_of_content(length_of_content);

    let remote_ams_protocol_data_unit_end = envelope_header_end + content_length;

    outbox.length = remote_ams_protocol_data_unit_end;

    Ok((envelope_header_start, remote_ams_protocol_data_unit_end))
}

/// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
pub(crate) fn transmit_to_neighbors<Neighbor: Clone + PartialEq, ManagementInformationBaseError>(remote_ams_gateway_state: &RemoteAmsGatewayState<'_, Neighbor>, neighbor_set: u64, start: usize, end: usize, outbox: &mut RemoteAmsOutbox<'_, Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBaseError>> {
    for (index, entry) in remote_ams_gateway_state.known_neighbors.iter().enumerate() {
        if let Some(known_neighbor) = entry
            && neighbor_set & neighbor_bit(index) != 0
            && let Err(remote_ams_procedure_error) = outbox.transmit(known_neighbor.neighbor.clone(), start, end)
        {
            return Err(remote_ams_procedure_error);
        }
    }

    Ok(())
}

/// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
pub(crate) fn forward_to_neighbors<Neighbor: Clone + PartialEq, ManagementInformationBaseError>(remote_ams_gateway_state: &RemoteAmsGatewayState<'_, Neighbor>, neighbor_set: u64, remote_ams_protocol_data_unit: &[u8], outbox: &mut RemoteAmsOutbox<'_, Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBaseError>> {
    if neighbor_set == 0 {
        return Ok(());
    }

    let (start, end) = match outbox.store(remote_ams_protocol_data_unit) {
        Ok(range) => range,
        Err(remote_ams_procedure_error) => return Err(remote_ams_procedure_error),
    };

    transmit_to_neighbors(remote_ams_gateway_state, neighbor_set, start, end, outbox)
}

/// CCSDS 735.1-B-1 - 4.4.3 Petition Assertion and Cancellation
pub(crate) fn transmit_petition<Neighbor: Clone + PartialEq, ManagementInformationBaseError>(remote_ams_gateway_state: &RemoteAmsGatewayState<'_, Neighbor>, petition_index: usize, control_code: ControlCode, neighbor_set: u64, outbox: &mut RemoteAmsOutbox<'_, Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBaseError>> {
    let subscription_specification = match remote_ams_gateway_state.petitions.get(petition_index) {
        Some(Some(petition)) => petition.subscription_specification,
        _ => return Ok(()),
    };

    if neighbor_set == 0 {
        return Ok(());
    }

    let (start, end) = match store_remote_ams_protocol_data_unit(&petition_envelope(control_code, &subscription_specification), |_| Ok(0), outbox) {
        Ok(range) => range,
        Err(remote_ams_procedure_error) => return Err(remote_ams_procedure_error),
    };

    transmit_to_neighbors(remote_ams_gateway_state, neighbor_set, start, end, outbox)
}

/// CCSDS 735.1-B-1 - 4.4.3.2 Asserting a Petition
pub(crate) fn assert_petition<Neighbor: Clone + PartialEq, ManagementInformationBaseError>(remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, Neighbor>, petition_index: usize, outbox: &mut RemoteAmsOutbox<'_, Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBaseError>> {
    let assertion_set = remote_ams_gateway_state.assertion_set(petition_index);

    if let Err(remote_ams_procedure_error) = transmit_petition(remote_ams_gateway_state, petition_index, ControlCode::PetitionAssertion, assertion_set, outbox) {
        return Err(remote_ams_procedure_error);
    }

    if let Some(Some(petition)) = remote_ams_gateway_state.petitions.get_mut(petition_index) {
        petition.source_gateway_set |= assertion_set;
    }

    Ok(())
}

/// CCSDS 735.1-B-1 - 4.4.3.4 Canceling a Petition
pub(crate) fn cancel_petition<Neighbor: Clone + PartialEq, ManagementInformationBaseError>(remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, Neighbor>, petition_index: usize, outbox: &mut RemoteAmsOutbox<'_, Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBaseError>> {
    let cancellation_set = remote_ams_gateway_state.cancellation_set(petition_index);

    if let Err(remote_ams_procedure_error) = transmit_petition(remote_ams_gateway_state, petition_index, ControlCode::PetitionCancellation, cancellation_set, outbox) {
        return Err(remote_ams_procedure_error);
    }

    if let Some(Some(petition)) = remote_ams_gateway_state.petitions.get_mut(petition_index) {
        petition.source_gateway_set &= !cancellation_set;
    }

    Ok(())
}

/// CCSDS 735.1-B-1 - 4.4.7 Cancellation Replication
pub(crate) fn replicate_cancellation<Neighbor: Clone + PartialEq, ManagementInformationBaseError>(local_continuum_number: u16, network_configuration: NetworkConfiguration, remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, Neighbor>, neighbor_index: usize, subscription_specification: &SubscriptionSpecification, outbox: &mut RemoteAmsOutbox<'_, Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBaseError>> {
    let bit = neighbor_bit(neighbor_index);

    if let Some(petition_index) = remote_ams_gateway_state.petition_index(subscription_specification)
        && let Some(petition) = &mut remote_ams_gateway_state.petitions[petition_index]
    {
        let destination_gateway_set_was_non_empty = petition.destination_gateway_set != 0;

        petition.destination_gateway_set &= !bit;

        if destination_gateway_set_was_non_empty
            && petition.destination_gateway_set == 0
            && (subscription_specification.continuum_number == local_continuum_number || subscription_specification.continuum_number == CONTINUUM_NUMBER_ALL_CONTINUA)
            && let Err(remote_ams_procedure_error) = outbox.request(RemoteAmsRequest::CancelSubscription(*subscription_specification))
        {
            return Err(remote_ams_procedure_error);
        }
    }

    let neighbor_continuum_number = match remote_ams_gateway_state.known_neighbors.get(neighbor_index) {
        Some(Some(known_neighbor)) => Some(known_neighbor.continuum_number),
        _ => None,
    };

    if let Some(neighbor_continuum_number) = neighbor_continuum_number
        && subscription_specification.subject_number == pseudo_subject_number(neighbor_continuum_number)
    {
        for petition in remote_ams_gateway_state.petitions.iter_mut().flatten() {
            petition.destination_gateway_set &= !bit;
            petition.source_gateway_set &= !bit;
        }
    }

    for petition_index in 0..remote_ams_gateway_state.petitions.len() {
        if remote_ams_gateway_state.petitions[petition_index].is_some()
            && !remote_ams_gateway_state.is_assertable(petition_index, network_configuration)
            && let Err(remote_ams_procedure_error) = cancel_petition(remote_ams_gateway_state, petition_index, outbox)
        {
            return Err(remote_ams_procedure_error);
        }
    }

    remote_ams_gateway_state.release_petitions();

    Ok(())
}

/// CCSDS 735.1-B-1 - 4.4.9.3 Forwarding of Published Messages via RAMS
pub(crate) fn is_satisfied<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase>(management_information_base: &ManagementInformationBase, subscription_specification: &SubscriptionSpecification, subject_number: i16, source_continuum_number: u16, source_unit_number: u16, source_role_number: u8) -> bool {
    (subscription_specification.subject_number == subject_number || subscription_specification.subject_number == SUBJECT_NUMBER_ALL_SUBJECTS) && domain_includes(management_information_base, subscription_specification.continuum_number, subscription_specification.unit_number, subscription_specification.role_number, source_continuum_number, source_unit_number, source_role_number)
}

/// CCSDS 735.1-B-1 - 4.4.10.3 Forwarding from Neighbors
#[allow(clippy::too_many_arguments)]
pub(crate) fn has_applicable_invitation<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase>(management_information_base: &ManagementInformationBase, remote_ams_gateway_state: &RemoteAmsGatewayState<'_, ManagementInformationBase::Neighbor>, unit_number: u16, module_number: u8, subject_number: i16, source_continuum_number: u16, source_unit_number: u16, source_role_number: u8) -> bool {
    remote_ams_gateway_state.noted_invitations.iter().flatten().any(|noted_invitation| {
        noted_invitation.asserting_unit_number == unit_number
            && noted_invitation.asserting_module_number == module_number
            && (noted_invitation.subject_number == subject_number || noted_invitation.subject_number == SUBJECT_NUMBER_ALL_SUBJECTS)
            && domain_includes(management_information_base, noted_invitation.continuum_number, noted_invitation.unit_number, noted_invitation.role_number, source_continuum_number, source_unit_number, source_role_number)
    })
}

#[cfg(test)]
pub(crate) mod test {
    use core::time::Duration;

    use crate::function::Destination;
    use crate::function::MessageParameters;
    use crate::function::MetaAmsConfiguration;
    use crate::function::MetaAmsHeader;
    use crate::function::MetaAmsIndication;
    use crate::function::MetaAmsMessage;
    use crate::function::Outbox;
    use crate::function::Transmission;
    use crate::function::construct_meta_ams_protocol_data_unit;
    use crate::function::copy_supplementary_data;
    use crate::function::meta_ams_module_state::RegistrationState;
    use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
    use crate::function::module_state::module_state::ModuleState;
    use crate::function::receive_meta_ams_protocol_data_unit;
    use crate::function::registrar_state::NotedRegistrar;
    use crate::function::registrar_state::RegisteredModule;
    use crate::function::registrar_state::RegistrarStatus;
    use crate::function::registrar_state::registrar_state::RegistrarState;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::delivery_point_name::DeliveryPointName;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::delivery_vector::DeliveryVector;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::meta_ams_endpoint_name::MetaAmsEndpointName;
    use crate::function::applicable_assertion;
    use crate::function::construct_application_ams_message;
    use crate::function::domain_includes;
    use crate::function::management_information_base::CommonManagementInformationBase;
    use crate::function::management_information_base::ConfigurationServerManagementInformationBase;
    use crate::function::management_information_base::ModuleManagementInformationBase;
    use crate::function::management_information_base::RegistrarManagementInformationBase;
    use crate::function::module_state::NotedAssertion;
    use crate::function::module_state::NotedModule;
    use crate::protocol_data_unit::application_ams_message::application_ams_message::ApplicationAmsMessage;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;
    use crate::service::asynchronous_message_service::DeliveryPointSpecification;
    use crate::service::asynchronous_message_service::Diligence;
    use crate::service::asynchronous_message_service::Sequence;
    use crate::service::asynchronous_message_service::ServiceMode;
    use crate::function::Envelope;
    use crate::function::RemoteAmsOutbox;
    use crate::function::RemoteAmsRequest;
    use crate::function::store_remote_ams_protocol_data_unit;
    use crate::function::management_information_base::RemoteAmsGatewayManagementInformationBase;
    use crate::function::remote_ams_gateway_state::DestinationModule;
    use crate::function::remote_ams_gateway_state::KnownNeighbor;
    use crate::function::remote_ams_gateway_state::NetworkConfiguration;
    use crate::function::remote_ams_gateway_state::NotedModuleRole;
    use crate::function::remote_ams_gateway_state::Petition;
    use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::RemoteAmsGatewayState;
    use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::declaration_petition_specification;
    use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::neighbor_bit;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnit;

    pub(crate) const LOCAL_CONTINUUM_NUMBER: u16 = 1;
    pub(crate) const RESTRICTED_SUBJECT_NUMBER: i16 = 99;
    pub(crate) const AUTHORIZED_ROLE_NUMBER: u8 = 9;
    pub(crate) const VENTURE_NUMBER: u8 = 4;
    pub(crate) const SINGLE_CELL_VENTURE_NUMBER: u8 = 5;
    pub(crate) const TEST_META_AMS_CONFIGURATION: MetaAmsConfiguration<'static> = MetaAmsConfiguration {
        checksum_flag: false,
        time_code_preamble_field: &[0b0001_0000],
    };

    pub(crate) struct TestOutbox {
        pub(crate) buffer: [u8; 2048],
        pub(crate) transmissions: [Option<Transmission<u32>>; 16],
        pub(crate) indications: [Option<MetaAmsIndication>; 16],
    }

    impl TestOutbox {
        pub(crate) fn new() -> Self {
            Self {
                buffer: [0u8; 2048],
                transmissions: [const { None }; 16],
                indications: [None; 16],
            }
        }

        pub(crate) fn outbox(&mut self) -> Outbox<'_, u32> {
            Outbox::new(&mut self.buffer, &mut self.transmissions, &mut self.indications)
        }
    }

    pub(crate) fn transmitted<'o>(outbox: &'o Outbox<'_, u32>, index: usize) -> (u32, MetaAmsMessage<'o>) {
        let transmission = outbox.transmissions.iter().flatten().nth(index).unwrap();

        (transmission.address, receive_meta_ams_protocol_data_unit(&TestManagementInformationBase, outbox.message(transmission.start, transmission.end)).unwrap())
    }

    pub(crate) fn transmission_count(outbox: &Outbox<'_, u32>) -> usize {
        outbox.transmissions.iter().flatten().count()
    }

    pub(crate) fn indications<'o>(outbox: &'o Outbox<'_, u32>) -> impl Iterator<Item = &'o MetaAmsIndication> {
        outbox.indications.iter().flatten()
    }

    pub(crate) struct TestMessage {
        pub(crate) buffer: [u8; 512],
        pub(crate) length: usize,
    }

    impl TestMessage {
        pub(crate) fn new(meta_ams_protocol_data_unit_type: MetaAmsProtocolDataUnitType, senders_venture_number: u8, senders_unit_number: u16, senders_role_number: u8, reference: u32, supplementary_data: &[u8]) -> Self {
            let meta_ams_header = MetaAmsHeader {
                meta_ams_protocol_data_unit_type,
                senders_venture_number,
                senders_unit_number,
                senders_role_number,
                reference,
            };
            let mut buffer = [0u8; 512];
            let length = construct_meta_ams_protocol_data_unit(&TestManagementInformationBase, &TEST_META_AMS_CONFIGURATION, &meta_ams_header, Duration::ZERO, |field| copy_supplementary_data(supplementary_data, field), &mut buffer).unwrap();

            Self { buffer, length }
        }

        pub(crate) fn message(&self) -> MetaAmsMessage<'_> {
            receive_meta_ams_protocol_data_unit(&TestManagementInformationBase, &self.buffer[..self.length]).unwrap()
        }
    }

    pub(crate) fn contact_summary(meta_ams_endpoint_name: &[u8], endpoint_name: &[u8], buffer: &mut [u8]) -> usize {
        let delivery_vector_list_start = MetaAmsEndpointName::encode(meta_ams_endpoint_name, buffer).unwrap();
        let delivery_vector_start = delivery_vector_list_start + 1;
        let delivery_point_name = DeliveryPointName::new(b"udp", endpoint_name).unwrap();

        buffer[delivery_vector_list_start] = 1;

        delivery_vector_start + DeliveryVector::encode(1, &[delivery_point_name], &mut buffer[delivery_vector_start..]).unwrap()
    }

    pub(crate) struct ModulePools {
        pub(crate) noted_modules: [Option<NotedModule<u32>>; 4],
        pub(crate) noted_subscriptions: [Option<NotedAssertion>; 4],
        pub(crate) noted_invitations: [Option<NotedAssertion>; 4],
        pub(crate) contact_summary: [u8; 64],
    }

    impl ModulePools {
        pub(crate) fn new() -> Self {
            Self {
                noted_modules: [const { None }; 4],
                noted_subscriptions: [None; 4],
                noted_invitations: [None; 4],
                contact_summary: [0u8; 64],
            }
        }

        pub(crate) fn states(&mut self, module_number: u8, registrar_address: Option<u32>) -> (ModuleState<'_, u32>, MetaAmsModuleState<'_, u32>) {
            let contact_summary_length = contact_summary(b"host:21", b"host:31", &mut self.contact_summary);
            let mut meta_ams_module_state = MetaAmsModuleState::new(&mut self.contact_summary);

            meta_ams_module_state.venture_number = VENTURE_NUMBER;
            meta_ams_module_state.registrar_address = registrar_address;
            meta_ams_module_state.contact_summary_length = contact_summary_length;
            meta_ams_module_state.registration_state = RegistrationState::Registered;

            (ModuleState::new(0, module_number, 3, &mut self.noted_modules, &mut self.noted_subscriptions, &mut self.noted_invitations, &mut []), meta_ams_module_state)
        }
    }

    pub(crate) struct TestRegistrarPools {
        pub(crate) registered_modules: [Option<RegisteredModule<u32>>; 3],
        pub(crate) noted_registrars: [Option<NotedRegistrar<u32>>; 2],
    }

    impl TestRegistrarPools {
        pub(crate) fn new() -> Self {
            Self {
                registered_modules: [const { None }; 3],
                noted_registrars: [const { None }; 2],
            }
        }

        pub(crate) fn registrar_state(&mut self) -> RegistrarState<'_, u32> {
            let mut registrar_state = RegistrarState::new(VENTURE_NUMBER, 0, b"host:20", &mut self.registered_modules, &mut self.noted_registrars, Duration::ZERO);

            registrar_state.status = RegistrarStatus::Running;

            registrar_state
        }
    }

    pub(crate) fn registered_module(module_number: u8) -> Option<RegisteredModule<u32>> {
        Some(RegisteredModule {
            module_number,
            role_number: 3,
            address: 20 + u32::from(module_number),
            heartbeat_received: Duration::ZERO,
        })
    }

    pub(crate) struct TestManagementInformationBase;

    pub(crate) const CONFIGURATION_SERVER_ADDRESSES: [u32; 2] = [10, 11];

    pub(crate) const DELIVERY_SPECIFICATION: [DeliveryPointSpecification<'static>; 2] = [
        DeliveryPointSpecification {
            transport_service_name: b"udp",
            transport_service_endpoint_specification: b"@:9",
        },
        DeliveryPointSpecification {
            transport_service_name: b"tcp",
            transport_service_endpoint_specification: b"@:8",
        },
    ];

    pub(crate) const ASSURED: ServiceMode = ServiceMode { sequence: Sequence::TransmissionOrder, diligence: Diligence::Assured };
    pub(crate) const BEST_EFFORT: ServiceMode = ServiceMode { sequence: Sequence::ArrivalOrder, diligence: Diligence::BestEffort };

    pub(crate) fn endpoint_number(endpoint_name: &[u8]) -> Option<u32> {
        let number_start = match endpoint_name.iter().position(|octet| *octet == b':') {
            Some(separator_index) => separator_index + 1,
            None => return None,
        };

        let mut number = 0u32;

        for octet in &endpoint_name[number_start..] {
            if !octet.is_ascii_digit() {
                return None;
            }

            number = number * 10 + u32::from(octet - b'0');
        }

        Some(number)
    }

    impl CommonManagementInformationBase for TestManagementInformationBase {
        type Address = u32;
        type Error = ();

        fn local_continuum_number(&self) -> u16 {
            LOCAL_CONTINUUM_NUMBER
        }

        fn configuration_server_response_interval(&self) -> Duration {
            Duration::from_secs(5)
        }

        fn registrar_response_interval(&self) -> Duration {
            Duration::from_secs(5)
        }

        fn registrar_heartbeat_interval(&self) -> Duration {
            Duration::from_secs(10)
        }

        fn missing_heartbeat_limit(&self) -> u32 {
            3
        }

        fn configuration_server_addresses(&self) -> &[u32] {
            &CONFIGURATION_SERVER_ADDRESSES
        }

        fn meta_ams_address(&self, meta_ams_endpoint_name: &[u8]) -> Option<u32> {
            endpoint_number(meta_ams_endpoint_name)
        }

        fn digital_signature(&self, _buffer: &mut [u8]) -> Result<usize, Self::Error> {
            Ok(0)
        }

        fn is_authentic(&self, _senders_venture_number: u8, _senders_unit_number: u16, _senders_role_number: u8, digital_signature: &[u8]) -> bool {
            digital_signature.is_empty()
        }
    }

    impl ModuleManagementInformationBase for TestManagementInformationBase {
        fn unit_contains(&self, containing_unit_number: u16, contained_unit_number: u16) -> bool {
            containing_unit_number == 0 || containing_unit_number == contained_unit_number
        }

        fn is_authorized_sender(&self, subject_number: i16, role_number: Option<u8>) -> bool {
            subject_number != RESTRICTED_SUBJECT_NUMBER || role_number == Some(AUTHORIZED_ROLE_NUMBER)
        }

        fn is_authorized_receiver(&self, subject_number: i16, role_number: Option<u8>) -> bool {
            subject_number != RESTRICTED_SUBJECT_NUMBER || role_number == Some(AUTHORIZED_ROLE_NUMBER)
        }

        fn encode_application_data(&self, _subject_number: i16, application_data: &[u8], buffer: &mut [u8]) -> Result<usize, Self::Error> {
            match buffer.get_mut(..application_data.len()) {
                Some(field) => {
                    field.copy_from_slice(application_data);

                    Ok(application_data.len())
                },
                None => Err(()),
            }
        }

        fn decode_application_data(&self, subject_number: i16, application_data: &[u8], buffer: &mut [u8]) -> Result<usize, Self::Error> {
            self.encode_application_data(subject_number, application_data, buffer)
        }

        fn venture_number(&self, application_name: &[u8], authority_name: &[u8]) -> Option<u8> {
            if application_name == b"application" && authority_name == b"authority" { Some(VENTURE_NUMBER) } else { None }
        }

        fn primary_transport_service_name(&self) -> &[u8] {
            b"udp"
        }

        fn default_meta_ams_delivery_point_specification(&self) -> &[u8] {
            b"@:1"
        }

        fn default_delivery_specification(&self) -> &[DeliveryPointSpecification<'_>] {
            &DELIVERY_SPECIFICATION
        }

        fn endpoint_name(&self, _transport_service_name: &[u8], transport_service_endpoint_specification: &[u8], buffer: &mut [u8]) -> Result<usize, Self::Error> {
            let endpoint_specification = match transport_service_endpoint_specification.strip_prefix(b"@") {
                Some(port) => port,
                None => transport_service_endpoint_specification,
            };
            let host_end = 4;
            let endpoint_name_end = host_end + endpoint_specification.len();

            match buffer.get_mut(..endpoint_name_end) {
                Some(field) => {
                    field[..host_end].copy_from_slice(b"host");
                    field[host_end..endpoint_name_end].copy_from_slice(endpoint_specification);

                    Ok(endpoint_name_end)
                },
                None => Err(()),
            }
        }

        fn transport_service_mode(&self, transport_service_name: &[u8]) -> Option<ServiceMode> {
            match transport_service_name {
                b"tcp" => Some(ASSURED),
                b"udp" => Some(BEST_EFFORT),
                _ => None,
            }
        }

        fn delivery_vector_number(&self, service_mode: ServiceMode) -> u8 {
            if service_mode == ASSURED { 2 } else { 1 }
        }

        fn service_mode(&self, delivery_vector_number: u8) -> Option<ServiceMode> {
            match delivery_vector_number {
                1 => Some(BEST_EFFORT),
                2 => Some(ASSURED),
                _ => None,
            }
        }

        fn delivery_point_address(&self, transport_service_name: &[u8], endpoint_name: &[u8]) -> Option<u32> {
            match transport_service_name {
                b"udp" | b"tcp" => endpoint_number(endpoint_name),
                _ => None,
            }
        }
    }

    impl RegistrarManagementInformationBase for TestManagementInformationBase {
        fn resynchronization_interval(&self) -> Duration {
            Duration::from_secs(60)
        }
    }

    impl ConfigurationServerManagementInformationBase for TestManagementInformationBase {
        fn is_known_cell(&self, venture_number: u8, unit_number: u16) -> bool {
            (venture_number == VENTURE_NUMBER && unit_number <= 1) || (venture_number == SINGLE_CELL_VENTURE_NUMBER && unit_number == 0)
        }

        fn number_of_cells(&self, venture_number: u8) -> usize {
            if venture_number == VENTURE_NUMBER { 2 } else { 1 }
        }
    }

    pub(crate) fn noted_module(unit_number: u16, module_number: u8, role_number: u8) -> NotedModule<u32> {
        let mut best_fit_delivery_points = [None; 16];

        best_fit_delivery_points[1] = Some(u32::from(module_number) * 100);

        NotedModule {
            unit_number,
            module_number,
            role_number,
            meta_ams_address: None,
            best_fit_delivery_points,
        }
    }

    pub(crate) fn noted_assertion(asserting_module_number: u8, subject_number: i16) -> NotedAssertion {
        NotedAssertion {
            asserting_unit_number: 0,
            asserting_module_number,
            subject_number,
            continuum_number: 0,
            unit_number: 0,
            role_number: 0,
            delivery_vector_number: 1,
            priority: 4,
            flow_label: 6,
        }
    }

    pub(crate) const FIRST_NEIGHBOR: u32 = 40;
    pub(crate) const FIRST_NEIGHBOR_CONTINUUM_NUMBER: u16 = 2;
    pub(crate) const SECOND_NEIGHBOR: u32 = 50;
    pub(crate) const SECOND_NEIGHBOR_CONTINUUM_NUMBER: u16 = 3;
    pub(crate) const GATEWAY_MODULE_NUMBER: u8 = 9;
    pub(crate) const TEST_KNOWN_NEIGHBORS: [KnownNeighbor<u32>; 2] = [KnownNeighbor { neighbor: FIRST_NEIGHBOR, continuum_number: FIRST_NEIGHBOR_CONTINUUM_NUMBER }, KnownNeighbor { neighbor: SECOND_NEIGHBOR, continuum_number: SECOND_NEIGHBOR_CONTINUUM_NUMBER }];
    pub(crate) const MESH: TestRemoteAmsManagementInformationBase = TestRemoteAmsManagementInformationBase { local_continuum_number: LOCAL_CONTINUUM_NUMBER, network_configuration: NetworkConfiguration::Mesh, known_neighbors: &TEST_KNOWN_NEIGHBORS };
    pub(crate) const TREE: TestRemoteAmsManagementInformationBase = TestRemoteAmsManagementInformationBase { local_continuum_number: LOCAL_CONTINUUM_NUMBER, network_configuration: NetworkConfiguration::Tree, known_neighbors: &TEST_KNOWN_NEIGHBORS };

    #[derive(Debug, Clone, Copy)]
    pub(crate) struct TestRemoteAmsManagementInformationBase {
        pub(crate) local_continuum_number: u16,
        pub(crate) network_configuration: NetworkConfiguration,
        pub(crate) known_neighbors: &'static [KnownNeighbor<u32>],
    }

    impl CommonManagementInformationBase for TestRemoteAmsManagementInformationBase {
        type Address = u32;
        type Error = ();

        fn local_continuum_number(&self) -> u16 {
            self.local_continuum_number
        }

        fn configuration_server_response_interval(&self) -> Duration {
            TestManagementInformationBase.configuration_server_response_interval()
        }

        fn registrar_response_interval(&self) -> Duration {
            TestManagementInformationBase.registrar_response_interval()
        }

        fn registrar_heartbeat_interval(&self) -> Duration {
            TestManagementInformationBase.registrar_heartbeat_interval()
        }

        fn missing_heartbeat_limit(&self) -> u32 {
            TestManagementInformationBase.missing_heartbeat_limit()
        }

        fn configuration_server_addresses(&self) -> &[u32] {
            &[10, 11]
        }

        fn meta_ams_address(&self, meta_ams_endpoint_name: &[u8]) -> Option<u32> {
            TestManagementInformationBase.meta_ams_address(meta_ams_endpoint_name)
        }

        fn digital_signature(&self, buffer: &mut [u8]) -> Result<usize, Self::Error> {
            TestManagementInformationBase.digital_signature(buffer)
        }

        fn is_authentic(&self, senders_venture_number: u8, senders_unit_number: u16, senders_role_number: u8, digital_signature: &[u8]) -> bool {
            TestManagementInformationBase.is_authentic(senders_venture_number, senders_unit_number, senders_role_number, digital_signature)
        }
    }

    impl ModuleManagementInformationBase for TestRemoteAmsManagementInformationBase {
        fn unit_contains(&self, containing_unit_number: u16, contained_unit_number: u16) -> bool {
            TestManagementInformationBase.unit_contains(containing_unit_number, contained_unit_number)
        }

        fn is_authorized_sender(&self, subject_number: i16, role_number: Option<u8>) -> bool {
            TestManagementInformationBase.is_authorized_sender(subject_number, role_number)
        }

        fn is_authorized_receiver(&self, subject_number: i16, role_number: Option<u8>) -> bool {
            TestManagementInformationBase.is_authorized_receiver(subject_number, role_number)
        }

        fn encode_application_data(&self, subject_number: i16, application_data: &[u8], buffer: &mut [u8]) -> Result<usize, Self::Error> {
            TestManagementInformationBase.encode_application_data(subject_number, application_data, buffer)
        }

        fn decode_application_data(&self, subject_number: i16, application_data: &[u8], buffer: &mut [u8]) -> Result<usize, Self::Error> {
            TestManagementInformationBase.decode_application_data(subject_number, application_data, buffer)
        }

        fn venture_number(&self, application_name: &[u8], authority_name: &[u8]) -> Option<u8> {
            TestManagementInformationBase.venture_number(application_name, authority_name)
        }

        fn primary_transport_service_name(&self) -> &[u8] {
            b"udp"
        }

        fn default_meta_ams_delivery_point_specification(&self) -> &[u8] {
            b"host:20"
        }

        fn default_delivery_specification(&self) -> &[DeliveryPointSpecification<'_>] {
            &[]
        }

        fn endpoint_name(&self, transport_service_name: &[u8], transport_service_endpoint_specification: &[u8], buffer: &mut [u8]) -> Result<usize, Self::Error> {
            TestManagementInformationBase.endpoint_name(transport_service_name, transport_service_endpoint_specification, buffer)
        }

        fn transport_service_mode(&self, transport_service_name: &[u8]) -> Option<ServiceMode> {
            TestManagementInformationBase.transport_service_mode(transport_service_name)
        }

        fn delivery_vector_number(&self, service_mode: ServiceMode) -> u8 {
            TestManagementInformationBase.delivery_vector_number(service_mode)
        }

        fn service_mode(&self, delivery_vector_number: u8) -> Option<ServiceMode> {
            TestManagementInformationBase.service_mode(delivery_vector_number)
        }

        fn delivery_point_address(&self, transport_service_name: &[u8], endpoint_name: &[u8]) -> Option<u32> {
            TestManagementInformationBase.delivery_point_address(transport_service_name, endpoint_name)
        }
    }

    impl RemoteAmsGatewayManagementInformationBase for TestRemoteAmsManagementInformationBase {
        type Neighbor = u32;

        fn known_neighbors(&self) -> &[KnownNeighbor<u32>] {
            self.known_neighbors
        }

        fn network_configuration(&self) -> NetworkConfiguration {
            self.network_configuration
        }
    }

    pub(crate) struct RemoteAmsPools {
        pub(crate) known_neighbors: [Option<KnownNeighbor<u32>>; 4],
        pub(crate) petitions: [Option<Petition>; 8],
        pub(crate) destination_modules: [Option<DestinationModule>; 8],
        pub(crate) noted_modules: [Option<NotedModuleRole>; 4],
        pub(crate) noted_invitations: [Option<NotedAssertion>; 4],
        pub(crate) buffer: [u8; 2048],
        pub(crate) transmissions: [Option<Transmission<u32>>; 16],
        pub(crate) requests: [Option<RemoteAmsRequest>; 16],
    }

    impl RemoteAmsPools {
        pub(crate) fn new() -> Self {
            Self {
                known_neighbors: [const { None }; 4],
                petitions: [None; 8],
                destination_modules: [None; 8],
                noted_modules: [None; 4],
                noted_invitations: [None; 4],
                buffer: [0u8; 2048],
                transmissions: [const { None }; 16],
                requests: [None; 16],
            }
        }

        pub(crate) fn parts(&mut self) -> (RemoteAmsGatewayState<'_, u32>, RemoteAmsOutbox<'_, u32>) {
            let remote_ams_gateway_state = RemoteAmsGatewayState::new(0, GATEWAY_MODULE_NUMBER, &mut self.known_neighbors, &mut self.petitions, &mut self.destination_modules, &mut self.noted_modules, &mut self.noted_invitations).unwrap();
            let outbox = RemoteAmsOutbox::new(&mut self.buffer, &mut self.transmissions, &mut self.requests);

            (remote_ams_gateway_state, outbox)
        }
    }

    pub(crate) fn insert_known_neighbors(remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, u32>) {
        for known_neighbor in TEST_KNOWN_NEIGHBORS {
            remote_ams_gateway_state.insert_known_neighbor(known_neighbor).unwrap();
        }
    }

    pub(crate) fn declare_neighbor(remote_ams_gateway_state: &mut RemoteAmsGatewayState<'_, u32>, neighbor_index: usize, continuum_number: u16) {
        let petition_index = remote_ams_gateway_state.insert_petition(declaration_petition_specification(continuum_number)).unwrap();

        remote_ams_gateway_state.petitions[petition_index].as_mut().unwrap().destination_gateway_set |= neighbor_bit(neighbor_index);
    }

    pub(crate) fn remote_transmitted<'o>(outbox: &'o RemoteAmsOutbox<'_, u32>, index: usize) -> (u32, RemoteAmsProtocolDataUnit<'o>) {
        let transmission = outbox.transmissions.iter().flatten().nth(index).unwrap();

        (transmission.address, RemoteAmsProtocolDataUnit::new(outbox.message(transmission.start, transmission.end)).unwrap())
    }

    pub(crate) fn remote_transmission_count(outbox: &RemoteAmsOutbox<'_, u32>) -> usize {
        outbox.transmissions.iter().flatten().count()
    }

    pub(crate) fn remote_requests<'o>(outbox: &'o RemoteAmsOutbox<'_, u32>) -> impl Iterator<Item = &'o RemoteAmsRequest> {
        outbox.requests.iter().flatten()
    }

    pub(crate) struct TestRemoteAmsProtocolDataUnit {
        pub(crate) buffer: [u8; 512],
        pub(crate) length: usize,
    }

    impl TestRemoteAmsProtocolDataUnit {
        pub(crate) fn new(envelope: &Envelope, content: &[u8]) -> Self {
            let mut buffer = [0u8; 512];
            let mut transmissions: [Option<Transmission<u32>>; 1] = [None];
            let mut requests = [None; 1];
            let mut outbox = RemoteAmsOutbox::new(&mut buffer, &mut transmissions, &mut requests);
            let content_length = content.len();

            let (_, length) = store_remote_ams_protocol_data_unit::<u32, (), _>(
                envelope,
                |field| {
                    field[..content_length].copy_from_slice(content);

                    Ok(content_length)
                },
                &mut outbox,
            )
            .unwrap();

            Self { buffer, length }
        }

        pub(crate) fn protocol_data_unit(&self) -> RemoteAmsProtocolDataUnit<'_> {
            RemoteAmsProtocolDataUnit::new(&self.buffer[..self.length]).unwrap()
        }
    }

    pub(crate) fn test_application_ams_message(source_continuum_number: u16, source_unit_number: u16, source_module_number: u8, subject_number: i16, buffer: &mut [u8]) -> usize {
        let message_parameters = MessageParameters {
            message_type: MessageType::Unary,
            priority: 8,
            flow_label: 0,
            source_continuum_number,
            source_unit_number,
            source_module_number,
            context_number: 0,
            subject_number,
            application_data: &[0xAB, 0xCD],
        };

        construct_application_ams_message(&TestManagementInformationBase, &message_parameters, false, buffer).unwrap()
    }

    #[test]
    fn evaluates_domain() {
        let management_information_base = TestManagementInformationBase;

        assert!(domain_includes(&management_information_base, 0, 0, 0, 1, 5, 2));
        assert!(domain_includes(&management_information_base, 1, 5, 2, 1, 5, 2));
        assert!(!domain_includes(&management_information_base, 2, 0, 0, 1, 5, 2));
        assert!(!domain_includes(&management_information_base, 0, 4, 0, 1, 5, 2));
        assert!(!domain_includes(&management_information_base, 0, 0, 3, 1, 5, 2));
    }

    #[test]
    fn finds_applicable_assertion() {
        let management_information_base = TestManagementInformationBase;
        let noted_assertions = [None, Some(noted_assertion(2, 0)), Some(noted_assertion(2, 5))];

        assert_eq!(applicable_assertion(&management_information_base, &noted_assertions, 0, 2, 5, false, 0, 1), noted_assertions[2].as_ref());
        assert_eq!(applicable_assertion(&management_information_base, &noted_assertions, 0, 2, 5, true, 0, 1), noted_assertions[1].as_ref());
        assert_eq!(applicable_assertion(&management_information_base, &noted_assertions, 0, 3, 5, true, 0, 1), None);
        assert_eq!(applicable_assertion(&management_information_base, &noted_assertions, 0, 2, 6, false, 0, 1), None);
    }

    #[test]
    fn constructs_application_ams_message() {
        let management_information_base = TestManagementInformationBase;
        let message_parameters = MessageParameters {
            message_type: MessageType::Query,
            priority: 3,
            flow_label: 4,
            source_continuum_number: 1,
            source_unit_number: 2,
            source_module_number: 3,
            context_number: 7,
            subject_number: 5,
            application_data: &[1, 2, 3],
        };
        let mut buffer = [0u8; 32];

        let length = construct_application_ams_message(&management_information_base, &message_parameters, true, &mut buffer).unwrap();
        let application_ams_message = ApplicationAmsMessage::new(&buffer[..length]).unwrap();
        let application_ams_message_header = application_ams_message.application_ams_message_header();

        assert_eq!(length, 21);
        assert_eq!(application_ams_message.validate(), Ok(()));
        assert_eq!(application_ams_message_header.message_type(), MessageType::Query);
        assert_eq!(application_ams_message_header.priority(), 3);
        assert_eq!(application_ams_message_header.flow_label(), 4);
        assert_eq!(application_ams_message_header.source_continuum_number(), 1);
        assert_eq!(application_ams_message_header.source_unit_number(), 2);
        assert_eq!(application_ams_message_header.source_module_number(), 3);
        assert_eq!(application_ams_message_header.context_number(), 7);
        assert_eq!(application_ams_message_header.message_subject_number(), 5);
        assert_eq!(application_ams_message.application_data(), Ok(&[1u8, 2, 3][..]));
        assert!(construct_application_ams_message(&management_information_base, &message_parameters, true, &mut [0u8; 20]).is_err());
        assert_eq!(Destination { noted_module_index: 0, delivery_vector_number: 1, priority: 2, flow_label: 3 }.priority, 2);
    }
}
