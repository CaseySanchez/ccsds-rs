use crate::function::user_operation::UserOperationError;
use crate::function::user_operation::user_operation_message::UserOperationMessage;
use crate::function::user_operation::user_operation_message::UserOperationMessages;
use crate::function::user_operation::user_operation_storage::UserOperationStorage;
use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_response::ListingResponseCode;
use crate::service::cfdp_service::metadata_received_indication::MetadataReceivedIndication;
use crate::service::cfdp_service::put_request::PutRequest;

/// CCSDS 727.0-B-5 - 6.3 Directory Operations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DirectoryOperation;

impl DirectoryOperation {
    /// CCSDS 727.0-B-5 - 6.3.3 Initiating a Directory Listing
    pub fn initiate<'a>(&self, remote_entity_identifier: u64, directory_name: &[u8], directory_file_name: &[u8], mut storage: UserOperationStorage<'a>) -> Result<PutRequest<'a>, UserOperationError> {
        if let Err(user_operation_error) = storage.push_message(&UserOperationMessage::DirectoryListingRequest { directory_name, directory_file_name }) {
            return Err(user_operation_error);
        }

        match PutRequest::new(remote_entity_identifier, None, None, None, &[], None, None, None, storage.into_parameters().messages_to_user, &[]) {
            Ok(put_request) => Ok(put_request),
            Err(cfdp_service_error) => Err(UserOperationError::CfdpServiceError(cfdp_service_error)),
        }
    }

    /// CCSDS 727.0-B-5 - 6.3.4 Responding to a Directory Listing Request
    pub fn respond<'a>(&self, metadata_received_indication: &MetadataReceivedIndication<'a>, listing_file_name: Option<&'a [u8]>, mut storage: UserOperationStorage<'a>) -> Result<Option<PutRequest<'a>>, UserOperationError> {
        let request = UserOperationMessages::new(metadata_received_indication.messages_to_user).find_map(|user_operation_message| match user_operation_message {
            UserOperationMessage::DirectoryListingRequest { directory_name, directory_file_name } => Some((directory_name, directory_file_name)),
            _ => None,
        });

        let (directory_name, directory_file_name) = match request {
            Some(request) => request,
            None => return Ok(None),
        };

        let directory_listing_response = UserOperationMessage::DirectoryListingResponse {
            listing_response_code: if listing_file_name.is_some() { ListingResponseCode::Successful } else { ListingResponseCode::Unsuccessful },
            directory_name,
            directory_file_name,
        };

        if let Err(user_operation_error) = storage.push_message(&directory_listing_response) {
            return Err(user_operation_error);
        }

        if let Err(user_operation_error) = storage.push_message(&UserOperationMessage::OriginatingTransactionIdentifier(metadata_received_indication.transaction_identifier)) {
            return Err(user_operation_error);
        }

        match PutRequest::new(metadata_received_indication.source_entity_identifier, listing_file_name, listing_file_name.map(|_| directory_file_name), None, &[], None, None, None, storage.into_parameters().messages_to_user, &[]) {
            Ok(put_request) => Ok(Some(put_request)),
            Err(cfdp_service_error) => Err(UserOperationError::CfdpServiceError(cfdp_service_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::user_operation::test_support::conveyed;
    use crate::function::user_operation::test_support::storage;
    use crate::function::user_operation::directory_operation::DirectoryOperation;
    use crate::function::user_operation::user_operation_message::UserOperationMessage;
    use crate::protocol_data_unit::reserved_cfdp_message::directory_listing_response::ListingResponseCode;
    use crate::service::cfdp_service::TransactionIdentifier;

    const ORIGINATING: TransactionIdentifier = TransactionIdentifier {
        source_entity_identifier: 1,
        transaction_sequence_number: 300,
    };

    #[test]
    fn responds_with_the_listing() {
        for listing_file_name in [Some(&b"listing"[..]), None] {
            storage!(storage);

            let put_request = DirectoryOperation.initiate(2, b"directory", b"file", storage).unwrap();

            assert_eq!(put_request.destination_entity_identifier, 2);

            conveyed!(metadata_received_indication, put_request, ORIGINATING);
            storage!(storage);

            let put_request = DirectoryOperation.respond(&metadata_received_indication, listing_file_name, storage).unwrap().unwrap();

            assert_eq!(put_request.destination_entity_identifier, 1);
            assert_eq!(put_request.source_file_name, listing_file_name);
            assert_eq!(put_request.destination_file_name, listing_file_name.map(|_| &b"file"[..]));
            assert_eq!(
                UserOperationMessage::read(put_request.messages_to_user[0]),
                Some(UserOperationMessage::DirectoryListingResponse {
                    listing_response_code: if listing_file_name.is_some() { ListingResponseCode::Successful } else { ListingResponseCode::Unsuccessful },
                    directory_name: b"directory",
                    directory_file_name: b"file",
                })
            );
            assert_eq!(UserOperationMessage::read(put_request.messages_to_user[1]), Some(UserOperationMessage::OriginatingTransactionIdentifier(ORIGINATING)));

            conveyed!(metadata_received_indication, put_request, ORIGINATING);
            storage!(storage);

            assert_eq!(DirectoryOperation.respond(&metadata_received_indication, listing_file_name, storage), Ok(None));
        }
    }
}
