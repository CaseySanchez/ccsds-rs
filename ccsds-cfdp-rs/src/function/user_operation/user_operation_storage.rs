use crate::function::user_operation::UserOperationError;
use crate::function::user_operation::user_operation_message::UserOperationMessage;
use crate::service::cfdp_service::FaultHandlerOverrideParameter;
use crate::service::cfdp_service::FilestoreRequestParameter;

/// The caller-supplied storage of the parameters of one Put.request.
#[derive(Debug)]
pub struct UserOperationStorage<'a> {
    buffer: &'a mut [u8],
    messages_to_user: &'a mut [&'a [u8]],
    message_to_user_count: usize,
    filestore_requests: &'a mut [FilestoreRequestParameter<'a>],
    filestore_request_count: usize,
    fault_handler_overrides: &'a mut [FaultHandlerOverrideParameter],
    fault_handler_override_count: usize,
}

/// The parameters of a Put.request that a `UserOperationStorage` holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoredParameters<'a> {
    pub messages_to_user: &'a [&'a [u8]],
    pub filestore_requests: &'a [FilestoreRequestParameter<'a>],
    pub fault_handler_overrides: &'a [FaultHandlerOverrideParameter],
}

impl<'a> UserOperationStorage<'a> {
    pub fn new(buffer: &'a mut [u8], messages_to_user: &'a mut [&'a [u8]], filestore_requests: &'a mut [FilestoreRequestParameter<'a>], fault_handler_overrides: &'a mut [FaultHandlerOverrideParameter]) -> Self {
        Self {
            buffer,
            messages_to_user,
            message_to_user_count: 0,
            filestore_requests,
            filestore_request_count: 0,
            fault_handler_overrides,
            fault_handler_override_count: 0,
        }
    }

    /// CCSDS 727.0-B-5 - 6.1 Reserved CFDP Message Format
    pub fn push_message(&mut self, user_operation_message: &UserOperationMessage<'_>) -> Result<(), UserOperationError> {
        let message_to_user_length = match user_operation_message.write(self.buffer) {
            Ok(message_to_user) => message_to_user.len(),
            Err(user_operation_error) => return Err(user_operation_error),
        };

        let (message_to_user, buffer) = core::mem::take(&mut self.buffer).split_at_mut(message_to_user_length);

        self.buffer = buffer;

        self.push_message_to_user(message_to_user)
    }

    /// CCSDS 727.0-B-5 - 3.2.14 Messages to User
    pub fn push_message_to_user(&mut self, message_to_user: &'a [u8]) -> Result<(), UserOperationError> {
        match self.messages_to_user.get_mut(self.message_to_user_count) {
            Some(slot) => *slot = message_to_user,
            None => return Err(UserOperationError::MessageToUserPoolFull),
        }

        self.message_to_user_count += 1;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 3.2.15 Filestore Requests
    pub fn push_filestore_request(&mut self, filestore_request: FilestoreRequestParameter<'a>) -> Result<(), UserOperationError> {
        match self.filestore_requests.get_mut(self.filestore_request_count) {
            Some(slot) => *slot = filestore_request,
            None => return Err(UserOperationError::FilestoreRequestPoolFull),
        }

        self.filestore_request_count += 1;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 3.2.12 Fault Handler Overrides
    pub fn push_fault_handler_override(&mut self, fault_handler_override: FaultHandlerOverrideParameter) -> Result<(), UserOperationError> {
        match self.fault_handler_overrides.get_mut(self.fault_handler_override_count) {
            Some(slot) => *slot = fault_handler_override,
            None => return Err(UserOperationError::FaultHandlerOverridePoolFull),
        }

        self.fault_handler_override_count += 1;

        Ok(())
    }

    pub fn into_parameters(self) -> StoredParameters<'a> {
        StoredParameters {
            messages_to_user: &self.messages_to_user[..self.message_to_user_count],
            filestore_requests: &self.filestore_requests[..self.filestore_request_count],
            fault_handler_overrides: &self.fault_handler_overrides[..self.fault_handler_override_count],
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::user_operation::UserOperationError;
    use crate::function::user_operation::user_operation_message::UserOperationMessage;
    use crate::function::user_operation::user_operation_storage::UserOperationStorage;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
    use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;
    use crate::service::cfdp_service::FaultHandlerOverrideParameter;
    use crate::service::cfdp_service::FilestoreRequestParameter;

    const FILESTORE_REQUEST: FilestoreRequestParameter<'static> = FilestoreRequestParameter {
        action_code: ActionCode::CreateFile,
        first_file_name: b"a",
        second_file_name: None,
    };
    const FAULT_HANDLER_OVERRIDE: FaultHandlerOverrideParameter = FaultHandlerOverrideParameter {
        condition_code: ConditionCode::NakLimitReached,
        handler_code: HandlerCode::IgnoreError,
    };

    #[test]
    fn holds_parameters_until_each_pool_is_full() {
        let mut buffer = [0u8; 9];
        let mut messages_to_user = [&[][..]; 2];
        let mut filestore_requests = [FILESTORE_REQUEST; 1];
        let mut fault_handler_overrides = [FAULT_HANDLER_OVERRIDE; 1];
        let mut storage = UserOperationStorage::new(&mut buffer, &mut messages_to_user, &mut filestore_requests, &mut fault_handler_overrides);

        assert_eq!(storage.push_message(&UserOperationMessage::ProxyPutCancel), Ok(()));
        assert_eq!(storage.push_message(&UserOperationMessage::ProxyPutCancel), Err(UserOperationError::BufferTooSmall));
        assert_eq!(storage.push_message_to_user(&[1]), Ok(()));
        assert_eq!(storage.push_message_to_user(&[2]), Err(UserOperationError::MessageToUserPoolFull));
        assert_eq!(storage.push_filestore_request(FILESTORE_REQUEST), Ok(()));
        assert_eq!(storage.push_filestore_request(FILESTORE_REQUEST), Err(UserOperationError::FilestoreRequestPoolFull));
        assert_eq!(storage.push_fault_handler_override(FAULT_HANDLER_OVERRIDE), Ok(()));
        assert_eq!(storage.push_fault_handler_override(FAULT_HANDLER_OVERRIDE), Err(UserOperationError::FaultHandlerOverridePoolFull));

        let stored_parameters = storage.into_parameters();

        assert_eq!(stored_parameters.messages_to_user, &[&[0x63, 0x66, 0x64, 0x70, 0x09][..], &[1]]);
        assert_eq!(stored_parameters.filestore_requests, &[FILESTORE_REQUEST]);
        assert_eq!(stored_parameters.fault_handler_overrides, &[FAULT_HANDLER_OVERRIDE]);
    }

    #[test]
    fn holds_nothing_initially() {
        let stored_parameters = UserOperationStorage::new(&mut [], &mut [], &mut [], &mut []).into_parameters();

        assert!(stored_parameters.messages_to_user.is_empty());
        assert!(stored_parameters.filestore_requests.is_empty());
        assert!(stored_parameters.fault_handler_overrides.is_empty());
    }
}
