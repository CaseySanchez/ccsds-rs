/// Declares a `UserOperationStorage` in the enclosing scope.
macro_rules! storage {
    ($storage:ident) => {
        let mut buffer = [0u8; 1024];
        let mut messages_to_user = [&[][..]; 16];
        let mut filestore_requests = [crate::service::cfdp_service::FilestoreRequestParameter {
            action_code: crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode::CreateFile,
            first_file_name: &[],
            second_file_name: None,
        }; 4];
        let mut fault_handler_overrides = [crate::service::cfdp_service::FaultHandlerOverrideParameter {
            condition_code: crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode::NoError,
            handler_code: crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode::IgnoreError,
        }; 4];
        let $storage = crate::function::user_operation::user_operation_storage::UserOperationStorage::new(&mut buffer, &mut messages_to_user, &mut filestore_requests, &mut fault_handler_overrides);
    };
}

pub(crate) use storage;

/// Declares the Metadata-Recv.indication that conveys the messages of `put_request` in the enclosing scope.
macro_rules! conveyed {
    ($metadata_received_indication:ident, $put_request:expr, $transaction_identifier:expr) => {
        let mut options = [0u8; 1024];
        let mut type_length_value_objects = crate::protocol_data_unit::type_length_value_object::type_length_value_objects_mut::TypeLengthValueObjectsMut::new(&mut options);

        for message_to_user in $put_request.messages_to_user {
            type_length_value_objects.push(crate::protocol_data_unit::type_length_value_parameter::TYPE_LENGTH_VALUE_PARAMETER_TYPE_MESSAGE_TO_USER, message_to_user).unwrap();
        }

        let options_length = type_length_value_objects.length();
        let $metadata_received_indication = crate::service::cfdp_service::metadata_received_indication::MetadataReceivedIndication::new(
            $transaction_identifier,
            $transaction_identifier.source_entity_identifier,
            $put_request.source_file_name.map(|_| 4),
            $put_request.source_file_name,
            $put_request.destination_file_name,
            crate::service::cfdp_service::messages_to_user::MessagesToUser::new(&options[..options_length]),
        );
    };
}

pub(crate) use conveyed;
