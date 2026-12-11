pub mod frame_operation_procedure;
pub mod sent_queue;
pub mod wait_queue;

use crate::function::managed_parameters::ManagedParametersError;
use crate::service::CommunicationsOperationProcedureParameters;
use crate::service::abort_request::AbortRequest;
use crate::service::asynchronous_notification::AsynchronousNotification;
use crate::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
use crate::service::directive_notification::DirectiveNotification;
use crate::service::directive_request::DirectiveRequest;
use crate::service::request_to_transfer_frame_data_unit::RequestToTransferFrameDataUnit;
use crate::service::response::Response;
use crate::service::transfer_notification::TransferNotification;
use crate::service::transmit_request_for_frame::TransmitRequestForFrame;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameOperationProcedureError {
    ManagedParametersError(ManagedParametersError),
    FrameDataUnitTooLong,
    SentQueueFull,
}

/// CCSDS 232.1-B-2 - 5.1.2 State
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Active,
    RetransmitWithoutWait,
    RetransmitWithWait,
    InitializingWithoutBcFrame,
    InitializingWithBcFrame,
    Initial,
}

/// CCSDS 232.1-B-2 - 5.1.6 AD_Out_Flag, BC_Out_Flag, and BD_Out_Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutFlag {
    Ready,
    NotReady,
}

/// CCSDS 232.1-B-2 - 3.2.2 FOP-1 Interface to Higher Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HigherProceduresNotification<Parameters: CommunicationsOperationProcedureParameters> {
    DirectiveNotification(DirectiveNotification<Parameters>),
    AsynchronousNotification(AsynchronousNotification<Parameters>),
    TransferNotification(TransferNotification<Parameters>),
}

/// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LowerProceduresRequest<'a, Parameters: CommunicationsOperationProcedureParameters> {
    TransmitRequestForFrame(TransmitRequestForFrame<'a, Parameters>),
    AbortRequest(AbortRequest<Parameters>),
}

/// CCSDS 232.1-B-2 - 3.2 FOP-1 Interfaces
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event<'e, Parameters: CommunicationsOperationProcedureParameters> {
    DirectiveRequest(DirectiveRequest<Parameters>),
    RequestToTransferFrameDataUnit(RequestToTransferFrameDataUnit<'e, Parameters>),
    CommunicationsLinkControlWordArrived(CommunicationsLinkControlWordReport),
    InvalidCommunicationsLinkControlWordArrived,
    TimerExpired,
    Response(Response<Parameters>),
}

/// CCSDS 232.1-B-2 - 3.2 FOP-1 Interfaces
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Output<'a, Parameters: CommunicationsOperationProcedureParameters> {
    HigherProceduresNotification(HigherProceduresNotification<Parameters>),
    LowerProceduresRequest(LowerProceduresRequest<'a, Parameters>),
}
