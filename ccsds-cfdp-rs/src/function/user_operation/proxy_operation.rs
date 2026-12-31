use crate::function::user_operation::UserOperationError;
use crate::function::user_operation::user_operation_message::UserOperationMessage;
use crate::function::user_operation::user_operation_message::UserOperationMessages;
use crate::function::user_operation::user_operation_storage::UserOperationStorage;
use crate::service::cfdp_service::TransactionIdentifier;
use crate::service::cfdp_service::cancel_request::CancelRequest;
use crate::service::cfdp_service::metadata_received_indication::MetadataReceivedIndication;
use crate::service::cfdp_service::put_request::PutRequest;
use crate::service::cfdp_service::transaction_finished_indication::TransactionFinishedIndication;

/// CCSDS 727.0-B-5 - 6.2.7 Responding to a Proxy Put Cancel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProxyTransaction {
    pub originating_transaction_identifier: TransactionIdentifier,
    pub transaction_identifier: TransactionIdentifier,
}

/// CCSDS 727.0-B-5 - 6.2 Proxy Operation
#[derive(Debug)]
pub struct ProxyOperation<'s> {
    proxy_transactions: &'s mut [Option<ProxyTransaction>],
}

impl<'s> ProxyOperation<'s> {
    /// CCSDS 727.0-B-5 - 6.2 Proxy Operation
    pub fn new(proxy_transactions: &'s mut [Option<ProxyTransaction>]) -> Self {
        Self { proxy_transactions }
    }

    /// CCSDS 727.0-B-5 - 6.2.3 Initiating a Proxy Operation
    pub fn initiate<'a>(&self, respondent_entity_identifier: u64, put_request: &PutRequest<'_>, mut storage: UserOperationStorage<'a>) -> Result<PutRequest<'a>, UserOperationError> {
        let user_operation_message = UserOperationMessage::ProxyPutRequest {
            destination_entity_identifier: put_request.destination_entity_identifier,
            source_file_name: put_request.source_file_name,
            destination_file_name: put_request.destination_file_name,
        };

        if let Err(user_operation_error) = storage.push_message(&user_operation_message) {
            return Err(user_operation_error);
        }

        let messages_to_user = put_request.messages_to_user.iter().map(|message_to_user| UserOperationMessage::ProxyMessageToUser(message_to_user));
        let filestore_requests = put_request.filestore_requests.iter().map(|filestore_request| UserOperationMessage::ProxyFilestoreRequest(*filestore_request));
        let fault_handler_overrides = put_request.fault_handler_overrides.iter().map(|fault_handler_override| UserOperationMessage::ProxyFaultHandlerOverride(*fault_handler_override));
        let transmission_mode = put_request.transmission_mode.map(UserOperationMessage::ProxyTransmissionMode);
        let flow_label = put_request.flow_label.map(UserOperationMessage::ProxyFlowLabel);
        let segmentation_control = put_request.segmentation_control.map(UserOperationMessage::ProxySegmentationControl);
        let closure_requested = put_request.closure_requested.map(UserOperationMessage::ProxyClosureRequest);

        for user_operation_message in messages_to_user.chain(filestore_requests).chain(fault_handler_overrides).chain(transmission_mode).chain(flow_label).chain(segmentation_control).chain(closure_requested) {
            if let Err(user_operation_error) = storage.push_message(&user_operation_message) {
                return Err(user_operation_error);
            }
        }

        match PutRequest::new(respondent_entity_identifier, None, None, None, &[], None, None, None, storage.into_parameters().messages_to_user, &[]) {
            Ok(put_request) => Ok(put_request),
            Err(cfdp_service_error) => Err(UserOperationError::CfdpServiceError(cfdp_service_error)),
        }
    }

    /// CCSDS 727.0-B-5 - 6.2.4 Responding to a Proxy Put Request
    pub fn respond<'a>(&self, metadata_received_indication: &MetadataReceivedIndication<'a>, mut storage: UserOperationStorage<'a>) -> Result<Option<PutRequest<'a>>, UserOperationError> {
        let user_operation_messages = UserOperationMessages::new(metadata_received_indication.messages_to_user);

        let proxy_put_request = user_operation_messages.into_iter().find_map(|user_operation_message| match user_operation_message {
            UserOperationMessage::ProxyPutRequest {
                destination_entity_identifier,
                source_file_name,
                destination_file_name,
            } => Some((destination_entity_identifier, source_file_name, destination_file_name)),
            _ => None,
        });

        let (destination_entity_identifier, source_file_name, destination_file_name) = match proxy_put_request {
            Some(proxy_put_request) => proxy_put_request,
            None => return Ok(None),
        };

        if self.proxy_transactions.iter().all(|proxy_transaction| proxy_transaction.is_some()) {
            return Err(UserOperationError::ProxyTransactionPoolFull);
        }

        let mut segmentation_control = None;
        let mut transmission_mode = None;
        let mut closure_requested = None;
        let mut flow_label = None;

        for user_operation_message in user_operation_messages {
            let result = match user_operation_message {
                UserOperationMessage::ProxySegmentationControl(proxy_segmentation_control) => {
                    segmentation_control = Some(proxy_segmentation_control);

                    Ok(())
                },
                UserOperationMessage::ProxyTransmissionMode(proxy_transmission_mode) => {
                    transmission_mode = Some(proxy_transmission_mode);

                    Ok(())
                },
                UserOperationMessage::ProxyClosureRequest(proxy_closure_request) => {
                    closure_requested = Some(proxy_closure_request);

                    Ok(())
                },
                UserOperationMessage::ProxyFlowLabel(proxy_flow_label) => {
                    flow_label = Some(proxy_flow_label);

                    Ok(())
                },
                UserOperationMessage::ProxyFaultHandlerOverride(fault_handler_override) => storage.push_fault_handler_override(fault_handler_override),
                UserOperationMessage::ProxyMessageToUser(message_to_user) => storage.push_message_to_user(message_to_user),
                UserOperationMessage::ProxyFilestoreRequest(filestore_request) => storage.push_filestore_request(filestore_request),
                _ => Ok(()),
            };

            if let Err(user_operation_error) = result {
                return Err(user_operation_error);
            }
        }

        if let Err(user_operation_error) = storage.push_message(&UserOperationMessage::OriginatingTransactionIdentifier(metadata_received_indication.transaction_identifier)) {
            return Err(user_operation_error);
        }

        let parameters = storage.into_parameters();

        match PutRequest::new(
            destination_entity_identifier,
            source_file_name,
            destination_file_name,
            segmentation_control,
            parameters.fault_handler_overrides,
            flow_label,
            transmission_mode,
            closure_requested,
            parameters.messages_to_user,
            parameters.filestore_requests,
        ) {
            Ok(put_request) => Ok(Some(put_request)),
            Err(cfdp_service_error) => Err(UserOperationError::CfdpServiceError(cfdp_service_error)),
        }
    }

    /// Associates the transaction initiated in response to a Proxy Put Request with the transaction that conveyed it.
    pub fn associate(&mut self, proxy_transaction: ProxyTransaction) -> Result<(), UserOperationError> {
        match self.proxy_transactions.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => *slot = Some(proxy_transaction),
            None => return Err(UserOperationError::ProxyTransactionPoolFull),
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.2.5 Reporting on the Results of a Proxy Put Request
    pub fn report<'a>(&mut self, transaction_finished_indication: &TransactionFinishedIndication<'_>, mut storage: UserOperationStorage<'a>) -> Result<Option<PutRequest<'a>>, UserOperationError> {
        let proxy_transaction = self.proxy_transactions.iter_mut().find(|slot| slot.is_some_and(|proxy_transaction| proxy_transaction.transaction_identifier == transaction_finished_indication.transaction_identifier)).and_then(Option::take);

        let originating_transaction_identifier = match proxy_transaction {
            Some(proxy_transaction) => proxy_transaction.originating_transaction_identifier,
            None => return Ok(None),
        };

        let proxy_put_response = UserOperationMessage::ProxyPutResponse {
            condition_code: transaction_finished_indication.condition_code,
            delivery_code: transaction_finished_indication.delivery_code,
            file_status: transaction_finished_indication.file_status,
        };

        if let Err(user_operation_error) = storage.push_message(&proxy_put_response) {
            return Err(user_operation_error);
        }

        if let Err(user_operation_error) = storage.push_message(&UserOperationMessage::OriginatingTransactionIdentifier(originating_transaction_identifier)) {
            return Err(user_operation_error);
        }

        if let Some(filestore_responses) = transaction_finished_indication.filestore_responses {
            for filestore_response in filestore_responses {
                if let Err(user_operation_error) = storage.push_message(&UserOperationMessage::ProxyFilestoreResponse(filestore_response.buffer())) {
                    return Err(user_operation_error);
                }
            }
        }

        match PutRequest::new(originating_transaction_identifier.source_entity_identifier, None, None, None, &[], None, None, None, storage.into_parameters().messages_to_user, &[]) {
            Ok(put_request) => Ok(Some(put_request)),
            Err(cfdp_service_error) => Err(UserOperationError::CfdpServiceError(cfdp_service_error)),
        }
    }

    /// CCSDS 727.0-B-5 - 6.2.6 Canceling a Proxy Put Request
    pub fn cancel<'a>(&self, respondent_entity_identifier: u64, originating_transaction_identifier: TransactionIdentifier, mut storage: UserOperationStorage<'a>) -> Result<PutRequest<'a>, UserOperationError> {
        if let Err(user_operation_error) = storage.push_message(&UserOperationMessage::ProxyPutCancel) {
            return Err(user_operation_error);
        }

        if let Err(user_operation_error) = storage.push_message(&UserOperationMessage::OriginatingTransactionIdentifier(originating_transaction_identifier)) {
            return Err(user_operation_error);
        }

        match PutRequest::new(respondent_entity_identifier, None, None, None, &[], None, None, None, storage.into_parameters().messages_to_user, &[]) {
            Ok(put_request) => Ok(put_request),
            Err(cfdp_service_error) => Err(UserOperationError::CfdpServiceError(cfdp_service_error)),
        }
    }

    /// CCSDS 727.0-B-5 - 6.2.7 Responding to a Proxy Put Cancel
    pub fn respond_to_cancel(&self, metadata_received_indication: &MetadataReceivedIndication<'_>) -> Option<CancelRequest> {
        let mut user_operation_messages = UserOperationMessages::new(metadata_received_indication.messages_to_user);

        if !user_operation_messages.clone().any(|user_operation_message| user_operation_message == UserOperationMessage::ProxyPutCancel) {
            return None;
        }

        let originating_transaction_identifier = user_operation_messages.find_map(|user_operation_message| match user_operation_message {
            UserOperationMessage::OriginatingTransactionIdentifier(originating_transaction_identifier) => Some(originating_transaction_identifier),
            _ => None,
        });

        self.proxy_transactions
            .iter()
            .flatten()
            .find(|proxy_transaction| Some(proxy_transaction.originating_transaction_identifier) == originating_transaction_identifier)
            .map(|proxy_transaction| CancelRequest::new(proxy_transaction.transaction_identifier))
    }
}

#[cfg(test)]
mod test {
    use crate::function::user_operation::test_support::conveyed;
    use crate::function::user_operation::test_support::storage;
    use crate::function::user_operation::UserOperationError;
    use crate::function::user_operation::proxy_operation::ProxyOperation;
    use crate::function::user_operation::proxy_operation::ProxyTransaction;
    use crate::function::user_operation::user_operation_message::UserOperationMessage;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
    use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;
    use crate::service::cfdp_service::CfdpServiceError;
    use crate::service::cfdp_service::FaultHandlerOverrideParameter;
    use crate::service::cfdp_service::FilestoreRequestParameter;
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::cancel_request::CancelRequest;
    use crate::service::cfdp_service::filestore_responses::FilestoreResponses;
    use crate::service::cfdp_service::messages_to_user::MessagesToUser;
    use crate::service::cfdp_service::metadata_received_indication::MetadataReceivedIndication;
    use crate::service::cfdp_service::put_request::PutRequest;
    use crate::service::cfdp_service::transaction_finished_indication::TransactionFinishedIndication;

    const ORIGINATING: TransactionIdentifier = TransactionIdentifier {
        source_entity_identifier: 1,
        transaction_sequence_number: 300,
    };
    const OTHER: TransactionIdentifier = TransactionIdentifier {
        source_entity_identifier: 2,
        transaction_sequence_number: 5,
    };

    fn desired() -> PutRequest<'static> {
        PutRequest::new(
            3,
            Some(b"source"),
            Some(b"destination"),
            Some(SegmentationControl::RecordBoundariesPreserved),
            &[FaultHandlerOverrideParameter {
                condition_code: ConditionCode::NakLimitReached,
                handler_code: HandlerCode::IgnoreError,
            }],
            Some(&[9]),
            Some(TransmissionMode::Unacknowledged),
            Some(ClosureRequested::Requested),
            &[&[1, 2], &[]],
            &[FilestoreRequestParameter {
                action_code: ActionCode::RenameFile,
                first_file_name: b"a",
                second_file_name: Some(b"b"),
            }],
        )
        .unwrap()
    }

    #[test]
    fn performs_the_requested_put() {
        let proxy_operation = ProxyOperation::new(&mut []);

        storage!(storage);

        let initiated = proxy_operation.initiate(2, &desired(), storage).unwrap();

        assert_eq!(initiated.destination_entity_identifier, 2);
        assert_eq!(initiated.messages_to_user.len(), 9);

        conveyed!(metadata_received_indication, initiated, ORIGINATING);

        let mut proxy_transactions = [None; 1];
        let mut proxy_operation = ProxyOperation::new(&mut proxy_transactions);

        storage!(storage);

        let put_request = proxy_operation.respond(&metadata_received_indication, storage).unwrap().unwrap();
        let desired = desired();

        assert_eq!(UserOperationMessage::read(put_request.messages_to_user[2]), Some(UserOperationMessage::OriginatingTransactionIdentifier(ORIGINATING)));
        assert_eq!(put_request.messages_to_user[..2], *desired.messages_to_user);
        assert_eq!(PutRequest { messages_to_user: desired.messages_to_user, ..put_request }, desired);

        let proxy_transaction = ProxyTransaction {
            originating_transaction_identifier: ORIGINATING,
            transaction_identifier: OTHER,
        };

        assert_eq!(proxy_operation.associate(proxy_transaction), Ok(()));
        assert_eq!(proxy_operation.associate(proxy_transaction), Err(UserOperationError::ProxyTransactionPoolFull));

        storage!(storage);

        assert_eq!(proxy_operation.respond(&metadata_received_indication, storage), Err(UserOperationError::ProxyTransactionPoolFull));
    }

    #[test]
    fn reports_the_results_once() {
        let mut proxy_transactions = [Some(ProxyTransaction {
            originating_transaction_identifier: ORIGINATING,
            transaction_identifier: OTHER,
        })];
        let mut proxy_operation = ProxyOperation::new(&mut proxy_transactions);
        let filestore_responses = FilestoreResponses::new(&[1, 4, 0x00, 1, 0x61, 0]);
        let transaction_finished_indication = TransactionFinishedIndication::new(OTHER, Some(filestore_responses), None, ConditionCode::NoError, FileStatus::RetainedInFilestoreSuccessfully, DeliveryCode::DataComplete);

        storage!(storage);

        let put_request = proxy_operation.report(&transaction_finished_indication, storage).unwrap().unwrap();

        assert_eq!(put_request.destination_entity_identifier, 1);
        assert_eq!(put_request.source_file_name, None);
        assert_eq!(
            UserOperationMessage::read(put_request.messages_to_user[0]),
            Some(UserOperationMessage::ProxyPutResponse {
                condition_code: ConditionCode::NoError,
                delivery_code: DeliveryCode::DataComplete,
                file_status: FileStatus::RetainedInFilestoreSuccessfully,
            })
        );
        assert_eq!(UserOperationMessage::read(put_request.messages_to_user[1]), Some(UserOperationMessage::OriginatingTransactionIdentifier(ORIGINATING)));
        assert_eq!(UserOperationMessage::read(put_request.messages_to_user[2]), Some(UserOperationMessage::ProxyFilestoreResponse(&[0x00, 1, 0x61, 0])));
        assert_eq!(put_request.messages_to_user.len(), 3);

        storage!(storage);

        assert_eq!(proxy_operation.report(&transaction_finished_indication, storage), Ok(None));
    }

    #[test]
    fn cancels_the_initiated_transaction() {
        let mut proxy_transactions = [Some(ProxyTransaction {
            originating_transaction_identifier: ORIGINATING,
            transaction_identifier: OTHER,
        })];
        let proxy_operation = ProxyOperation::new(&mut proxy_transactions);

        storage!(storage);

        let put_request = proxy_operation.cancel(2, ORIGINATING, storage).unwrap();

        conveyed!(metadata_received_indication, put_request, TransactionIdentifier::new(1, 301));

        assert_eq!(proxy_operation.respond_to_cancel(&metadata_received_indication), Some(CancelRequest::new(OTHER)));

        storage!(storage);

        let put_request = proxy_operation.cancel(2, OTHER, storage).unwrap();

        conveyed!(metadata_received_indication, put_request, TransactionIdentifier::new(1, 302));

        assert_eq!(proxy_operation.respond_to_cancel(&metadata_received_indication), None);

        storage!(storage);

        assert_eq!(proxy_operation.respond(&metadata_received_indication, storage), Ok(None));
        assert_eq!(proxy_operation.respond_to_cancel(&MetadataReceivedIndication::new(ORIGINATING, 1, None, None, None, MessagesToUser::new(&[]))), None);
    }

    #[test]
    fn rejects_a_request_with_one_file_name() {
        let mut proxy_transactions = [None; 1];
        let proxy_operation = ProxyOperation::new(&mut proxy_transactions);
        let mut buffer = [0u8; 64];
        let message_to_user_length = UserOperationMessage::ProxyPutRequest {
            destination_entity_identifier: 3,
            source_file_name: Some(b"a"),
            destination_file_name: None,
        }
        .write(&mut buffer[2..])
        .unwrap()
        .len();

        buffer[0] = 2;
        buffer[1] = message_to_user_length as u8;

        let metadata_received_indication = MetadataReceivedIndication::new(ORIGINATING, 1, None, None, None, MessagesToUser::new(&buffer[..2 + message_to_user_length]));

        storage!(storage);

        assert_eq!(proxy_operation.respond(&metadata_received_indication, storage), Err(UserOperationError::CfdpServiceError(CfdpServiceError::MissingFileName)));
    }
}
