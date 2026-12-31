use crate::function::user_operation::UserOperationError;
use crate::function::user_operation::user_operation_message::UserOperationMessage;
use crate::function::user_operation::user_operation_message::UserOperationMessages;
use crate::function::user_operation::user_operation_storage::UserOperationStorage;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::ReportResponseCode;
use crate::service::cfdp_service::TransactionIdentifier;
use crate::service::cfdp_service::metadata_received_indication::MetadataReceivedIndication;
use crate::service::cfdp_service::put_request::PutRequest;

/// CCSDS 727.0-B-5 - 6.4 Remote Status Report Operations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RemoteStatusReportOperation;

impl RemoteStatusReportOperation {
    /// CCSDS 727.0-B-5 - 6.4.3 Initiating a Remote Status Report
    pub fn initiate<'a>(&self, remote_entity_identifier: u64, transaction_identifier: TransactionIdentifier, report_file_name: &[u8], mut storage: UserOperationStorage<'a>) -> Result<PutRequest<'a>, UserOperationError> {
        if let Err(user_operation_error) = storage.push_message(&UserOperationMessage::RemoteStatusReportRequest { transaction_identifier, report_file_name }) {
            return Err(user_operation_error);
        }

        match PutRequest::new(remote_entity_identifier, None, None, None, &[], None, None, None, storage.into_parameters().messages_to_user, &[]) {
            Ok(put_request) => Ok(put_request),
            Err(cfdp_service_error) => Err(UserOperationError::CfdpServiceError(cfdp_service_error)),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.4 Responding to a Remote Status Report Request
    pub fn respond<'a>(&self, metadata_received_indication: &MetadataReceivedIndication<'a>, transaction_status: TransactionStatus, status_report_file_name: Option<&'a [u8]>, mut storage: UserOperationStorage<'a>) -> Result<Option<PutRequest<'a>>, UserOperationError> {
        let request = UserOperationMessages::new(metadata_received_indication.messages_to_user).find_map(|user_operation_message| match user_operation_message {
            UserOperationMessage::RemoteStatusReportRequest { transaction_identifier, report_file_name } => Some((transaction_identifier, report_file_name)),
            _ => None,
        });

        let (transaction_identifier, report_file_name) = match request {
            Some(request) => request,
            None => return Ok(None),
        };

        let remote_status_report_response = UserOperationMessage::RemoteStatusReportResponse {
            transaction_status,
            report_response_code: if status_report_file_name.is_some() { ReportResponseCode::Successful } else { ReportResponseCode::Unsuccessful },
            transaction_identifier,
        };

        if let Err(user_operation_error) = storage.push_message(&remote_status_report_response) {
            return Err(user_operation_error);
        }

        if let Err(user_operation_error) = storage.push_message(&UserOperationMessage::OriginatingTransactionIdentifier(metadata_received_indication.transaction_identifier)) {
            return Err(user_operation_error);
        }

        match PutRequest::new(metadata_received_indication.source_entity_identifier, status_report_file_name, status_report_file_name.map(|_| report_file_name), None, &[], None, None, None, storage.into_parameters().messages_to_user, &[]) {
            Ok(put_request) => Ok(Some(put_request)),
            Err(cfdp_service_error) => Err(UserOperationError::CfdpServiceError(cfdp_service_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::user_operation::test_support::conveyed;
    use crate::function::user_operation::test_support::storage;
    use crate::function::user_operation::remote_status_report_operation::RemoteStatusReportOperation;
    use crate::function::user_operation::user_operation_message::UserOperationMessage;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::ReportResponseCode;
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
    fn responds_with_the_status_report() {
        for status_report_file_name in [Some(&b"status"[..]), None] {
            storage!(storage);

            let put_request = RemoteStatusReportOperation.initiate(2, OTHER, b"file", storage).unwrap();

            assert_eq!(put_request.destination_entity_identifier, 2);

            conveyed!(metadata_received_indication, put_request, ORIGINATING);
            storage!(storage);

            let put_request = RemoteStatusReportOperation.respond(&metadata_received_indication, TransactionStatus::Active, status_report_file_name, storage).unwrap().unwrap();

            assert_eq!(put_request.destination_entity_identifier, 1);
            assert_eq!(put_request.source_file_name, status_report_file_name);
            assert_eq!(put_request.destination_file_name, status_report_file_name.map(|_| &b"file"[..]));
            assert_eq!(
                UserOperationMessage::read(put_request.messages_to_user[0]),
                Some(UserOperationMessage::RemoteStatusReportResponse {
                    transaction_status: TransactionStatus::Active,
                    report_response_code: if status_report_file_name.is_some() { ReportResponseCode::Successful } else { ReportResponseCode::Unsuccessful },
                    transaction_identifier: OTHER,
                })
            );
            assert_eq!(UserOperationMessage::read(put_request.messages_to_user[1]), Some(UserOperationMessage::OriginatingTransactionIdentifier(ORIGINATING)));

            conveyed!(metadata_received_indication, put_request, ORIGINATING);
            storage!(storage);

            assert_eq!(RemoteStatusReportOperation.respond(&metadata_received_indication, TransactionStatus::Active, status_report_file_name, storage), Ok(None));
        }
    }
}
