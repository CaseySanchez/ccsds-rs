pub use crate::function::MetaAmsConfiguration;
pub use crate::function::MetaAmsMessage;
pub use crate::function::MetaAmsProcedureError;
pub use crate::function::Outbox;
pub use crate::service::asynchronous_message_service::register_request::RegisterRequest;

use core::time::Duration;

use crate::function::MetaAmsIndication;
use crate::function::MetaAmsSource;
use crate::function::copy_supplementary_data;
use crate::function::encode_invitation_assertion_structure;
use crate::function::encode_module_status_list;
use crate::function::forward_meta_ams_protocol_data_unit;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::management_information_base::RegistrarManagementInformationBase;
use crate::function::meta_ams_module_state::RegistrationState;
use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
use crate::function::meta_ams_source;
use crate::function::module_header;
use crate::function::module_state::module_state::ModuleState;
use crate::function::note_invitation;
use crate::function::note_subscription;
use crate::function::noted_assertion;
use crate::function::noted_module_from_contact_summary;
use crate::function::own_module_identifier;
use crate::function::registrar_header;
use crate::function::registrar_state::RegisteredModule;
use crate::function::registrar_state::RegistrarStatus;
use crate::function::registrar_state::registrar_state::RegistrarState;
use crate::function::store_meta_ams_protocol_data_unit;
use crate::function::transmit_meta_ams_protocol_data_unit;
use crate::function::transmit_to_cell;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::ModuleIdentifier;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::DELIVERY_VECTOR_NUMBER_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::ENDPOINT_NAME_LENGTH_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NUMBER_OF_DELIVERY_POINT_NAMES_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NUMBER_OF_DELIVERY_VECTORS_LENGTH;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::RefusalReason;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::contact_summary::ContactSummary;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::delivery_point_name::DeliveryPointName;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::delivery_vector::DeliveryVector;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::meta_ams_endpoint_name::MetaAmsEndpointName;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::module_status_list::ModuleStatusList;
use crate::service::asynchronous_message_service::FLOW_LABEL_DEFAULT;
use crate::service::asynchronous_message_service::FaultExpression;
use crate::service::asynchronous_message_service::MODULE_NUMBER_NONE;
use crate::service::asynchronous_message_service::PRIORITY_DEFAULT;
use crate::service::asynchronous_message_service::ROLE_NUMBER_ALL_ROLES;
use crate::service::asynchronous_message_service::ROLE_NUMBER_REMOTE_AMS;
use crate::service::asynchronous_message_service::UNIT_NUMBER_ROOT_UNIT;
use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
use crate::service::asynchronous_message_service::register_indication::RegisterIndication;

const DELIVERY_POINT_NAMES_LENGTH: usize = NUMBER_OF_DELIVERY_POINT_NAMES_MAXIMUM as usize;

/// CCSDS 735.1-B-1 - 4.2.5 Module Registration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleRegistrationProcedure<'c> {
    pub meta_ams_configuration: MetaAmsConfiguration<'c>,
}

impl<'c> ModuleRegistrationProcedure<'c> {
    /// CCSDS 735.1-B-1 - 4.2.5 Module Registration
    pub fn new(meta_ams_configuration: MetaAmsConfiguration<'c>) -> Self {
        Self { meta_ams_configuration }
    }

    /// CCSDS 735.1-B-1 - 4.2.5.2 Module Registration
    pub fn register<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &mut MetaAmsModuleState<'_, ManagementInformationBase::Address>, module_state: &mut ModuleState<'_, ManagementInformationBase::Address>, register_request: &RegisterRequest<'_>, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<bool, MetaAmsProcedureError<ManagementInformationBase::Error>> {
        if register_request.role_number == ROLE_NUMBER_ALL_ROLES {
            return match outbox.indicate(MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::InvalidRoleNumber))) {
                Ok(()) => Ok(false),
                Err(meta_ams_procedure_error) => Err(meta_ams_procedure_error),
            };
        }

        let venture_number = match management_information_base.venture_number(register_request.application_name, register_request.authority_name) {
            Some(venture_number) => venture_number,
            None => return Err(MetaAmsProcedureError::UnknownVenture),
        };

        let contact_summary_length = match Self::encode_contact_summary(management_information_base, register_request, meta_ams_module_state.contact_summary) {
            Ok(contact_summary_length) => contact_summary_length,
            Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
        };

        meta_ams_module_state.venture_number = venture_number;
        meta_ams_module_state.contact_summary_length = contact_summary_length;
        meta_ams_module_state.registration_state = RegistrationState::LocatingRegistrar;
        module_state.unit_number = register_request.unit_number;
        module_state.module_number = MODULE_NUMBER_NONE;
        module_state.role_number = register_request.role_number;

        Ok(true)
    }

    /// CCSDS 735.1-B-1 - 4.2.5.4 Module Registration
    pub fn request_registration<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &mut MetaAmsModuleState<'_, ManagementInformationBase::Address>, module_state: &ModuleState<'_, ManagementInformationBase::Address>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let registrar_address = match &meta_ams_module_state.registrar_address {
            Some(registrar_address) => registrar_address.clone(),
            None => return Ok(()),
        };

        let query_number = meta_ams_module_state.next_query_number();
        let meta_ams_header = module_header(MetaAmsProtocolDataUnitType::ModuleRegistration, meta_ams_module_state, module_state, query_number);
        let contact_summary = meta_ams_module_state.contact_summary();

        if let Err(meta_ams_procedure_error) = transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| copy_supplementary_data(contact_summary, buffer), registrar_address, outbox) {
            return Err(meta_ams_procedure_error);
        }

        meta_ams_module_state.registration_state = RegistrationState::Registering {
            query_number,
            deadline: now + management_information_base.registrar_response_interval(),
        };

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 4.2.5.3 Module Registration
    pub fn abandon<Address, ManagementInformationBaseError>(&self, meta_ams_module_state: &mut MetaAmsModuleState<'_, Address>, fault_expression: FaultExpression, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        meta_ams_module_state.registration_state = RegistrationState::Unregistered;

        outbox.indicate(MetaAmsIndication::FaultIndication(FaultIndication::new(fault_expression)))
    }

    /// CCSDS 735.1-B-1 - 4.2.5.5.6 Module Registration
    pub fn expire<Address, ManagementInformationBaseError>(&self, meta_ams_module_state: &mut MetaAmsModuleState<'_, Address>, now: Duration, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        match meta_ams_module_state.registration_state {
            RegistrationState::Registering { deadline, .. } if deadline <= now => self.abandon(meta_ams_module_state, FaultExpression::RegistrationTimedOut, outbox),
            _ => Ok(()),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.5.5.6 Module Registration
    pub fn next_expiration<Address>(&self, meta_ams_module_state: &MetaAmsModuleState<'_, Address>) -> Option<Duration> {
        match meta_ams_module_state.registration_state {
            RegistrationState::Registering { deadline, .. } => Some(deadline),
            _ => None,
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.5.5.4 Module Registration
    pub fn receive_rejection<Address, ManagementInformationBaseError>(&self, meta_ams_module_state: &mut MetaAmsModuleState<'_, Address>, meta_ams_message: &MetaAmsMessage<'_>, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        if !matches!(meta_ams_module_state.registration_state, RegistrationState::Registering { query_number, .. } if query_number == meta_ams_message.meta_ams_header.reference) {
            return Ok(());
        }

        let mut refusal_reason = 0u8;

        match meta_ams_message.supplementary_data.first() {
            Some(octet) => refusal_reason |= *octet,
            None => return Err(MetaAmsProcedureError::InvalidSupplementaryDataLength),
        }

        self.abandon(meta_ams_module_state, FaultExpression::RegistrationRejected(RefusalReason::from(refusal_reason)), outbox)
    }

    /// CCSDS 735.1-B-1 - 4.2.5.5.5 Module Registration
    #[allow(clippy::too_many_arguments)]
    pub fn receive_you_are_in<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &mut MetaAmsModuleState<'_, ManagementInformationBase::Address>, module_state: &mut ModuleState<'_, ManagementInformationBase::Address>, meta_ams_message: &MetaAmsMessage<'_>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        if !matches!(meta_ams_module_state.registration_state, RegistrationState::Registering { query_number, .. } if query_number == meta_ams_message.meta_ams_header.reference) {
            return Ok(());
        }

        let mut assigned_module_number = 0u8;

        match meta_ams_message.supplementary_data.first() {
            Some(octet) => assigned_module_number |= *octet,
            None => return Err(MetaAmsProcedureError::InvalidSupplementaryDataLength),
        }

        module_state.module_number = assigned_module_number;
        meta_ams_module_state.registration_state = RegistrationState::Registered;
        meta_ams_module_state.heartbeat_sent = now;
        meta_ams_module_state.heartbeat_received = now;

        let local_continuum_number = match i16::try_from(management_information_base.local_continuum_number()) {
            Ok(local_continuum_number) => local_continuum_number,
            Err(_) => return Err(MetaAmsProcedureError::InvalidContinuumNumber),
        };

        let delivery_vector_number = match ContactSummary::new(meta_ams_module_state.contact_summary()) {
            Ok(contact_summary) => match contact_summary.delivery_vector_list().delivery_vectors().next() {
                Some(delivery_vector) => delivery_vector.delivery_vector_number(),
                None => return Err(MetaAmsProcedureError::InvalidDeliverySpecification),
            },
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        let remote_ams_invitation = noted_assertion(own_module_identifier(module_state), -local_continuum_number, management_information_base.local_continuum_number(), UNIT_NUMBER_ROOT_UNIT, ROLE_NUMBER_REMOTE_AMS, delivery_vector_number, PRIORITY_DEFAULT, FLOW_LABEL_DEFAULT);

        if let Some(registrar_address) = meta_ams_module_state.registrar_address.clone() {
            let meta_ams_header = module_header(MetaAmsProtocolDataUnitType::Invite, meta_ams_module_state, module_state, u32::from(own_module_identifier(module_state)));

            if let Err(meta_ams_procedure_error) = transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| encode_invitation_assertion_structure(&remote_ams_invitation, buffer), registrar_address, outbox) {
                return Err(meta_ams_procedure_error);
            }
        }

        note_invitation(management_information_base, module_state, remote_ams_invitation, outbox)
    }

    /// CCSDS 735.1-B-1 - 4.2.5.5.8 Module Registration
    #[allow(clippy::too_many_arguments)]
    pub fn note_module<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &MetaAmsModuleState<'_, ManagementInformationBase::Address>, module_state: &mut ModuleState<'_, ManagementInformationBase::Address>, meta_ams_message: &MetaAmsMessage<'_>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let module_identifier = ModuleIdentifier::from(meta_ams_message.meta_ams_header.reference);

        if meta_ams_message.meta_ams_header.senders_venture_number != meta_ams_module_state.venture_number || module_identifier == own_module_identifier(module_state) {
            return Ok(());
        }

        let contact_summary = match ContactSummary::new(meta_ams_message.supplementary_data) {
            Ok(contact_summary) => contact_summary,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        let noted_module = match noted_module_from_contact_summary(management_information_base, module_identifier.unit_number, module_identifier.module_number, module_identifier.role_number, &contact_summary) {
            Ok(noted_module) => noted_module,
            Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
        };

        let meta_ams_address = noted_module.meta_ams_address.clone();

        if let Err(module_state_error) = module_state.note_module(noted_module) {
            return Err(MetaAmsProcedureError::ModuleStateError(module_state_error));
        }

        if let Err(meta_ams_procedure_error) = outbox.indicate(MetaAmsIndication::RegisterIndication(RegisterIndication::new(module_identifier.module_number, module_identifier.unit_number, module_identifier.role_number))) {
            return Err(meta_ams_procedure_error);
        }

        if meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type != MetaAmsProtocolDataUnitType::IAmStarting {
            return Ok(());
        }

        let meta_ams_address = match meta_ams_address {
            Some(meta_ams_address) => meta_ams_address,
            None => return Err(MetaAmsProcedureError::InvalidMetaAmsEndpointName),
        };

        let meta_ams_header = module_header(MetaAmsProtocolDataUnitType::IAmHere, meta_ams_module_state, module_state, 0);
        let own_contact_summary = meta_ams_module_state.contact_summary();
        let own_module_state: &ModuleState<'_, ManagementInformationBase::Address> = module_state;

        transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| encode_module_status_list(own_module_state, own_contact_summary, buffer), meta_ams_address, outbox)
    }

    /// CCSDS 735.1-B-1 - 4.2.5.5.10 Module Registration
    pub fn note_modules<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &MetaAmsModuleState<'_, ManagementInformationBase::Address>, module_state: &mut ModuleState<'_, ManagementInformationBase::Address>, meta_ams_message: &MetaAmsMessage<'_>, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        if meta_ams_message.meta_ams_header.senders_venture_number != meta_ams_module_state.venture_number {
            return Ok(());
        }

        let module_status_list = match ModuleStatusList::new(meta_ams_message.supplementary_data) {
            Ok(module_status_list) => module_status_list,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        if let Err(supplementary_data_error) = module_status_list.validate() {
            return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error));
        }

        for module_status_structure in module_status_list.module_status_structures() {
            let module_identifier = ModuleIdentifier {
                module_number: module_status_structure.module_number(),
                unit_number: module_status_structure.unit_number(),
                role_number: module_status_structure.role_number(),
            };

            if module_identifier == own_module_identifier(module_state) {
                continue;
            }

            let noted_module = match noted_module_from_contact_summary(management_information_base, module_identifier.unit_number, module_identifier.module_number, module_identifier.role_number, &module_status_structure.contact_summary()) {
                Ok(noted_module) => noted_module,
                Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
            };

            if let Err(module_state_error) = module_state.note_module(noted_module) {
                return Err(MetaAmsProcedureError::ModuleStateError(module_state_error));
            }

            if let Err(meta_ams_procedure_error) = outbox.indicate(MetaAmsIndication::RegisterIndication(RegisterIndication::new(module_identifier.module_number, module_identifier.unit_number, module_identifier.role_number))) {
                return Err(meta_ams_procedure_error);
            }

            let declaration_structure = module_status_structure.declaration_structure();

            for subscription_assertion_structure in declaration_structure.subscription_list().subscription_assertion_structures() {
                let noted_subscription = noted_assertion(module_identifier, subscription_assertion_structure.subject_number(), subscription_assertion_structure.continuum_number(), subscription_assertion_structure.unit_number(), subscription_assertion_structure.role_number(), subscription_assertion_structure.delivery_vector_number(), subscription_assertion_structure.priority(), subscription_assertion_structure.flow_label());

                if let Err(meta_ams_procedure_error) = note_subscription(management_information_base, module_state, noted_subscription, outbox) {
                    return Err(meta_ams_procedure_error);
                }
            }

            for invitation_assertion_structure in declaration_structure.invitation_list().invitation_assertion_structures() {
                let noted_invitation = noted_assertion(module_identifier, invitation_assertion_structure.subject_number(), invitation_assertion_structure.continuum_number(), invitation_assertion_structure.unit_number(), invitation_assertion_structure.role_number(), invitation_assertion_structure.delivery_vector_number(), invitation_assertion_structure.priority(), invitation_assertion_structure.flow_label());

                if let Err(meta_ams_procedure_error) = note_invitation(management_information_base, module_state, noted_invitation, outbox) {
                    return Err(meta_ams_procedure_error);
                }
            }
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 4.2.5.5 Module Registration
    pub fn admit<ManagementInformationBase: RegistrarManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, registrar_state: &mut RegistrarState<'_, ManagementInformationBase::Address>, meta_ams_message: &MetaAmsMessage<'_>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let meta_ams_header = &meta_ams_message.meta_ams_header;

        if registrar_state.status != RegistrarStatus::Running || meta_ams_header.senders_venture_number != registrar_state.venture_number || meta_ams_header.senders_unit_number != registrar_state.unit_number || meta_ams_header.senders_role_number == ROLE_NUMBER_ALL_ROLES {
            return Ok(());
        }

        let contact_summary = match ContactSummary::new(meta_ams_message.supplementary_data) {
            Ok(contact_summary) => contact_summary,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        if let Err(supplementary_data_error) = contact_summary.validate() {
            return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error));
        }

        let address = match management_information_base.meta_ams_address(contact_summary.meta_ams_endpoint_name().meta_ams_endpoint_name()) {
            Some(address) => address,
            None => return Err(MetaAmsProcedureError::InvalidMetaAmsEndpointName),
        };

        let module_number = (1..=u8::MAX).find(|module_number| registrar_state.registered_module_index(*module_number).is_none());
        let registered_module_index = registrar_state.registered_modules.iter().position(|entry| entry.is_none());

        let refusal_reason = match (module_number, registered_module_index) {
            (Some(_), Some(_)) if now.saturating_sub(registrar_state.started) < management_information_base.module_loss_imputation_interval() => Some(RefusalReason::CellCensusStillInProgress),
            (Some(_), Some(_)) => None,
            _ => Some(RefusalReason::CellIsFull),
        };

        if let Some(refusal_reason) = refusal_reason {
            let rejection_header = registrar_header(MetaAmsProtocolDataUnitType::Rejection, registrar_state, meta_ams_header.reference);
            let refusal_reason = u8::from(refusal_reason);

            return transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &rejection_header, now, |buffer| copy_supplementary_data(&[refusal_reason], buffer), address, outbox);
        }

        let (module_number, registered_module_index) = match (module_number, registered_module_index) {
            (Some(module_number), Some(registered_module_index)) => (module_number, registered_module_index),
            _ => return Err(MetaAmsProcedureError::PoolFull),
        };

        let you_are_in_header = registrar_header(MetaAmsProtocolDataUnitType::YouAreIn, registrar_state, meta_ams_header.reference);

        if let Err(meta_ams_procedure_error) = transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &you_are_in_header, now, |buffer| copy_supplementary_data(&[module_number], buffer), address.clone(), outbox) {
            return Err(meta_ams_procedure_error);
        }

        let module_identifier = ModuleIdentifier {
            module_number,
            unit_number: registrar_state.unit_number,
            role_number: meta_ams_header.senders_role_number,
        };

        let i_am_starting_header = registrar_header(MetaAmsProtocolDataUnitType::IAmStarting, registrar_state, u32::from(module_identifier));

        let (message_start, message_end) = match store_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &i_am_starting_header, now, |buffer| copy_supplementary_data(contact_summary.buffer(), buffer), outbox) {
            Ok(range) => range,
            Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
        };

        if let Err(meta_ams_procedure_error) = transmit_to_cell(registrar_state, message_start, message_end, None, true, outbox) {
            return Err(meta_ams_procedure_error);
        }

        registrar_state.registered_modules[registered_module_index] = Some(RegisteredModule {
            module_number,
            role_number: meta_ams_header.senders_role_number,
            address,
            heartbeat_received: now,
        });

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 4.2.5.5.7 Module Registration
    pub fn forward<Address: Clone, ManagementInformationBaseError>(&self, registrar_state: &RegistrarState<'_, Address>, meta_ams_message: &MetaAmsMessage<'_>, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        match meta_ams_source(registrar_state, &meta_ams_message.meta_ams_header) {
            MetaAmsSource::Registrar => forward_meta_ams_protocol_data_unit(registrar_state, meta_ams_message.meta_ams_protocol_data_unit, None, false, outbox),
            MetaAmsSource::Member(_) | MetaAmsSource::Other => Ok(()),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.5.9 Contact Summary
    fn encode_contact_summary<ManagementInformationBase: ModuleManagementInformationBase>(management_information_base: &ManagementInformationBase, register_request: &RegisterRequest<'_>, buffer: &mut [u8]) -> Result<usize, MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let meta_ams_delivery_point_specification = match register_request.meta_ams_delivery_point_specification {
            Some(meta_ams_delivery_point_specification) => meta_ams_delivery_point_specification,
            None => management_information_base.default_meta_ams_delivery_point_specification(),
        };

        let mut meta_ams_endpoint_name = [0u8; ENDPOINT_NAME_LENGTH_MAXIMUM];

        let meta_ams_endpoint_name_length = match management_information_base.endpoint_name(management_information_base.primary_transport_service_name(), meta_ams_delivery_point_specification, &mut meta_ams_endpoint_name) {
            Ok(meta_ams_endpoint_name_length) => meta_ams_endpoint_name_length,
            Err(management_information_base_error) => return Err(MetaAmsProcedureError::ManagementInformationBaseError(management_information_base_error)),
        };

        let meta_ams_endpoint_name = match meta_ams_endpoint_name.get(..meta_ams_endpoint_name_length) {
            Some(meta_ams_endpoint_name) => meta_ams_endpoint_name,
            None => return Err(MetaAmsProcedureError::InvalidMetaAmsEndpointName),
        };

        let delivery_vector_list_start = match MetaAmsEndpointName::encode(meta_ams_endpoint_name, buffer) {
            Ok(meta_ams_endpoint_name_length) => meta_ams_endpoint_name_length,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        let delivery_specification = match register_request.delivery_specification {
            Some(delivery_specification) => delivery_specification,
            None => management_information_base.default_delivery_specification(),
        };

        for delivery_point_specification in delivery_specification {
            if management_information_base.transport_service_mode(delivery_point_specification.transport_service_name).is_none() {
                return Err(MetaAmsProcedureError::InvalidDeliverySpecification);
            }
        }

        let mut number_of_delivery_vectors = 0u8;
        let mut delivery_vector_list_end = delivery_vector_list_start + NUMBER_OF_DELIVERY_VECTORS_LENGTH;

        for delivery_vector_number in 0..=DELIVERY_VECTOR_NUMBER_MAXIMUM {
            let mut endpoint_names = [[0u8; ENDPOINT_NAME_LENGTH_MAXIMUM]; DELIVERY_POINT_NAMES_LENGTH];
            let mut endpoint_name_lengths = [0usize; DELIVERY_POINT_NAMES_LENGTH];
            let mut transport_service_names: [&[u8]; DELIVERY_POINT_NAMES_LENGTH] = [&[]; DELIVERY_POINT_NAMES_LENGTH];
            let mut number_of_delivery_point_names = 0;

            for delivery_point_specification in delivery_specification {
                if !matches!(management_information_base.transport_service_mode(delivery_point_specification.transport_service_name), Some(service_mode) if management_information_base.delivery_vector_number(service_mode) == delivery_vector_number) {
                    continue;
                }

                let endpoint_name = match endpoint_names.get_mut(number_of_delivery_point_names) {
                    Some(endpoint_name) => endpoint_name,
                    None => return Err(MetaAmsProcedureError::InvalidDeliverySpecification),
                };

                endpoint_name_lengths[number_of_delivery_point_names] = match management_information_base.endpoint_name(delivery_point_specification.transport_service_name, delivery_point_specification.transport_service_endpoint_specification, endpoint_name) {
                    Ok(endpoint_name_length) => endpoint_name_length,
                    Err(management_information_base_error) => return Err(MetaAmsProcedureError::ManagementInformationBaseError(management_information_base_error)),
                };

                transport_service_names[number_of_delivery_point_names] = delivery_point_specification.transport_service_name;
                number_of_delivery_point_names += 1;
            }

            if number_of_delivery_point_names == 0 {
                continue;
            }

            let mut delivery_point_names = [DeliveryPointName { transport_service_name: &[], endpoint_name: &[] }; DELIVERY_POINT_NAMES_LENGTH];

            for index in 0..number_of_delivery_point_names {
                let endpoint_name = match endpoint_names[index].get(..endpoint_name_lengths[index]) {
                    Some(endpoint_name) => endpoint_name,
                    None => return Err(MetaAmsProcedureError::InvalidDeliverySpecification),
                };

                delivery_point_names[index] = match DeliveryPointName::new(transport_service_names[index], endpoint_name) {
                    Ok(delivery_point_name) => delivery_point_name,
                    Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
                };
            }

            let delivery_vector_start = delivery_vector_list_end;

            let delivery_vector = match buffer.get_mut(delivery_vector_start..) {
                Some(delivery_vector) => delivery_vector,
                None => return Err(MetaAmsProcedureError::SupplementaryDataError(SupplementaryDataError::InvalidLength)),
            };

            match DeliveryVector::encode(delivery_vector_number, &delivery_point_names[..number_of_delivery_point_names], delivery_vector) {
                Ok(delivery_vector_length) => delivery_vector_list_end += delivery_vector_length,
                Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
            }

            number_of_delivery_vectors += 1;
        }

        match buffer.get_mut(delivery_vector_list_start) {
            Some(octet) => *octet = number_of_delivery_vectors,
            None => return Err(MetaAmsProcedureError::SupplementaryDataError(SupplementaryDataError::InvalidLength)),
        }

        Ok(delivery_vector_list_end)
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::MetaAmsIndication;
    use crate::function::MetaAmsProcedureError;
    use crate::function::encode_module_status_list;
    use crate::function::meta_ams_module_state::RegistrationState;
    use crate::function::module_registration_procedure::module_registration_procedure::ModuleRegistrationProcedure;
    use crate::function::module_state::NotedAssertion;
    use crate::function::registrar_state::NotedRegistrar;
    use crate::function::test::DELIVERY_SPECIFICATION;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::ModulePools;
    use crate::function::test::TEST_META_AMS_CONFIGURATION;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestMessage;
    use crate::function::test::TestOutbox;
    use crate::function::test::TestRegistrarPools;
    use crate::function::test::VENTURE_NUMBER;
    use crate::function::test::contact_summary;
    use crate::function::test::indications;
    use crate::function::test::noted_assertion;
    use crate::function::test::registered_module;
    use crate::function::test::transmission_count;
    use crate::function::test::transmitted;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::ModuleIdentifier;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::REFUSAL_REASON_CELL_CENSUS_STILL_IN_PROGRESS;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::REFUSAL_REASON_CELL_IS_FULL;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::RefusalReason;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::contact_summary::ContactSummary;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::module_status_list::ModuleStatusList;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::ROLE_NUMBER_REMOTE_AMS;
    use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
    use crate::service::asynchronous_message_service::register_request::RegisterRequest;

    fn module_identifier(module_number: u8) -> u32 {
        u32::from(ModuleIdentifier { module_number, unit_number: 0, role_number: 3 })
    }

    #[test]
    fn registers_with_contact_summary() {
        let procedure = ModuleRegistrationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (mut module_state, mut meta_ams_module_state) = module_pools.states(1, None);
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        let register_request = RegisterRequest::new(b"application", b"authority", 0, 0, None, None).unwrap();

        assert_eq!(procedure.register(&TestManagementInformationBase, &mut meta_ams_module_state, &mut module_state, &register_request, &mut outbox), Ok(false));
        assert_eq!(indications(&outbox).next(), Some(&MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::InvalidRoleNumber))));

        let register_request = RegisterRequest::new(b"other", b"authority", 0, 3, None, None).unwrap();

        assert_eq!(procedure.register(&TestManagementInformationBase, &mut meta_ams_module_state, &mut module_state, &register_request, &mut outbox), Err(MetaAmsProcedureError::UnknownVenture));

        let register_request = RegisterRequest::new(b"application", b"authority", 2, 5, Some(b"@:25"), Some(&DELIVERY_SPECIFICATION)).unwrap();

        assert_eq!(procedure.register(&TestManagementInformationBase, &mut meta_ams_module_state, &mut module_state, &register_request, &mut outbox), Ok(true));
        assert_eq!(meta_ams_module_state.registration_state, RegistrationState::LocatingRegistrar);
        assert_eq!(meta_ams_module_state.venture_number, VENTURE_NUMBER);
        assert_eq!((module_state.unit_number, module_state.module_number, module_state.role_number), (2, 0, 5));

        let contact_summary = ContactSummary::new(meta_ams_module_state.contact_summary()).unwrap();
        let delivery_vector_list = contact_summary.delivery_vector_list();
        let mut delivery_vectors = delivery_vector_list.delivery_vectors();
        let best_effort = delivery_vectors.next().unwrap();
        let assured = delivery_vectors.next().unwrap();

        assert_eq!(contact_summary.validate(), Ok(()));
        assert_eq!(contact_summary.meta_ams_endpoint_name().meta_ams_endpoint_name(), b"host:25");
        assert_eq!(best_effort.delivery_vector_number(), 1);
        assert_eq!(best_effort.delivery_point_names().next(), Some(&b"udp=host:9"[..]));
        assert_eq!(assured.delivery_vector_number(), 2);
        assert_eq!(assured.delivery_point_names().next(), Some(&b"tcp=host:8"[..]));
        assert!(delivery_vectors.next().is_none());
    }

    #[test]
    fn requests_registration_and_handles_responses() {
        let procedure = ModuleRegistrationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (mut module_state, mut meta_ams_module_state) = module_pools.states(0, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        assert_eq!(procedure.request_registration(&TestManagementInformationBase, &mut meta_ams_module_state, &module_state, Duration::from_secs(1), &mut outbox), Ok(()));
        assert_eq!(meta_ams_module_state.registration_state, RegistrationState::Registering { query_number: 1, deadline: Duration::from_secs(6) });

        let (address, meta_ams_message) = transmitted(&outbox, 0);

        assert_eq!(address, 20);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::ModuleRegistration);
        assert_eq!(meta_ams_message.supplementary_data, meta_ams_module_state.contact_summary());

        outbox.clear();

        let rejection = TestMessage::new(MetaAmsProtocolDataUnitType::Rejection, VENTURE_NUMBER, 0, 0, 2, &[REFUSAL_REASON_CELL_IS_FULL]);

        assert_eq!(procedure.receive_rejection::<u32, ()>(&mut meta_ams_module_state, &rejection.message(), &mut outbox), Ok(()));
        assert_eq!(indications(&outbox).count(), 0);

        let rejection = TestMessage::new(MetaAmsProtocolDataUnitType::Rejection, VENTURE_NUMBER, 0, 0, 1, &[REFUSAL_REASON_CELL_IS_FULL]);

        assert_eq!(procedure.receive_rejection::<u32, ()>(&mut meta_ams_module_state, &rejection.message(), &mut outbox), Ok(()));
        assert_eq!(meta_ams_module_state.registration_state, RegistrationState::Unregistered);
        assert_eq!(indications(&outbox).next(), Some(&MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::RegistrationRejected(RefusalReason::CellIsFull)))));

        outbox.clear();

        assert_eq!(procedure.request_registration(&TestManagementInformationBase, &mut meta_ams_module_state, &module_state, Duration::ZERO, &mut outbox), Ok(()));

        outbox.clear();

        let you_are_in = TestMessage::new(MetaAmsProtocolDataUnitType::YouAreIn, VENTURE_NUMBER, 0, 0, 2, &[4]);

        assert_eq!(procedure.receive_you_are_in(&TestManagementInformationBase, &mut meta_ams_module_state, &mut module_state, &you_are_in.message(), Duration::from_secs(2), &mut outbox), Ok(()));
        assert_eq!(meta_ams_module_state.registration_state, RegistrationState::Registered);
        assert_eq!(module_state.module_number, 4);
        assert_eq!(meta_ams_module_state.heartbeat_received, Duration::from_secs(2));

        let (address, meta_ams_message) = transmitted(&outbox, 0);
        let remote_ams_invitation = NotedAssertion { asserting_module_number: 4, subject_number: -1, continuum_number: LOCAL_CONTINUUM_NUMBER, role_number: ROLE_NUMBER_REMOTE_AMS, priority: 8, flow_label: 0, ..noted_assertion(4, 0) };

        assert_eq!(address, 20);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::Invite);
        assert_eq!(meta_ams_message.meta_ams_header.reference, module_identifier(4));
        assert_eq!(module_state.noted_invitations[0], Some(remote_ams_invitation));
        assert_eq!(indications(&outbox).count(), 1);
    }

    #[test]
    fn faults_when_registration_times_out() {
        let procedure = ModuleRegistrationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (module_state, mut meta_ams_module_state) = module_pools.states(0, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        assert_eq!(procedure.request_registration(&TestManagementInformationBase, &mut meta_ams_module_state, &module_state, Duration::ZERO, &mut outbox), Ok(()));

        outbox.clear();

        assert_eq!(procedure.expire::<u32, ()>(&mut meta_ams_module_state, Duration::from_secs(4), &mut outbox), Ok(()));
        assert_eq!(indications(&outbox).count(), 0);
        assert_eq!(procedure.expire::<u32, ()>(&mut meta_ams_module_state, Duration::from_secs(5), &mut outbox), Ok(()));
        assert_eq!(meta_ams_module_state.registration_state, RegistrationState::Unregistered);
        assert_eq!(indications(&outbox).next(), Some(&MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::RegistrationTimedOut))));
    }

    #[test]
    fn admits_modules_to_cell() {
        let procedure = ModuleRegistrationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut registrar_pools = TestRegistrarPools::new();
        let mut registrar_state = registrar_pools.registrar_state();
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let mut summary = [0u8; 64];
        let summary_length = contact_summary(b"host:23", b"host:33", &mut summary);
        let module_registration = TestMessage::new(MetaAmsProtocolDataUnitType::ModuleRegistration, VENTURE_NUMBER, 0, 3, 7, &summary[..summary_length]);

        assert_eq!(procedure.admit(&TestManagementInformationBase, &mut registrar_state, &module_registration.message(), Duration::from_secs(59), &mut outbox), Ok(()));

        let (address, meta_ams_message) = transmitted(&outbox, 0);

        assert_eq!(address, 23);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::Rejection);
        assert_eq!(meta_ams_message.meta_ams_header.reference, 7);
        assert_eq!(meta_ams_message.supplementary_data, &[REFUSAL_REASON_CELL_CENSUS_STILL_IN_PROGRESS]);

        outbox.clear();
        registrar_state.registered_modules[1] = registered_module(1);
        registrar_state.noted_registrars[0] = Some(NotedRegistrar { unit_number: 1, address: 40 });

        assert_eq!(procedure.admit(&TestManagementInformationBase, &mut registrar_state, &module_registration.message(), Duration::from_secs(60), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 3);

        let (address, meta_ams_message) = transmitted(&outbox, 0);

        assert_eq!(address, 23);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::YouAreIn);
        assert_eq!(meta_ams_message.supplementary_data, &[2]);

        let (address, meta_ams_message) = transmitted(&outbox, 1);

        assert_eq!(address, 21);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::IAmStarting);
        assert_eq!(meta_ams_message.meta_ams_header.reference, module_identifier(2));
        assert_eq!(meta_ams_message.supplementary_data, &summary[..summary_length]);
        assert_eq!(transmitted(&outbox, 2).0, 40);
        assert_eq!(registrar_state.registered_modules[0].as_ref().unwrap().address, 23);

        outbox.clear();
        registrar_state.registered_modules[2] = registered_module(3);

        assert_eq!(procedure.admit(&TestManagementInformationBase, &mut registrar_state, &module_registration.message(), Duration::from_secs(60), &mut outbox), Ok(()));
        assert_eq!(transmitted(&outbox, 0).1.supplementary_data, &[REFUSAL_REASON_CELL_IS_FULL]);

        outbox.clear();

        let module_registration = TestMessage::new(MetaAmsProtocolDataUnitType::ModuleRegistration, VENTURE_NUMBER + 1, 0, 3, 7, &summary[..summary_length]);

        assert_eq!(procedure.admit(&TestManagementInformationBase, &mut registrar_state, &module_registration.message(), Duration::from_secs(60), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 0);
    }

    #[test]
    fn notes_started_modules() {
        let procedure = ModuleRegistrationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (mut module_state, meta_ams_module_state) = module_pools.states(1, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let mut summary = [0u8; 64];
        let summary_length = contact_summary(b"host:22", b"host:32", &mut summary);

        let i_am_starting = TestMessage::new(MetaAmsProtocolDataUnitType::IAmStarting, VENTURE_NUMBER, 0, 0, module_identifier(2), &summary[..summary_length]);

        assert_eq!(procedure.note_module(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &i_am_starting.message(), Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(module_state.noted_modules[0].as_ref().unwrap().meta_ams_address, Some(22));
        assert_eq!(module_state.noted_modules[0].as_ref().unwrap().best_fit_delivery_points[1], Some(32));
        assert_eq!(indications(&outbox).count(), 1);

        let (address, meta_ams_message) = transmitted(&outbox, 0);
        let module_status_list = ModuleStatusList::new(meta_ams_message.supplementary_data).unwrap();

        assert_eq!(address, 22);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::IAmHere);
        assert_eq!(module_status_list.validate(), Ok(()));
        assert_eq!(module_status_list.module_status_structures().next().unwrap().module_number(), 1);

        outbox.clear();

        let module_has_started = TestMessage::new(MetaAmsProtocolDataUnitType::ModuleHasStarted, VENTURE_NUMBER, 0, 0, module_identifier(3), &summary[..summary_length]);

        assert_eq!(procedure.note_module(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &module_has_started.message(), Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(module_state.noted_module_index(0, 3), Some(1));
        assert_eq!(transmission_count(&outbox), 0);

        let own = TestMessage::new(MetaAmsProtocolDataUnitType::IAmStarting, VENTURE_NUMBER, 0, 0, module_identifier(1), &summary[..summary_length]);

        assert_eq!(procedure.note_module(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &own.message(), Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(module_state.noted_module_index(0, 1), None);
    }

    #[test]
    fn notes_modules_present() {
        let procedure = ModuleRegistrationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut first_pools = ModulePools::new();
        let mut second_pools = ModulePools::new();
        let (first_module_state, first_meta_ams_module_state) = first_pools.states(1, Some(20));
        let (mut second_module_state, second_meta_ams_module_state) = second_pools.states(2, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let mut module_status_list = [0u8; 128];

        first_module_state.noted_subscriptions[0] = Some(noted_assertion(1, 5));
        first_module_state.noted_invitations[0] = Some(noted_assertion(1, 6));
        first_module_state.noted_invitations[1] = Some(noted_assertion(7, 6));

        let module_status_list_length = encode_module_status_list(&first_module_state, first_meta_ams_module_state.contact_summary(), &mut module_status_list).unwrap();
        let i_am_here = TestMessage::new(MetaAmsProtocolDataUnitType::IAmHere, VENTURE_NUMBER, 0, 3, 0, &module_status_list[..module_status_list_length]);

        assert_eq!(procedure.note_modules(&TestManagementInformationBase, &second_meta_ams_module_state, &mut second_module_state, &i_am_here.message(), &mut outbox), Ok(()));
        assert_eq!(second_module_state.noted_module_index(0, 1), Some(0));
        assert_eq!(second_module_state.noted_subscriptions[0], Some(noted_assertion(1, 5)));
        assert_eq!(second_module_state.noted_invitations[0], Some(noted_assertion(1, 6)));
        assert_eq!(second_module_state.noted_invitations[1], None);
        assert_eq!(indications(&outbox).count(), 3);

        let mut own_pools = ModulePools::new();
        let (mut own_module_state, own_meta_ams_module_state) = own_pools.states(1, Some(20));

        assert_eq!(procedure.note_modules(&TestManagementInformationBase, &own_meta_ams_module_state, &mut own_module_state, &i_am_here.message(), &mut outbox), Ok(()));
        assert_eq!(own_module_state.noted_modules[0], None);
    }

    #[test]
    fn forwards_started_modules_from_other_registrars() {
        let procedure = ModuleRegistrationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut registrar_pools = TestRegistrarPools::new();
        let registrar_state = registrar_pools.registrar_state();
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        registrar_state.registered_modules[0] = registered_module(1);
        registrar_state.noted_registrars[0] = Some(NotedRegistrar { unit_number: 1, address: 40 });

        let from_registrar = TestMessage::new(MetaAmsProtocolDataUnitType::IAmStarting, VENTURE_NUMBER, 1, 0, 0, &[]);

        assert_eq!(procedure.forward::<u32, ()>(&registrar_state, &from_registrar.message(), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 1);
        assert_eq!(transmitted(&outbox, 0).0, 21);

        outbox.clear();

        let from_member = TestMessage::new(MetaAmsProtocolDataUnitType::IAmStarting, VENTURE_NUMBER, 0, 3, module_identifier(1), &[]);

        assert_eq!(procedure.forward::<u32, ()>(&registrar_state, &from_member.message(), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 0);
    }

    #[test]
    fn reports_registration_deadline() {
        let procedure = ModuleRegistrationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (_module_state, mut meta_ams_module_state) = module_pools.states(1, None);

        meta_ams_module_state.registration_state = RegistrationState::Registering { query_number: 1, deadline: Duration::from_secs(9) };

        assert_eq!(procedure.next_expiration(&meta_ams_module_state), Some(Duration::from_secs(9)));

        meta_ams_module_state.registration_state = RegistrationState::Registered;

        assert_eq!(procedure.next_expiration(&meta_ams_module_state), None);
    }
}
