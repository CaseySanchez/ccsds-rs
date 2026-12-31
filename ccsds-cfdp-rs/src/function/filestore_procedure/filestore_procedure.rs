use crate::function::ProcedureError;
use crate::function::transaction::receiving_transaction::ReceivingTransaction;
use crate::protocol_data_unit::length_value_object::LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_object::type_length_value_objects_mut::TypeLengthValueObjectsMut;
use crate::protocol_data_unit::type_length_value_parameter::TYPE_LENGTH_VALUE_PARAMETER_TYPE_FILESTORE_RESPONSE;
use crate::protocol_data_unit::type_length_value_parameter::filestore_response::FILESTORE_RESPONSE_MAXIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_parameter::filestore_response::StatusCode;
use crate::protocol_data_unit::type_length_value_parameter::filestore_response::filestore_response_mut::FilestoreResponseMut;

/// CCSDS 727.0-B-5 - 4.9 Filestore Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FilestoreProcedure;

impl FilestoreProcedure {
    /// CCSDS 727.0-B-5 - 4.9.4 Filestore Procedures
    pub fn record(&self, receiving_transaction: &mut ReceivingTransaction<'_>, index: usize, status_code: StatusCode, filestore_message: &[u8]) -> Result<(), ProcedureError> {
        let filestore_request = match receiving_transaction.transaction_metadata.filestore_request(index) {
            Some(filestore_request) => filestore_request,
            None => return Err(ProcedureError::UnexpectedVirtualFilestoreResult),
        };

        let mut filestore_response_length = 1 + 2 * LENGTH_VALUE_OBJECT_MINIMUM_LENGTH + filestore_request.first_file_name.len() + filestore_message.len();

        if let Some(second_file_name) = filestore_request.second_file_name {
            filestore_response_length += LENGTH_VALUE_OBJECT_MINIMUM_LENGTH + second_file_name.len();
        }

        let mut filestore_response_octets = [0u8; FILESTORE_RESPONSE_MAXIMUM_LENGTH];

        let filestore_response_buffer = match filestore_response_octets.get_mut(..filestore_response_length) {
            Some(filestore_response_buffer) => filestore_response_buffer,
            None => return Err(ProcedureError::FilestoreResponseTooLong),
        };

        let mut filestore_response = match FilestoreResponseMut::new(filestore_response_buffer) {
            Ok(filestore_response) => filestore_response,
            Err(_) => return Err(ProcedureError::FilestoreResponseTooLong),
        };

        filestore_response.set_action_code(filestore_request.action_code);

        if filestore_response.set_status_code(status_code).is_err() {
            return Err(ProcedureError::InvalidStatusCode);
        }

        if filestore_response.set_first_file_name(filestore_request.first_file_name).is_err() {
            return Err(ProcedureError::FilestoreResponseTooLong);
        }

        if let Some(second_file_name) = filestore_request.second_file_name
            && filestore_response.set_second_file_name(second_file_name).is_err()
        {
            return Err(ProcedureError::FilestoreResponseTooLong);
        }

        if filestore_response.set_filestore_message(filestore_message).is_err() {
            return Err(ProcedureError::FilestoreResponseTooLong);
        }

        let filestore_responses_start = receiving_transaction.filestore_responses_length;

        let mut filestore_responses = TypeLengthValueObjectsMut::new(&mut receiving_transaction.filestore_responses[filestore_responses_start..]);

        if filestore_responses.push(TYPE_LENGTH_VALUE_PARAMETER_TYPE_FILESTORE_RESPONSE, &filestore_response_octets[..filestore_response_length]).is_err() {
            return Err(ProcedureError::FilestoreResponseTooLong);
        }

        receiving_transaction.filestore_responses_length += filestore_responses.length();

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.9.5 Filestore Procedures
    pub fn is_successful(&self, status_code: StatusCode) -> bool {
        status_code == StatusCode::Successful
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::filestore_procedure::filestore_procedure::FilestoreProcedure;
    use crate::function::transaction::receiving_transaction::ReceivingTransaction;
    use crate::protocol_data_unit::type_length_value_parameter::filestore_response::StatusCode;

    #[test]
    fn records_filestore_responses_in_order() {
        let mut metadata_buffer = [0u8; 64];
        let mut filestore_responses = [0u8; 20];
        let mut receiving_transaction = ReceivingTransaction::new(&mut metadata_buffer, &mut [], &mut filestore_responses);

        assert_eq!(receiving_transaction.transaction_metadata.store(b"", b"", &[0, 3, 0x10, 1, 0x61, 0, 5, 0x20, 1, 0x61, 1, 0x62]), Ok(()));
        assert_eq!(FilestoreProcedure.record(&mut receiving_transaction, 0, StatusCode::FileDoesNotExist, b"m"), Ok(()));
        assert_eq!(FilestoreProcedure.record(&mut receiving_transaction, 1, StatusCode::NotPerformed, b""), Ok(()));
        assert_eq!(&receiving_transaction.filestore_responses[..receiving_transaction.filestore_responses_length], &[1, 5, 0x11, 1, 0x61, 1, 0x6D, 1, 6, 0x2F, 1, 0x61, 1, 0x62, 0]);
        assert_eq!(FilestoreProcedure.record(&mut receiving_transaction, 0, StatusCode::Successful, b""), Err(ProcedureError::FilestoreResponseTooLong));
        assert_eq!(FilestoreProcedure.record(&mut receiving_transaction, 0, StatusCode::RenameNotAllowed, b""), Err(ProcedureError::InvalidStatusCode));
        assert_eq!(FilestoreProcedure.record(&mut receiving_transaction, 2, StatusCode::Successful, b""), Err(ProcedureError::UnexpectedVirtualFilestoreResult));
    }

    #[test]
    fn stops_at_first_unsuccessful_request() {
        assert!(FilestoreProcedure.is_successful(StatusCode::Successful));
        assert!(!FilestoreProcedure.is_successful(StatusCode::DeleteNotAllowed));
    }
}
