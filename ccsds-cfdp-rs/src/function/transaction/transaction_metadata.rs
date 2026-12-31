pub use crate::function::transaction::TransactionError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::METADATA_FIXED_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::metadata::Metadata;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::metadata_mut::MetadataMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::file_size_sensitive_data_item::FILE_SIZE_SENSITIVE_DATA_ITEM_LARGE_FILE_LENGTH;
use crate::protocol_data_unit::length_value_object::LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_object::TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_object::type_length_value_objects::TypeLengthValueObjects;
use crate::protocol_data_unit::type_length_value_object::type_length_value_objects_mut::TypeLengthValueObjectsMut;
use crate::protocol_data_unit::type_length_value_parameter::TYPE_LENGTH_VALUE_PARAMETER_TYPE_FAULT_HANDLER_OVERRIDE;
use crate::protocol_data_unit::type_length_value_parameter::TYPE_LENGTH_VALUE_PARAMETER_TYPE_FILESTORE_REQUEST;
use crate::protocol_data_unit::type_length_value_parameter::TYPE_LENGTH_VALUE_PARAMETER_TYPE_FLOW_LABEL;
use crate::protocol_data_unit::type_length_value_parameter::TYPE_LENGTH_VALUE_PARAMETER_TYPE_MESSAGE_TO_USER;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::FAULT_HANDLER_OVERRIDE_LENGTH;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::fault_handler_override::FaultHandlerOverride;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::fault_handler_override_mut::FaultHandlerOverrideMut;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::FILESTORE_REQUEST_MAXIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::filestore_request::FilestoreRequest;
use crate::service::cfdp_service::FilestoreRequestParameter;
use crate::service::cfdp_service::put_request::PutRequest;

/// The file names and options of a transaction, held as the parameter field of a Metadata PDU with the Large File flag set.
#[derive(Debug)]
pub struct TransactionMetadata<'s> {
    buffer: &'s mut [u8],
    length: usize,
}

impl<'s> TransactionMetadata<'s> {
    pub fn new(buffer: &'s mut [u8]) -> Self {
        Self { buffer, length: 0 }
    }

    pub fn clear(&mut self) {
        self.length = 0;
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn metadata(&self) -> Option<Metadata<'_>> {
        if self.length == 0 {
            return None;
        }

        Metadata::new(&self.buffer[..self.length], LargeFileFlag::LargeFile).ok()
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn source_file_name(&self) -> Option<&[u8]> {
        self.file_name(|metadata| metadata.into_source_file_name().ok().map(|source_file_name| source_file_name.value()))
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn destination_file_name(&self) -> Option<&[u8]> {
        self.file_name(|metadata| metadata.into_destination_file_name().ok().map(|destination_file_name| destination_file_name.value()))
    }

    fn file_name<'a>(&'a self, file_name: impl FnOnce(Metadata<'a>) -> Option<&'a [u8]>) -> Option<&'a [u8]> {
        self.metadata().and_then(file_name).filter(|file_name| !file_name.is_empty())
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn options(&self) -> TypeLengthValueObjects<'_> {
        match self.metadata().map(|metadata| metadata.options()) {
            Some(Ok(options)) => options,
            _ => TypeLengthValueObjects::new(&[]),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
    pub fn fault_handler_override(&self, condition_code: ConditionCode) -> Option<HandlerCode> {
        self.options()
            .flatten()
            .filter(|option| option.type_field() == TYPE_LENGTH_VALUE_PARAMETER_TYPE_FAULT_HANDLER_OVERRIDE)
            .filter_map(|option| FaultHandlerOverride::new(option.value()).ok())
            .find(|fault_handler_override| fault_handler_override.validate().is_ok() && fault_handler_override.condition_code() == condition_code)
            .map(|fault_handler_override| fault_handler_override.handler_code())
    }

    /// CCSDS 727.0-B-5 - 5.4.1 Filestore Request TLV
    pub fn filestore_request(&self, index: usize) -> Option<FilestoreRequestParameter<'_>> {
        self.options()
            .flatten()
            .filter(|option| option.type_field() == TYPE_LENGTH_VALUE_PARAMETER_TYPE_FILESTORE_REQUEST)
            .filter_map(|option| FilestoreRequest::new(option.value()).ok())
            .filter_map(|filestore_request| FilestoreRequestParameter::read(&filestore_request).ok())
            .nth(index)
    }

    /// CCSDS 727.0-B-5 - 4.6.1.2.3 Copy File Procedures at the Receiving Entity
    pub fn store(&mut self, source_file_name: &[u8], destination_file_name: &[u8], options: &[u8]) -> Result<(), TransactionError> {
        let options_start = match self.store_file_names(source_file_name, destination_file_name) {
            Ok(options_start) => options_start,
            Err(transaction_error) => return Err(transaction_error),
        };

        let options_end = options_start + options.len();

        match self.buffer.get_mut(options_start..options_end) {
            Some(options_buffer) => options_buffer.copy_from_slice(options),
            None => return Err(TransactionError::MetadataTooLong),
        }

        self.length = options_end;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.3 Put Procedures
    pub fn store_put_request(&mut self, put_request: &PutRequest<'_>) -> Result<(), TransactionError> {
        let options_start = match self.store_file_names(put_request.source_file_name.unwrap_or_default(), put_request.destination_file_name.unwrap_or_default()) {
            Ok(options_start) => options_start,
            Err(transaction_error) => return Err(transaction_error),
        };

        let mut options_end = options_start;

        for filestore_request in put_request.filestore_requests {
            let mut filestore_request_octets = [0u8; FILESTORE_REQUEST_MAXIMUM_LENGTH];

            let filestore_request_octets = match filestore_request.write(&mut filestore_request_octets) {
                Ok(filestore_request_octets) => filestore_request_octets,
                Err(_) => return Err(TransactionError::MetadataTooLong),
            };

            options_end = match self.store_option(options_end, TYPE_LENGTH_VALUE_PARAMETER_TYPE_FILESTORE_REQUEST, filestore_request_octets) {
                Ok(options_end) => options_end,
                Err(transaction_error) => return Err(transaction_error),
            };
        }

        for message_to_user in put_request.messages_to_user {
            options_end = match self.store_option(options_end, TYPE_LENGTH_VALUE_PARAMETER_TYPE_MESSAGE_TO_USER, message_to_user) {
                Ok(options_end) => options_end,
                Err(transaction_error) => return Err(transaction_error),
            };
        }

        for fault_handler_override in put_request.fault_handler_overrides {
            let mut fault_handler_override_octets = [0u8; FAULT_HANDLER_OVERRIDE_LENGTH];

            let mut fault_handler_override_view = match FaultHandlerOverrideMut::new(&mut fault_handler_override_octets) {
                Ok(fault_handler_override_view) => fault_handler_override_view,
                Err(_) => unreachable!(),
            };

            fault_handler_override_view.set_condition_code(fault_handler_override.condition_code);
            fault_handler_override_view.set_handler_code(fault_handler_override.handler_code);

            options_end = match self.store_option(options_end, TYPE_LENGTH_VALUE_PARAMETER_TYPE_FAULT_HANDLER_OVERRIDE, &fault_handler_override_octets) {
                Ok(options_end) => options_end,
                Err(transaction_error) => return Err(transaction_error),
            };
        }

        if let Some(flow_label) = put_request.flow_label {
            options_end = match self.store_option(options_end, TYPE_LENGTH_VALUE_PARAMETER_TYPE_FLOW_LABEL, flow_label) {
                Ok(options_end) => options_end,
                Err(transaction_error) => return Err(transaction_error),
            };
        }

        self.length = options_end;

        Ok(())
    }

    fn store_file_names(&mut self, source_file_name: &[u8], destination_file_name: &[u8]) -> Result<usize, TransactionError> {
        self.length = 0;

        let options_start = METADATA_FIXED_LENGTH + FILE_SIZE_SENSITIVE_DATA_ITEM_LARGE_FILE_LENGTH + 2 * LENGTH_VALUE_OBJECT_MINIMUM_LENGTH + source_file_name.len() + destination_file_name.len();

        let metadata_buffer = match self.buffer.get_mut(..options_start) {
            Some(metadata_buffer) => metadata_buffer,
            None => return Err(TransactionError::MetadataTooLong),
        };

        metadata_buffer.fill(0);

        let mut metadata = match MetadataMut::new(metadata_buffer, LargeFileFlag::LargeFile) {
            Ok(metadata) => metadata,
            Err(_) => return Err(TransactionError::MetadataTooLong),
        };

        if metadata.set_source_file_name(source_file_name).is_err() || metadata.set_destination_file_name(destination_file_name).is_err() {
            return Err(TransactionError::MetadataTooLong);
        }

        Ok(options_start)
    }

    fn store_option(&mut self, option_start: usize, type_field: u8, value: &[u8]) -> Result<usize, TransactionError> {
        let option_end = option_start + TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH + value.len();

        let option_buffer = match self.buffer.get_mut(option_start..option_end) {
            Some(option_buffer) => option_buffer,
            None => return Err(TransactionError::MetadataTooLong),
        };

        match TypeLengthValueObjectsMut::new(option_buffer).push(type_field, value) {
            Ok(()) => Ok(option_end),
            Err(_) => Err(TransactionError::MetadataTooLong),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::transaction::TransactionError;
    use crate::function::transaction::transaction_metadata::TransactionMetadata;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
    use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;
    use crate::service::cfdp_service::FaultHandlerOverrideParameter;
    use crate::service::cfdp_service::FilestoreRequestParameter;
    use crate::service::cfdp_service::messages_to_user::MessagesToUser;
    use crate::service::cfdp_service::put_request::PutRequest;

    #[test]
    fn stores_put_request() {
        let fault_handler_overrides = [FaultHandlerOverrideParameter {
            condition_code: ConditionCode::NakLimitReached,
            handler_code: HandlerCode::AbandonTransaction,
        }];
        let filestore_requests = [FilestoreRequestParameter {
            action_code: ActionCode::RenameFile,
            first_file_name: b"b",
            second_file_name: Some(b"c"),
        }];
        let put_request = PutRequest::new(2, Some(b"a"), Some(b"b"), None, &fault_handler_overrides, Some(&[7]), None, None, &[b"hello"], &filestore_requests).unwrap();
        let mut buffer = [0u8; 64];
        let mut transaction_metadata = TransactionMetadata::new(&mut buffer);

        assert!(transaction_metadata.metadata().is_none());
        assert_eq!(transaction_metadata.options().count(), 0);
        assert_eq!(transaction_metadata.store_put_request(&put_request), Ok(()));
        assert_eq!(transaction_metadata.source_file_name(), Some(&b"a"[..]));
        assert_eq!(transaction_metadata.destination_file_name(), Some(&b"b"[..]));
        assert_eq!(transaction_metadata.options().count(), 4);
        assert_eq!(MessagesToUser::new(transaction_metadata.options().buffer()).next(), Some(&b"hello"[..]));
        assert_eq!(transaction_metadata.fault_handler_override(ConditionCode::NakLimitReached), Some(HandlerCode::AbandonTransaction));
        assert_eq!(transaction_metadata.fault_handler_override(ConditionCode::CheckLimitReached), None);
        assert_eq!(transaction_metadata.filestore_request(0), Some(filestore_requests[0]));
        assert_eq!(transaction_metadata.filestore_request(1), None);

        transaction_metadata.clear();

        assert!(transaction_metadata.metadata().is_none());
    }

    #[test]
    fn omits_absent_file_names() {
        let mut buffer = [0u8; 14];
        let mut transaction_metadata = TransactionMetadata::new(&mut buffer);

        assert_eq!(transaction_metadata.store(b"", b"", &[5, 1, 9]), Ok(()));
        assert_eq!(transaction_metadata.source_file_name(), None);
        assert_eq!(transaction_metadata.destination_file_name(), None);
        assert_eq!(transaction_metadata.options().buffer(), &[5, 1, 9]);
        assert_eq!(transaction_metadata.store(b"a", b"", &[5, 1, 9]), Err(TransactionError::MetadataTooLong));
        assert!(transaction_metadata.metadata().is_none());
    }
}
