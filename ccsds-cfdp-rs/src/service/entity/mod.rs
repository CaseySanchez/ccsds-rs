#[cfg(feature = "async")]
use core::convert::Infallible;
use core::time::Duration;

#[cfg(feature = "async")]
use ccsds_io_rs::provider_error::UnhandledError;

use crate::function::ProcedureError;
use crate::function::transaction::FaultLogEntry;
use crate::function::transaction::notice_outbox::NoticeOutbox;
use crate::function::transaction::receiving_transaction::ReceivingTransaction;
use crate::function::transaction::sending_transaction::SendingTransaction;
use crate::function::transaction::transaction_history::TransactionHistory;
use crate::function::virtual_filestore::VirtualFilestoreRequest;
use crate::protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnitError;
use crate::service::cfdp_service::Indication;
use crate::service::cfdp_service::TransactionIdentifier;
use crate::service::unitdata_transfer_service::unitdata_request::UnitdataRequest;
#[cfg(feature = "async")]
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::ResponseRequired;
#[cfg(feature = "async")]
use crate::service::cfdp_service::cancel_request::CancelRequest;
#[cfg(feature = "async")]
use crate::service::cfdp_service::put_request::PutRequest;
#[cfg(feature = "async")]
use crate::service::cfdp_service::report_request::ReportRequest;
#[cfg(feature = "async")]
use crate::service::cfdp_service::resume_request::ResumeRequest;
#[cfg(feature = "async")]
use crate::service::cfdp_service::suspend_request::SuspendRequest;

#[cfg(feature = "async")]
pub mod async_entity;
pub mod entity;
mod receiving_entity;
mod sending_entity;

/// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
pub trait Clock {
    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    fn now(&self) -> Duration;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityError {
    ProcedureError(ProcedureError),
    CfdpProtocolDataUnitError(CfdpProtocolDataUnitError),
}

/// CCSDS 727.0-B-5 - 4.12.1 General
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoteEntityState {
    pub remote_entity_identifier: u64,
    pub transmission_opportunity: bool,
    pub reception_opportunity: bool,
}

/// The caller-supplied pools of an entity.
#[derive(Debug)]
pub struct EntityState<'s> {
    pub sending_transactions: &'s mut [SendingTransaction<'s>],
    pub receiving_transactions: &'s mut [ReceivingTransaction<'s>],
    pub remote_entities: &'s mut [Option<RemoteEntityState>],
    pub notice_outbox: NoticeOutbox<'s>,
    pub transaction_history: TransactionHistory<'s>,
    pub transmission_buffer: &'s mut [u8],
}

/// CCSDS 727.0-B-5 - 3.2.2 Summary of Primitives
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityOutput<'a, Address> {
    UnitdataRequest(UnitdataRequest<'a, Address>),
    Indication(Indication<'a>),
    VirtualFilestoreRequest(VirtualFilestoreRequest<'a>),
    FaultLogEntry(FaultLogEntry),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncEntityError<LowerError = Infallible, VirtualFilestoreError = Infallible, UserError = Infallible, InputError = Infallible> {
    EntityError(EntityError),
    LowerError(LowerError),
    VirtualFilestoreError(VirtualFilestoreError),
    UserError(UserError),
    InputError(InputError),
}

#[cfg(feature = "async")]
impl<LowerError, VirtualFilestoreError, UserError, InputError> From<UnhandledError<EntityError, UserError>> for AsyncEntityError<LowerError, VirtualFilestoreError, UserError, InputError> {
    fn from(unhandled_error: UnhandledError<EntityError, UserError>) -> Self {
        match unhandled_error {
            UnhandledError::ProviderError(entity_error) => AsyncEntityError::EntityError(entity_error),
            UnhandledError::UserError(user_error) => AsyncEntityError::UserError(user_error),
        }
    }
}

/// CCSDS 727.0-B-5 - 3.2.2 Summary of Primitives
#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityInput<'a> {
    PutRequest(PutRequest<'a>),
    CancelRequest(CancelRequest),
    Abandon(TransactionIdentifier),
    SuspendRequest(SuspendRequest),
    ResumeRequest(ResumeRequest),
    ReportRequest(ReportRequest),
    Prompt { transaction_identifier: TransactionIdentifier, response_required: ResponseRequired },
    IssueNegativeAcknowledgment(TransactionIdentifier),
    StartTransmission(u64),
    StopTransmission(u64),
    StartReception(u64),
    StopReception(u64),
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Step<Address> {
    ProtocolDataUnit { protocol_data_unit_length: usize, unitdata_transfer_address: Address },
    OpenSourceFile { index: usize },
    ReadSourceFile { index: usize, offset: u64, maximum_length: usize },
    WriteReceivedFile { transaction_identifier: TransactionIdentifier, offset: u64, file_data_start: usize, file_data_end: usize },
    ReadReceivedFile { index: usize, offset: u64, maximum_length: usize },
    CompleteReceivedFile { index: usize, file_size: u64 },
    RetainIncompleteReceivedFile { index: usize },
    DiscardIncompleteReceivedFile { index: usize },
    ExecuteFilestoreRequest { index: usize, filestore_request_index: usize },
}
