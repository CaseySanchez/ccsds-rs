use crate::function::user_operation::UserOperationError;
use crate::function::user_operation::user_operation_message::UserOperationMessage;
use crate::function::user_operation::user_operation_message::UserOperationMessages;
use crate::function::user_operation::user_operation_storage::UserOperationStorage;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_response::SuspensionIndicator;
use crate::service::cfdp_service::TransactionIdentifier;
use crate::service::cfdp_service::metadata_received_indication::MetadataReceivedIndication;
use crate::service::cfdp_service::put_request::PutRequest;

/// CCSDS 727.0-B-5 - 6.5 Remote Suspend Operations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RemoteSuspendOperation;

impl RemoteSuspendOperation {
    /// CCSDS 727.0-B-5 - 6.5.3 Initiating a Remote Suspend
    pub fn initiate<'a>(&self, remote_entity_identifier: u64, transaction_identifier: TransactionIdentifier, mut storage: UserOperationStorage<'a>) -> Result<PutRequest<'a>, UserOperationError> {
        if let Err(user_operation_error) = storage.push_message(&UserOperationMessage::RemoteSuspendRequest(transaction_identifier)) {
            return Err(user_operation_error);
        }

        match PutRequest::new(remote_entity_identifier, None, None, None, &[], None, Some(TransmissionMode::Acknowledged), None, storage.into_parameters().messages_to_user, &[]) {
            Ok(put_request) => Ok(put_request),
            Err(cfdp_service_error) => Err(UserOperationError::CfdpServiceError(cfdp_service_error)),
        }
    }

    /// CCSDS 727.0-B-5 - 6.5.4 Responding to a Remote Suspend Request
    pub fn requested_transaction(&self, metadata_received_indication: &MetadataReceivedIndication<'_>) -> Option<TransactionIdentifier> {
        UserOperationMessages::new(metadata_received_indication.messages_to_user).find_map(|user_operation_message| match user_operation_message {
            UserOperationMessage::RemoteSuspendRequest(transaction_identifier) => Some(transaction_identifier),
            _ => None,
        })
    }

    /// CCSDS 727.0-B-5 - 6.5.4 Responding to a Remote Suspend Request
    pub fn respond<'a>(&self, metadata_received_indication: &MetadataReceivedIndication<'_>, suspension_indicator: SuspensionIndicator, transaction_status: TransactionStatus, mut storage: UserOperationStorage<'a>) -> Result<Option<PutRequest<'a>>, UserOperationError> {
        let transaction_identifier = match self.requested_transaction(metadata_received_indication) {
            Some(transaction_identifier) => transaction_identifier,
            None => return Ok(None),
        };

        let remote_suspend_response = UserOperationMessage::RemoteSuspendResponse {
            suspension_indicator,
            transaction_status,
            transaction_identifier,
        };

        if let Err(user_operation_error) = storage.push_message(&remote_suspend_response) {
            return Err(user_operation_error);
        }

        if let Err(user_operation_error) = storage.push_message(&UserOperationMessage::OriginatingTransactionIdentifier(metadata_received_indication.transaction_identifier)) {
            return Err(user_operation_error);
        }

        match PutRequest::new(metadata_received_indication.source_entity_identifier, None, None, None, &[], None, None, None, storage.into_parameters().messages_to_user, &[]) {
            Ok(put_request) => Ok(Some(put_request)),
            Err(cfdp_service_error) => Err(UserOperationError::CfdpServiceError(cfdp_service_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::user_operation::test_support::conveyed;
    use crate::function::user_operation::test_support::storage;
    use crate::function::user_operation::remote_suspend_operation::RemoteSuspendOperation;
    use crate::function::user_operation::user_operation_message::UserOperationMessage;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_response::SuspensionIndicator;
    use crate::service::cfdp_service::TransactionIdentifier;

    const ORIGINATING: TransactionIdentifier = TransactionIdentifier {
        source_entity_identifier: 1,
        transaction_sequence_number: 300,
    };
    const OTHER: TransactionIdentifier = TransactionIdentifier {
        source_entity_identifier: 2,
        transaction_sequence_number: 5,
    };

    #[test]
    fn responds_with_the_suspension_status() {
        storage!(storage);

        let put_request = RemoteSuspendOperation.initiate(2, OTHER, storage).unwrap();

        assert_eq!(put_request.destination_entity_identifier, 2);
        assert_eq!(put_request.transmission_mode, Some(TransmissionMode::Acknowledged));

        conveyed!(metadata_received_indication, put_request, ORIGINATING);

        assert_eq!(RemoteSuspendOperation.requested_transaction(&metadata_received_indication), Some(OTHER));

        storage!(storage);

        let put_request = RemoteSuspendOperation.respond(&metadata_received_indication, SuspensionIndicator::Suspended, TransactionStatus::Active, storage).unwrap().unwrap();

        assert_eq!(put_request.destination_entity_identifier, 1);
        assert_eq!(
            UserOperationMessage::read(put_request.messages_to_user[0]),
            Some(UserOperationMessage::RemoteSuspendResponse {
                suspension_indicator: SuspensionIndicator::Suspended,
                transaction_status: TransactionStatus::Active,
                transaction_identifier: OTHER,
            })
        );
        assert_eq!(UserOperationMessage::read(put_request.messages_to_user[1]), Some(UserOperationMessage::OriginatingTransactionIdentifier(ORIGINATING)));

        conveyed!(metadata_received_indication, put_request, ORIGINATING);
        storage!(storage);

        assert_eq!(RemoteSuspendOperation.respond(&metadata_received_indication, SuspensionIndicator::Suspended, TransactionStatus::Active, storage), Ok(None));
    }
}
