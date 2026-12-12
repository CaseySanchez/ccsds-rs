pub mod management_information_base;
pub mod module_state;
pub mod message_transmission_procedure;
pub mod publish_procedure;
pub mod remote_ams_private_message_transmission_procedure;
pub mod send_procedure;
pub mod query_procedure;
pub mod reply_procedure;
pub mod announce_procedure;
pub mod receive_procedure;

use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::module_state::NotedAssertion;
use crate::function::module_state::module_state::ModuleState;
use crate::protocol_data_unit::application_ams_message::ApplicationAmsMessageError;
use crate::protocol_data_unit::application_ams_message::CHECKSUM_LENGTH;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::ApplicationAmsMessageHeaderError;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::RESERVED;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::VERSION_NUMBER_APPLICATION_AMS;
use crate::protocol_data_unit::application_ams_message::application_ams_message_mut::ApplicationAmsMessageMut;
use crate::service::asynchronous_message_service::CONTINUUM_NUMBER_ALL_CONTINUA;
use crate::service::asynchronous_message_service::FaultExpression;
use crate::service::asynchronous_message_service::ROLE_NUMBER_ALL_ROLES;
use crate::service::asynchronous_message_service::SUBJECT_NUMBER_ALL_SUBJECTS;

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

#[cfg(test)]
pub(crate) mod test {
    use crate::function::Destination;
    use crate::function::MessageParameters;
    use crate::function::applicable_assertion;
    use crate::function::construct_application_ams_message;
    use crate::function::domain_includes;
    use crate::function::management_information_base::ModuleManagementInformationBase;
    use crate::function::module_state::NotedAssertion;
    use crate::function::module_state::NotedModule;
    use crate::protocol_data_unit::application_ams_message::application_ams_message::ApplicationAmsMessage;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;

    pub(crate) const LOCAL_CONTINUUM_NUMBER: u16 = 1;
    pub(crate) const RESTRICTED_SUBJECT_NUMBER: i16 = 99;
    pub(crate) const AUTHORIZED_ROLE_NUMBER: u8 = 9;

    pub(crate) struct TestManagementInformationBase;

    impl ModuleManagementInformationBase for TestManagementInformationBase {
        type Error = ();

        fn local_continuum_number(&self) -> u16 {
            LOCAL_CONTINUUM_NUMBER
        }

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
    }

    pub(crate) fn noted_module(unit_number: u16, module_number: u8, role_number: u8) -> NotedModule<u32> {
        let mut best_fit_delivery_points = [None; 16];

        best_fit_delivery_points[1] = Some(u32::from(module_number) * 100);

        NotedModule {
            unit_number,
            module_number,
            role_number,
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
