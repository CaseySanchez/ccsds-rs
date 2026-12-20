pub use crate::function::receive_procedure::ReceiveProcedureError;
pub use crate::service::asynchronous_message_service::message_indication::MessageIndication;
pub use crate::service::asynchronous_message_service::query_indication::QueryIndication;
pub use crate::service::asynchronous_message_service::reply_indication::ReplyIndication;

use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::module_state::module_state::ModuleState;
use crate::protocol_data_unit::application_ams_message::application_ams_message::ApplicationAmsMessage;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;
use crate::service::asynchronous_message_service::FaultExpression;
use crate::service::asynchronous_message_service::ROLE_NUMBER_REMOTE_AMS;

/// CCSDS 735.1-B-1 - 4.3.8 Receive
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reception<'b> {
    MessageIndication(MessageIndication<&'b [u8]>),
    QueryIndication(QueryIndication<&'b [u8]>),
    ReplyIndication(ReplyIndication<&'b [u8]>),
}

/// CCSDS 735.1-B-1 - 4.3.8 Receive
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReceiveProcedure;

impl ReceiveProcedure {
    /// CCSDS 735.1-B-1 - 4.3.8 Receive
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.3.8 Receive
    pub fn receive<'b, ManagementInformationBase: ModuleManagementInformationBase, Address>(&self, management_information_base: &ManagementInformationBase, module_state: &mut ModuleState<'_, Address>, transport_service_data_unit: &[u8], buffer: &'b mut [u8]) -> Result<Reception<'b>, ReceiveProcedureError<ManagementInformationBase::Error>> {
        let application_ams_message = match Self::application_ams_message(transport_service_data_unit) {
            Ok(application_ams_message) => application_ams_message,
            Err(receive_procedure_error) => return Err(receive_procedure_error),
        };

        let application_ams_message_header = application_ams_message.application_ams_message_header();
        let source_continuum_number = application_ams_message_header.source_continuum_number();
        let subject_number = application_ams_message_header.message_subject_number();

        let source_role_number = if source_continuum_number == management_information_base.local_continuum_number() {
            match module_state.noted_module_index(application_ams_message_header.source_unit_number(), application_ams_message_header.source_module_number()) {
                Some(noted_module_index) => module_state.noted_module(noted_module_index).map(|noted_module| noted_module.role_number),
                None => None,
            }
        } else {
            None
        };

        if !management_information_base.is_authorized_sender(subject_number, source_role_number) {
            return Err(ReceiveProcedureError::Fault(FaultExpression::SourceNotAuthorizedSender));
        }

        let application_data = match application_ams_message.application_data() {
            Ok(application_data) => application_data,
            Err(application_ams_message_error) => return Err(ReceiveProcedureError::ApplicationAmsMessageError(application_ams_message_error)),
        };

        let application_ams_message = if source_role_number == Some(ROLE_NUMBER_REMOTE_AMS) {
            match Self::application_ams_message(application_data) {
                Ok(application_ams_message) => application_ams_message,
                Err(receive_procedure_error) => return Err(receive_procedure_error),
            }
        } else {
            application_ams_message
        };

        let application_ams_message_header = application_ams_message.application_ams_message_header();
        let subject_number = application_ams_message_header.message_subject_number();
        let context_number = application_ams_message_header.context_number();

        let application_data = match application_ams_message.application_data() {
            Ok(application_data) => application_data,
            Err(application_ams_message_error) => return Err(ReceiveProcedureError::ApplicationAmsMessageError(application_ams_message_error)),
        };

        let application_data_length = match management_information_base.decode_application_data(subject_number, application_data, buffer) {
            Ok(application_data_length) => application_data_length,
            Err(management_information_base_error) => return Err(ReceiveProcedureError::ManagementInformationBaseError(management_information_base_error)),
        };

        let application_data_length = match u16::try_from(application_data_length) {
            Ok(application_data_length) => application_data_length,
            Err(_) => return Err(ReceiveProcedureError::InvalidApplicationDataLength),
        };

        let application_data = match buffer.get(..usize::from(application_data_length)) {
            Some(application_data) => application_data,
            None => return Err(ReceiveProcedureError::InvalidApplicationDataLength),
        };

        let continuum_number_of_source = application_ams_message_header.source_continuum_number();
        let unit_number_of_source = application_ams_message_header.source_unit_number();
        let module_number_of_source = application_ams_message_header.source_module_number();
        let priority = application_ams_message_header.priority();
        let flow_label = application_ams_message_header.flow_label();

        let reception = match application_ams_message_header.message_type() {
            MessageType::Reply => {
                module_state.forget_pending_query(context_number);

                match ReplyIndication::new(continuum_number_of_source, unit_number_of_source, module_number_of_source, subject_number, priority, flow_label, application_data_length, Some(application_data), context_number) {
                    Ok(reply_indication) => Reception::ReplyIndication(reply_indication),
                    Err(asynchronous_message_service_error) => return Err(ReceiveProcedureError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
                }
            },
            MessageType::Query => match QueryIndication::new(continuum_number_of_source, unit_number_of_source, module_number_of_source, subject_number, priority, flow_label, application_data_length, Some(application_data), context_number) {
                Ok(query_indication) => Reception::QueryIndication(query_indication),
                Err(asynchronous_message_service_error) => return Err(ReceiveProcedureError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
            },
            _ => {
                let context = if context_number == 0 { None } else { Some(context_number) };

                match MessageIndication::new(continuum_number_of_source, unit_number_of_source, module_number_of_source, subject_number, priority, flow_label, application_data_length, Some(application_data), context) {
                    Ok(message_indication) => Reception::MessageIndication(message_indication),
                    Err(asynchronous_message_service_error) => return Err(ReceiveProcedureError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
                }
            },
        };

        Ok(reception)
    }

    /// CCSDS 735.1-B-1 - 4.1 General
    fn application_ams_message<ManagementInformationBaseError>(buffer: &[u8]) -> Result<ApplicationAmsMessage<'_>, ReceiveProcedureError<ManagementInformationBaseError>> {
        let application_ams_message = match ApplicationAmsMessage::new(buffer) {
            Ok(application_ams_message) => application_ams_message,
            Err(application_ams_message_error) => return Err(ReceiveProcedureError::ApplicationAmsMessageError(application_ams_message_error)),
        };

        match application_ams_message.validate() {
            Ok(()) => Ok(application_ams_message),
            Err(application_ams_message_error) => Err(ReceiveProcedureError::ApplicationAmsMessageError(application_ams_message_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::MessageParameters;
    use crate::function::construct_application_ams_message;
    use crate::function::module_state::PendingQuery;
    use crate::function::module_state::module_state::ModuleState;
    use crate::function::receive_procedure::ReceiveProcedureError;
    use crate::function::receive_procedure::receive_procedure::ReceiveProcedure;
    use crate::function::receive_procedure::receive_procedure::Reception;
    use crate::function::test::AUTHORIZED_ROLE_NUMBER;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::RESTRICTED_SUBJECT_NUMBER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::noted_module;
    use crate::protocol_data_unit::application_ams_message::ApplicationAmsMessageError;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::ROLE_NUMBER_REMOTE_AMS;

    fn message(message_type: MessageType, source_module_number: u8, subject_number: i16, context_number: u32, application_data: &[u8], checksum_flag: bool, buffer: &mut [u8]) -> usize {
        let message_parameters = MessageParameters {
            message_type,
            priority: 3,
            flow_label: 4,
            source_continuum_number: LOCAL_CONTINUUM_NUMBER,
            source_unit_number: 0,
            source_module_number,
            context_number,
            subject_number,
            application_data,
        };

        construct_application_ams_message(&TestManagementInformationBase, &message_parameters, checksum_flag, buffer).unwrap()
    }

    #[test]
    fn delivers_each_message_type() {
        let mut noted_modules = [Some(noted_module(0, 2, 3))];
        let mut pending_queries = [Some(PendingQuery { context: 7, deadline: None })];
        let mut module_state = ModuleState::new(0, 1, 3, &mut noted_modules, &mut [], &mut [], &mut pending_queries);
        let mut transport_service_data_unit = [0u8; 32];
        let mut buffer = [0u8; 32];

        let length = message(MessageType::Unary, 2, 5, 0, &[1, 2], true, &mut transport_service_data_unit);

        match ReceiveProcedure::new().receive(&TestManagementInformationBase, &mut module_state, &transport_service_data_unit[..length], &mut buffer).unwrap() {
            Reception::MessageIndication(message_indication) => {
                assert_eq!(message_indication.module_number_of_source, 2);
                assert_eq!(message_indication.priority, 3);
                assert_eq!(message_indication.flow_label, 4);
                assert_eq!(message_indication.application_data, Some(&[1u8, 2][..]));
                assert_eq!(message_indication.context, None);
            },
            reception => panic!("unexpected reception: {:?}", reception),
        }

        let length = message(MessageType::Query, 2, 5, 9, &[], false, &mut transport_service_data_unit);

        assert!(matches!(ReceiveProcedure::new().receive(&TestManagementInformationBase, &mut module_state, &transport_service_data_unit[..length], &mut buffer), Ok(Reception::QueryIndication(query_indication)) if query_indication.context == 9));

        let length = message(MessageType::Reply, 2, 5, 7, &[], false, &mut transport_service_data_unit);

        assert!(matches!(ReceiveProcedure::new().receive(&TestManagementInformationBase, &mut module_state, &transport_service_data_unit[..length], &mut buffer), Ok(Reception::ReplyIndication(reply_indication)) if reply_indication.context == 7));
        assert!(!module_state.is_pending_query(7));
    }

    #[test]
    fn unwraps_message_from_remote_ams_gateway() {
        let mut noted_modules = [Some(noted_module(0, 2, ROLE_NUMBER_REMOTE_AMS))];
        let mut module_state = ModuleState::new(0, 1, 3, &mut noted_modules, &mut [], &mut [], &mut []);
        let mut encapsulated_application_ams_message = [0u8; 32];
        let mut transport_service_data_unit = [0u8; 64];
        let mut buffer = [0u8; 32];

        let encapsulated_length = message(MessageType::Unary, 7, 6, 0, &[9], false, &mut encapsulated_application_ams_message);
        let length = message(MessageType::Unary, 2, 5, 0, &encapsulated_application_ams_message[..encapsulated_length], false, &mut transport_service_data_unit);

        match ReceiveProcedure::new().receive(&TestManagementInformationBase, &mut module_state, &transport_service_data_unit[..length], &mut buffer).unwrap() {
            Reception::MessageIndication(message_indication) => {
                assert_eq!(message_indication.module_number_of_source, 7);
                assert_eq!(message_indication.subject_number, 6);
                assert_eq!(message_indication.application_data, Some(&[9u8][..]));
            },
            reception => panic!("unexpected reception: {:?}", reception),
        }
    }

    #[test]
    fn rejects_unauthorized_or_ill_formed_messages() {
        let mut noted_modules = [Some(noted_module(0, 2, 3)), Some(noted_module(0, 3, AUTHORIZED_ROLE_NUMBER))];
        let mut module_state = ModuleState::new(0, 1, 3, &mut noted_modules, &mut [], &mut [], &mut []);
        let mut transport_service_data_unit = [0u8; 32];
        let mut buffer = [0u8; 32];

        let length = message(MessageType::Unary, 2, RESTRICTED_SUBJECT_NUMBER, 0, &[], false, &mut transport_service_data_unit);

        assert_eq!(ReceiveProcedure::new().receive(&TestManagementInformationBase, &mut module_state, &transport_service_data_unit[..length], &mut buffer).err(), Some(ReceiveProcedureError::Fault(FaultExpression::SourceNotAuthorizedSender)));

        let length = message(MessageType::Unary, 3, RESTRICTED_SUBJECT_NUMBER, 0, &[], false, &mut transport_service_data_unit);

        assert!(ReceiveProcedure::new().receive(&TestManagementInformationBase, &mut module_state, &transport_service_data_unit[..length], &mut buffer).is_ok());

        let length = message(MessageType::Unary, 2, 5, 0, &[1], true, &mut transport_service_data_unit);

        transport_service_data_unit[16] ^= 0xFF;

        assert_eq!(ReceiveProcedure::new().receive(&TestManagementInformationBase, &mut module_state, &transport_service_data_unit[..length], &mut buffer).err(), Some(ReceiveProcedureError::ApplicationAmsMessageError(ApplicationAmsMessageError::ChecksumMismatch)));
        assert!(matches!(ReceiveProcedure::new().receive(&TestManagementInformationBase, &mut module_state, &transport_service_data_unit[..10], &mut buffer), Err(ReceiveProcedureError::ApplicationAmsMessageError(_))));
    }
}
