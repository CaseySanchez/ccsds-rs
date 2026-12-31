use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
use crate::protocol_data_unit::type_length_value_parameter::filestore_response::StatusCode;
use crate::service::cfdp_service::FilestoreRequestParameter;
use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 2.2.4 Filestore
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualFilestoreRequest<'a> {
    OpenSourceFile {
        transaction_identifier: TransactionIdentifier,
        source_file_name: &'a [u8],
        segmentation_control: SegmentationControl,
    },
    ReadSourceFile {
        transaction_identifier: TransactionIdentifier,
        source_file_name: &'a [u8],
        segmentation_control: SegmentationControl,
        offset: u64,
        maximum_length: usize,
    },
    WriteReceivedFile {
        transaction_identifier: TransactionIdentifier,
        offset: u64,
        file_data: &'a [u8],
    },
    ReadReceivedFile {
        transaction_identifier: TransactionIdentifier,
        offset: u64,
        maximum_length: usize,
    },
    CompleteReceivedFile {
        transaction_identifier: TransactionIdentifier,
        destination_file_name: &'a [u8],
        file_size: u64,
    },
    RetainIncompleteReceivedFile {
        transaction_identifier: TransactionIdentifier,
        destination_file_name: Option<&'a [u8]>,
    },
    DiscardIncompleteReceivedFile {
        transaction_identifier: TransactionIdentifier,
    },
    ExecuteFilestoreRequest {
        transaction_identifier: TransactionIdentifier,
        filestore_request: FilestoreRequestParameter<'a>,
    },
}

/// CCSDS 727.0-B-5 - 2.2.4 Filestore
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualFilestoreResult<'a> {
    SourceFileOpened {
        transaction_identifier: TransactionIdentifier,
        file_size: Option<u64>,
    },
    SourceFileRejected {
        transaction_identifier: TransactionIdentifier,
    },
    NoObservableRecordStructure {
        transaction_identifier: TransactionIdentifier,
        file_size: Option<u64>,
    },
    SourceFileRead {
        transaction_identifier: TransactionIdentifier,
        offset: u64,
        file_data: &'a [u8],
        record_continuation_state: RecordContinuationState,
        segment_metadata: &'a [u8],
        end_of_file: bool,
    },
    ReceivedFileRejected {
        transaction_identifier: TransactionIdentifier,
    },
    ReceivedFileRead {
        transaction_identifier: TransactionIdentifier,
        offset: u64,
        file_data: &'a [u8],
    },
    ReceivedFileCompleted {
        transaction_identifier: TransactionIdentifier,
    },
    FilestoreRequestExecuted {
        transaction_identifier: TransactionIdentifier,
        status_code: StatusCode,
        filestore_message: &'a [u8],
    },
}
