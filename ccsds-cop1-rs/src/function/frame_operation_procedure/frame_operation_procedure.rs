pub use crate::function::frame_operation_procedure::Event;
pub use crate::function::frame_operation_procedure::FrameOperationProcedureError;
pub use crate::function::frame_operation_procedure::HigherProceduresNotification;
pub use crate::function::frame_operation_procedure::LowerProceduresRequest;
pub use crate::function::frame_operation_procedure::OutFlag;
pub use crate::function::frame_operation_procedure::Output;
pub use crate::function::frame_operation_procedure::State;
pub use crate::function::frame_operation_procedure::sent_queue::SentQueue;
pub use crate::function::frame_operation_procedure::wait_queue::WaitQueue;

use crate::function::Timer;
use crate::function::managed_parameters::FOP_SLIDING_WINDOW_WIDTH_MINIMUM;
use crate::function::managed_parameters::FrameOperationProcedureManagedParameters;
use crate::function::managed_parameters::TimeoutType;
use crate::service::BypassFlag;
use crate::service::CommunicationsOperationProcedureParameters;
use crate::service::ControlCommand;
use crate::service::ControlCommandFlag;
use crate::service::ServiceType;
use crate::service::TransferFrameDataField;
use crate::service::abort_request::AbortRequest;
use crate::service::asynchronous_notification::AsynchronousNotification;
use crate::service::asynchronous_notification::ReasonCode;
use crate::service::asynchronous_notification;
use crate::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
use crate::service::directive_notification::DirectiveNotification;
use crate::service::directive_notification;
use crate::service::directive_request::DirectiveRequest;
use crate::service::directive_request::DirectiveType;
use crate::service::request_to_transfer_frame_data_unit::RequestToTransferFrameDataUnit;
use crate::service::response::Response;
use crate::service::response::ResponseType;
use crate::service::transfer_notification::TransferNotification;
use crate::service::transfer_notification;
use crate::service::transmit_request_for_frame::TransmitRequestForFrame;

const PENDING_ACTIONS_CAPACITY: usize = 16;

const SUSPEND_STATE_NOT_SUSPENDED: u8 = 0;
const SUSPEND_STATE_ACTIVE: u8 = 1;
const SUSPEND_STATE_RETRANSMIT_WITHOUT_WAIT: u8 = 2;
const SUSPEND_STATE_RETRANSMIT_WITH_WAIT: u8 = 3;
const SUSPEND_STATE_INITIALIZING_WITHOUT_BC_FRAME: u8 = 4;

/// CCSDS 232.1-B-2 - 5.2 FOP-1 Actions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action<RequestIdentifier> {
    AcceptDirective(RequestIdentifier),
    RejectDirective(RequestIdentifier),
    ConfirmDirective(RequestIdentifier),
    ConfirmInitiateAdServiceDirective,
    NegativeConfirmInitiateAdServiceDirective,
    AcceptRequestToTransferFrameDataUnit(RequestIdentifier),
    RejectRequestToTransferFrameDataUnit(RequestIdentifier),
    StartTimer,
    CancelTimer,
    PurgeSentQueue,
    PurgeWaitQueue,
    InitializeTransmissionCountAndSuspendState,
    SetFrameSequenceNumbers(u8),
    Alert(ReasonCode),
    Suspend,
    RemoveAcknowledgedFramesFromSentQueue(u8),
    InitiateRetransmission,
    LookForFrameDataUnit,
    LookForDirective,
    TransmitFrame(usize),
    TransmitTypeBcFrame(ControlCommand),
    ReleaseTypeBcFrame,
}

struct ActionQueue<RequestIdentifier> {
    actions: [Option<Action<RequestIdentifier>>; PENDING_ACTIONS_CAPACITY],
    start: usize,
    length: usize,
}

impl<RequestIdentifier: Copy> ActionQueue<RequestIdentifier> {
    fn new() -> Self {
        Self {
            actions: [None; PENDING_ACTIONS_CAPACITY],
            start: 0,
            length: 0,
        }
    }

    fn push_back(&mut self, action: Action<RequestIdentifier>) {
        if self.length >= PENDING_ACTIONS_CAPACITY {
            return;
        }

        let offset_index = self.start + self.length;
        let index = offset_index % PENDING_ACTIONS_CAPACITY;

        if let Some(slot) = self.actions.get_mut(index) {
            *slot = Some(action);
            self.length += 1;
        }
    }

    fn push_front(&mut self, action: Action<RequestIdentifier>) {
        if self.length >= PENDING_ACTIONS_CAPACITY {
            return;
        }

        let offset_index = self.start + PENDING_ACTIONS_CAPACITY - 1;
        let index = offset_index % PENDING_ACTIONS_CAPACITY;

        if let Some(slot) = self.actions.get_mut(index) {
            *slot = Some(action);
            self.start = index;
            self.length += 1;
        }
    }

    fn pop_front(&mut self) -> Option<Action<RequestIdentifier>> {
        if self.length == 0 {
            return None;
        }

        let action = match self.actions.get_mut(self.start) {
            Some(slot) => slot.take(),
            None => None,
        };

        let offset_index = self.start + 1;

        self.start = offset_index % PENDING_ACTIONS_CAPACITY;
        self.length -= 1;

        action
    }
}

enum Step<Parameters: CommunicationsOperationProcedureParameters> {
    Finished,
    Continue,
    HigherProceduresNotification(HigherProceduresNotification<Parameters>),
    TransmitFrame(usize),
    AbortRequest,
    SentQueueFull,
    FrameDataUnitTooLong,
}

/// CCSDS 232.1-B-2 - 5 Frame Operation Procedure-1 (FOP-1)
pub struct FrameOperationProcedure<'q, 'b, Parameters: CommunicationsOperationProcedureParameters, TimerImplementation> {
    pub global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier,
    pub managed_parameters: FrameOperationProcedureManagedParameters,
    pub timer: TimerImplementation,
    pub state: State,
    pub transmitter_frame_sequence_number: u8,
    pub expected_acknowledgement_frame_sequence_number: u8,
    pub ad_out_flag: OutFlag,
    pub bc_out_flag: OutFlag,
    pub bd_out_flag: OutFlag,
    pub transmission_count: u32,
    pub suspend_state: u8,
    pub wait_queue: WaitQueue<'b, Parameters::RequestIdentifier>,
    pub sent_queue: SentQueue<'q, 'b, Parameters::RequestIdentifier>,
    initiate_ad_service_directive_request_identifier: Option<Parameters::RequestIdentifier>,
    type_bd_frame_request_identifier: Option<Parameters::RequestIdentifier>,
    pending_actions: ActionQueue<Parameters::RequestIdentifier>,
}

impl<'q, 'b, Parameters: CommunicationsOperationProcedureParameters, TimerImplementation: Timer> FrameOperationProcedure<'q, 'b, Parameters, TimerImplementation> {
    /// CCSDS 232.1-B-2 - 5.1 FOP-1 Variables
    pub fn new(global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier, managed_parameters: FrameOperationProcedureManagedParameters, timer: TimerImplementation, wait_queue: WaitQueue<'b, Parameters::RequestIdentifier>, sent_queue: SentQueue<'q, 'b, Parameters::RequestIdentifier>) -> Result<Self, FrameOperationProcedureError> {
        if let Err(managed_parameters_error) = managed_parameters.validate() {
            return Err(FrameOperationProcedureError::ManagedParametersError(managed_parameters_error));
        }

        Ok(Self {
            global_virtual_channel_identifier,
            managed_parameters,
            timer,
            state: State::Initial,
            transmitter_frame_sequence_number: 0,
            expected_acknowledgement_frame_sequence_number: 0,
            ad_out_flag: OutFlag::Ready,
            bc_out_flag: OutFlag::Ready,
            bd_out_flag: OutFlag::Ready,
            transmission_count: 1,
            suspend_state: SUSPEND_STATE_NOT_SUSPENDED,
            wait_queue,
            sent_queue,
            initiate_ad_service_directive_request_identifier: None,
            type_bd_frame_request_identifier: None,
            pending_actions: ActionQueue::new(),
        })
    }

    /// CCSDS 232.1-B-2 - 5 Frame Operation Procedure-1 (FOP-1)
    pub fn operate<'e>(&mut self, event: &Event<'e, Parameters>) -> Result<Option<LowerProceduresRequest<'e, Parameters>>, FrameOperationProcedureError> {
        match event {
            Event::DirectiveRequest(directive_request) => {
                self.directive(directive_request);

                Ok(None)
            },
            Event::RequestToTransferFrameDataUnit(request_to_transfer_frame_data_unit) => match self.request_to_transfer_frame_data_unit(request_to_transfer_frame_data_unit) {
                Ok(true) => {
                    self.pending_actions.push_back(Action::AcceptRequestToTransferFrameDataUnit(request_to_transfer_frame_data_unit.request_identifier));

                    Ok(Some(self.type_bd_frame_request(request_to_transfer_frame_data_unit.frame_data_unit)))
                },
                Ok(false) => Ok(None),
                Err(()) => Err(FrameOperationProcedureError::FrameDataUnitTooLong),
            },
            Event::CommunicationsLinkControlWordArrived(communications_link_control_word_report) => {
                self.communications_link_control_word_arrived(communications_link_control_word_report);

                Ok(None)
            },
            Event::InvalidCommunicationsLinkControlWordArrived => {
                self.invalid_communications_link_control_word_arrived();

                Ok(None)
            },
            Event::TimerExpired => {
                self.timer_expired();

                Ok(None)
            },
            Event::Response(response) => {
                self.response(response);

                Ok(None)
            },
        }
    }

    /// CCSDS 232.1-B-2 - 5.2 FOP-1 Actions
    pub fn output(&mut self) -> Result<Option<Output<'_, Parameters>>, FrameOperationProcedureError> {
        loop {
            match self.step() {
                Step::Finished => return Ok(None),
                Step::Continue => {},
                Step::HigherProceduresNotification(notification) => return Ok(Some(Output::HigherProceduresNotification(notification))),
                Step::TransmitFrame(index) => {
                    if self.sent_queue.get(index).is_some() {
                        return Ok(self.sent_queue_frame_request(index).map(Output::LowerProceduresRequest));
                    }
                },
                Step::AbortRequest => return Ok(Some(Output::LowerProceduresRequest(LowerProceduresRequest::AbortRequest(AbortRequest::new(self.global_virtual_channel_identifier))))),
                Step::SentQueueFull => return Err(FrameOperationProcedureError::SentQueueFull),
                Step::FrameDataUnitTooLong => return Err(FrameOperationProcedureError::FrameDataUnitTooLong),
            }
        }
    }

    fn directive_notification(&self, request_identifier: Parameters::RequestIdentifier, notification_type: directive_notification::NotificationType) -> HigherProceduresNotification<Parameters> {
        HigherProceduresNotification::DirectiveNotification(DirectiveNotification::new(request_identifier, self.global_virtual_channel_identifier, notification_type))
    }

    fn transfer_notification(&self, request_identifier: Parameters::RequestIdentifier, notification_type: transfer_notification::NotificationType) -> HigherProceduresNotification<Parameters> {
        HigherProceduresNotification::TransferNotification(TransferNotification::new(request_identifier, self.global_virtual_channel_identifier, notification_type))
    }

    fn asynchronous_notification(&self, notification_type: asynchronous_notification::NotificationType) -> HigherProceduresNotification<Parameters> {
        HigherProceduresNotification::AsynchronousNotification(AsynchronousNotification::new(self.global_virtual_channel_identifier, notification_type))
    }

    /// CCSDS 232.1-B-2 - 5.2.6 'Transmit Type-BD Frame'
    fn type_bd_frame_request<'a>(&self, frame_data_unit: &'a [u8]) -> LowerProceduresRequest<'a, Parameters> {
        LowerProceduresRequest::TransmitRequestForFrame(TransmitRequestForFrame::new(self.global_virtual_channel_identifier, BypassFlag::TypeB, ControlCommandFlag::TypeD, 0, TransferFrameDataField::FrameDataUnit(frame_data_unit)))
    }

    /// CCSDS 232.1-B-2 - 5.2.4 'Transmit Type-AD Frame'
    fn sent_queue_frame_request(&self, index: usize) -> Option<LowerProceduresRequest<'_, Parameters>> {
        let entry = match self.sent_queue.get(index) {
            Some(entry) => entry,
            None => return None,
        };

        let transmit_request_for_frame = match entry.control_command {
            Some(control_command) => TransmitRequestForFrame::new(self.global_virtual_channel_identifier, BypassFlag::TypeB, ControlCommandFlag::TypeC, 0, TransferFrameDataField::ControlCommand(control_command)),
            None => TransmitRequestForFrame::new(self.global_virtual_channel_identifier, BypassFlag::TypeA, ControlCommandFlag::TypeD, entry.frame_sequence_number, TransferFrameDataField::FrameDataUnit(entry.frame_data_unit())),
        };

        Some(LowerProceduresRequest::TransmitRequestForFrame(transmit_request_for_frame))
    }

    /// CCSDS 232.1-B-2 - 5.2.15 'Alert'
    fn alert(&mut self, reason_code: ReasonCode) {
        self.pending_actions.push_back(Action::CancelTimer);
        self.pending_actions.push_back(Action::PurgeSentQueue);
        self.pending_actions.push_back(Action::PurgeWaitQueue);
        self.pending_actions.push_back(Action::NegativeConfirmInitiateAdServiceDirective);
        self.pending_actions.push_back(Action::Alert(reason_code));
        self.state = State::Initial;
    }

    /// CCSDS 232.1-B-2 - 5.2.14 'Initialize'
    fn initialize(&mut self) {
        self.pending_actions.push_back(Action::PurgeSentQueue);
        self.pending_actions.push_back(Action::PurgeWaitQueue);
        self.pending_actions.push_back(Action::InitializeTransmissionCountAndSuspendState);
    }

    /// CCSDS 232.1-B-2 - 5.2.16 'Suspend'
    fn suspend(&mut self, suspend_state: u8) {
        self.suspend_state = suspend_state;
        self.pending_actions.push_back(Action::Suspend);
        self.state = State::Initial;
    }

    fn is_active_or_retransmitting(&self) -> bool {
        matches!(self.state, State::Active | State::RetransmitWithoutWait | State::RetransmitWithWait)
    }

    /// CCSDS 232.1-B-2 - 5.3.3 FOP-1 State Transitions
    fn directive(&mut self, directive_request: &DirectiveRequest<Parameters>) {
        let request_identifier = directive_request.request_identifier;

        match directive_request.directive_type {
            DirectiveType::InitiateAdServiceWithoutCommunicationsLinkControlWordCheck => {
                if self.state != State::Initial {
                    self.pending_actions.push_back(Action::RejectDirective(request_identifier));

                    return;
                }

                self.pending_actions.push_back(Action::AcceptDirective(request_identifier));
                self.initialize();
                self.pending_actions.push_back(Action::ConfirmDirective(request_identifier));
                self.state = State::Active;
            },
            DirectiveType::InitiateAdServiceWithCommunicationsLinkControlWordCheck => {
                if self.state != State::Initial {
                    self.pending_actions.push_back(Action::RejectDirective(request_identifier));

                    return;
                }

                self.initiate_ad_service_directive_request_identifier = Some(request_identifier);
                self.pending_actions.push_back(Action::AcceptDirective(request_identifier));
                self.initialize();
                self.pending_actions.push_back(Action::StartTimer);
                self.state = State::InitializingWithoutBcFrame;
            },
            DirectiveType::InitiateAdServiceWithUnlock => {
                if self.state != State::Initial || self.bc_out_flag != OutFlag::Ready {
                    self.pending_actions.push_back(Action::RejectDirective(request_identifier));

                    return;
                }

                self.initiate_ad_service_directive_request_identifier = Some(request_identifier);
                self.pending_actions.push_back(Action::AcceptDirective(request_identifier));
                self.initialize();
                self.pending_actions.push_back(Action::TransmitTypeBcFrame(ControlCommand::Unlock));
                self.state = State::InitializingWithBcFrame;
            },
            DirectiveType::InitiateAdServiceWithSetReceiverFrameSequenceNumber(receiver_frame_sequence_number) => {
                if self.state != State::Initial || self.bc_out_flag != OutFlag::Ready {
                    self.pending_actions.push_back(Action::RejectDirective(request_identifier));

                    return;
                }

                self.initiate_ad_service_directive_request_identifier = Some(request_identifier);
                self.pending_actions.push_back(Action::AcceptDirective(request_identifier));
                self.initialize();
                self.pending_actions.push_back(Action::SetFrameSequenceNumbers(receiver_frame_sequence_number));
                self.pending_actions.push_back(Action::TransmitTypeBcFrame(ControlCommand::SetReceiverFrameSequenceNumber(receiver_frame_sequence_number)));
                self.state = State::InitializingWithBcFrame;
            },
            DirectiveType::TerminateAdService => {
                self.pending_actions.push_back(Action::AcceptDirective(request_identifier));

                if self.state != State::Initial {
                    self.alert(ReasonCode::Terminate);
                }

                self.pending_actions.push_back(Action::ConfirmDirective(request_identifier));
            },
            DirectiveType::ResumeAdService => {
                let resumed_state = match (self.state, self.suspend_state) {
                    (State::Initial, SUSPEND_STATE_ACTIVE) => State::Active,
                    (State::Initial, SUSPEND_STATE_RETRANSMIT_WITHOUT_WAIT) => State::RetransmitWithoutWait,
                    (State::Initial, SUSPEND_STATE_RETRANSMIT_WITH_WAIT) => State::RetransmitWithWait,
                    (State::Initial, SUSPEND_STATE_INITIALIZING_WITHOUT_BC_FRAME) => State::InitializingWithoutBcFrame,
                    _ => {
                        self.pending_actions.push_back(Action::RejectDirective(request_identifier));

                        return;
                    },
                };

                self.pending_actions.push_back(Action::AcceptDirective(request_identifier));
                self.pending_actions.push_back(Action::StartTimer);
                self.suspend_state = SUSPEND_STATE_NOT_SUSPENDED;
                self.pending_actions.push_back(Action::ConfirmDirective(request_identifier));
                self.state = resumed_state;
            },
            DirectiveType::SetTransmitterFrameSequenceNumber(transmitter_frame_sequence_number) => {
                if self.state != State::Initial || self.suspend_state != SUSPEND_STATE_NOT_SUSPENDED {
                    self.pending_actions.push_back(Action::RejectDirective(request_identifier));

                    return;
                }

                self.pending_actions.push_back(Action::AcceptDirective(request_identifier));
                self.pending_actions.push_back(Action::SetFrameSequenceNumbers(transmitter_frame_sequence_number));
                self.pending_actions.push_back(Action::ConfirmDirective(request_identifier));
            },
            DirectiveType::SetFopSlidingWindowWidth(fop_sliding_window_width) => {
                if fop_sliding_window_width < FOP_SLIDING_WINDOW_WIDTH_MINIMUM {
                    self.pending_actions.push_back(Action::RejectDirective(request_identifier));

                    return;
                }

                self.pending_actions.push_back(Action::AcceptDirective(request_identifier));
                self.managed_parameters.fop_sliding_window_width = fop_sliding_window_width;
                self.pending_actions.push_back(Action::ConfirmDirective(request_identifier));
            },
            DirectiveType::SetTimerInitialValue(timer_initial_value) => {
                self.pending_actions.push_back(Action::AcceptDirective(request_identifier));
                self.managed_parameters.timer_initial_value = timer_initial_value;
                self.pending_actions.push_back(Action::ConfirmDirective(request_identifier));
            },
            DirectiveType::SetTransmissionLimit(transmission_limit) => {
                self.pending_actions.push_back(Action::AcceptDirective(request_identifier));
                self.managed_parameters.transmission_limit = transmission_limit;
                self.pending_actions.push_back(Action::ConfirmDirective(request_identifier));
            },
            DirectiveType::SetTimeoutType(timeout_type) => {
                let timeout_type = match TimeoutType::try_from(timeout_type) {
                    Ok(timeout_type) => timeout_type,
                    Err(_) => {
                        self.pending_actions.push_back(Action::RejectDirective(request_identifier));

                        return;
                    },
                };

                self.pending_actions.push_back(Action::AcceptDirective(request_identifier));
                self.managed_parameters.timeout_type = timeout_type;
                self.pending_actions.push_back(Action::ConfirmDirective(request_identifier));
            },
        }
    }

    /// CCSDS 232.1-B-2 - 5.3.3 FOP-1 State Transitions
    fn request_to_transfer_frame_data_unit(&mut self, request_to_transfer_frame_data_unit: &RequestToTransferFrameDataUnit<'_, Parameters>) -> Result<bool, ()> {
        let request_identifier = request_to_transfer_frame_data_unit.request_identifier;

        match request_to_transfer_frame_data_unit.service_type {
            ServiceType::SequenceControlledService => {
                if !self.wait_queue.is_empty() || matches!(self.state, State::InitializingWithoutBcFrame | State::InitializingWithBcFrame | State::Initial) {
                    self.pending_actions.push_back(Action::RejectRequestToTransferFrameDataUnit(request_identifier));

                    return Ok(false);
                }

                if !self.wait_queue.add(request_identifier, request_to_transfer_frame_data_unit.frame_data_unit) {
                    return Err(());
                }

                if self.state != State::RetransmitWithWait {
                    self.pending_actions.push_back(Action::LookForFrameDataUnit);
                }

                Ok(false)
            },
            ServiceType::ExpeditedService => {
                if self.bd_out_flag != OutFlag::Ready {
                    self.pending_actions.push_back(Action::RejectRequestToTransferFrameDataUnit(request_identifier));

                    return Ok(false);
                }

                self.bd_out_flag = OutFlag::NotReady;
                self.type_bd_frame_request_identifier = Some(request_identifier);

                Ok(true)
            },
        }
    }

    /// CCSDS 232.1-B-2 - 5.3.3 FOP-1 State Transitions
    fn communications_link_control_word_arrived(&mut self, communications_link_control_word_report: &CommunicationsLinkControlWordReport) {
        let report_value = communications_link_control_word_report.report_value;
        let wait_flag = communications_link_control_word_report.wait_flag;
        let retransmit_flag = communications_link_control_word_report.retransmit_flag;
        let expected_acknowledgement_frame_sequence_number = self.expected_acknowledgement_frame_sequence_number;
        let active_or_retransmitting = self.is_active_or_retransmitting();

        if self.state == State::Initial {
            return;
        }

        if communications_link_control_word_report.lockout_flag {
            if self.state != State::InitializingWithBcFrame {
                self.alert(ReasonCode::Lockout);
            }

            return;
        }

        let outstanding_frames = self.transmitter_frame_sequence_number.wrapping_sub(expected_acknowledgement_frame_sequence_number);
        let acknowledged_frames = report_value.wrapping_sub(expected_acknowledgement_frame_sequence_number);

        if acknowledged_frames > outstanding_frames {
            if self.state != State::InitializingWithBcFrame {
                self.alert(ReasonCode::ExpectedAcknowledgementFrameSequenceNumber);
            }

            return;
        }

        let new_frames_acknowledged = report_value != expected_acknowledgement_frame_sequence_number;

        if report_value == self.transmitter_frame_sequence_number {
            match (retransmit_flag, wait_flag, new_frames_acknowledged) {
                (false, false, false) => match self.state {
                    State::Active | State::Initial => {},
                    State::RetransmitWithoutWait | State::RetransmitWithWait => self.alert(ReasonCode::Synchronization),
                    State::InitializingWithoutBcFrame => {
                        self.pending_actions.push_back(Action::ConfirmInitiateAdServiceDirective);
                        self.pending_actions.push_back(Action::CancelTimer);
                        self.state = State::Active;
                    },
                    State::InitializingWithBcFrame => {
                        self.pending_actions.push_back(Action::ConfirmInitiateAdServiceDirective);
                        self.pending_actions.push_back(Action::ReleaseTypeBcFrame);
                        self.pending_actions.push_back(Action::CancelTimer);
                        self.state = State::Active;
                    },
                },
                (false, false, true) => {
                    if active_or_retransmitting {
                        self.pending_actions.push_back(Action::RemoveAcknowledgedFramesFromSentQueue(report_value));
                        self.pending_actions.push_back(Action::CancelTimer);
                        self.pending_actions.push_back(Action::LookForFrameDataUnit);
                        self.state = State::Active;
                    }
                },
                (false, true, _) => self.alert(ReasonCode::CommunicationsLinkControlWord),
                (true, _, _) => {
                    if self.state != State::InitializingWithBcFrame {
                        self.alert(ReasonCode::Synchronization);
                    }
                },
            }

            return;
        }

        if !active_or_retransmitting {
            return;
        }

        let transmission_limit = self.managed_parameters.transmission_limit;

        match (retransmit_flag, wait_flag, new_frames_acknowledged) {
            (false, false, false) => {
                if self.state != State::Active {
                    self.alert(ReasonCode::Synchronization);
                }
            },
            (false, false, true) => {
                self.pending_actions.push_back(Action::RemoveAcknowledgedFramesFromSentQueue(report_value));
                self.pending_actions.push_back(Action::LookForFrameDataUnit);
                self.state = State::Active;
            },
            (false, true, _) => self.alert(ReasonCode::CommunicationsLinkControlWord),
            (true, _, true) if transmission_limit <= 1 => {
                self.pending_actions.push_back(Action::RemoveAcknowledgedFramesFromSentQueue(report_value));
                self.alert(ReasonCode::Limit);
            },
            (true, _, false) if transmission_limit <= 1 => self.alert(ReasonCode::Limit),
            (true, false, true) => {
                self.pending_actions.push_back(Action::RemoveAcknowledgedFramesFromSentQueue(report_value));
                self.pending_actions.push_back(Action::InitiateRetransmission);
                self.pending_actions.push_back(Action::LookForFrameDataUnit);
                self.state = State::RetransmitWithoutWait;
            },
            (true, true, true) => {
                self.pending_actions.push_back(Action::RemoveAcknowledgedFramesFromSentQueue(report_value));
                self.state = State::RetransmitWithWait;
            },
            (true, false, false) if self.transmission_count < transmission_limit => {
                if self.state != State::RetransmitWithoutWait {
                    self.pending_actions.push_back(Action::InitiateRetransmission);
                    self.pending_actions.push_back(Action::LookForFrameDataUnit);
                }

                self.state = State::RetransmitWithoutWait;
            },
            (true, true, false) if self.transmission_count < transmission_limit => self.state = State::RetransmitWithWait,
            (true, false, false) => self.state = State::RetransmitWithoutWait,
            (true, true, false) => self.state = State::RetransmitWithWait,
        }
    }

    /// CCSDS 232.1-B-2 - 5.3.3 FOP-1 State Transitions
    fn invalid_communications_link_control_word_arrived(&mut self) {
        if self.state != State::Initial {
            self.alert(ReasonCode::CommunicationsLinkControlWord);
        }
    }

    /// CCSDS 232.1-B-2 - 5.3.3 FOP-1 State Transitions
    fn timer_expired(&mut self) {
        let timeout_type = self.managed_parameters.timeout_type;

        if self.transmission_count < self.managed_parameters.transmission_limit {
            match (self.state, timeout_type) {
                (State::Active | State::RetransmitWithoutWait, _) => {
                    self.pending_actions.push_back(Action::InitiateRetransmission);
                    self.pending_actions.push_back(Action::LookForFrameDataUnit);
                },
                (State::InitializingWithoutBcFrame, TimeoutType::Alert) => self.alert(ReasonCode::Timer),
                (State::InitializingWithoutBcFrame, TimeoutType::Suspend) => self.suspend(SUSPEND_STATE_INITIALIZING_WITHOUT_BC_FRAME),
                (State::InitializingWithBcFrame, _) => {
                    self.pending_actions.push_back(Action::InitiateRetransmission);
                    self.pending_actions.push_back(Action::LookForDirective);
                },
                (State::RetransmitWithWait | State::Initial, _) => {},
            }

            return;
        }

        match (self.state, timeout_type) {
            (State::Initial, _) => {},
            (State::InitializingWithBcFrame, _) => self.alert(ReasonCode::Timer),
            (_, TimeoutType::Alert) => self.alert(ReasonCode::Timer),
            (State::Active, TimeoutType::Suspend) => self.suspend(SUSPEND_STATE_ACTIVE),
            (State::RetransmitWithoutWait, TimeoutType::Suspend) => self.suspend(SUSPEND_STATE_RETRANSMIT_WITHOUT_WAIT),
            (State::RetransmitWithWait, TimeoutType::Suspend) => self.suspend(SUSPEND_STATE_RETRANSMIT_WITH_WAIT),
            (State::InitializingWithoutBcFrame, TimeoutType::Suspend) => self.suspend(SUSPEND_STATE_INITIALIZING_WITHOUT_BC_FRAME),
        }
    }

    /// CCSDS 232.1-B-2 - 5.3.3 FOP-1 State Transitions
    fn response(&mut self, response: &Response<Parameters>) {
        match response.response_type {
            ResponseType::AdAccept => {
                self.ad_out_flag = OutFlag::Ready;

                if matches!(self.state, State::Active | State::RetransmitWithoutWait) {
                    self.pending_actions.push_back(Action::LookForFrameDataUnit);
                }
            },
            ResponseType::BcAccept => {
                self.bc_out_flag = OutFlag::Ready;

                if self.state == State::InitializingWithBcFrame {
                    self.pending_actions.push_back(Action::LookForDirective);
                }
            },
            ResponseType::BdAccept => {
                self.bd_out_flag = OutFlag::Ready;

                if let Some(request_identifier) = self.type_bd_frame_request_identifier.take() {
                    self.pending_actions.push_back(Action::AcceptRequestToTransferFrameDataUnit(request_identifier));
                }
            },
            ResponseType::AdReject | ResponseType::BcReject | ResponseType::BdReject => self.alert(ReasonCode::LowerLayerInterface),
        }
    }

    /// CCSDS 232.1-B-2 - 5.2 FOP-1 Actions
    fn step(&mut self) -> Step<Parameters> {
        let action = match self.pending_actions.pop_front() {
            Some(action) => action,
            None => return Step::Finished,
        };

        match action {
            Action::AcceptDirective(request_identifier) => Step::HigherProceduresNotification(self.directive_notification(request_identifier, directive_notification::NotificationType::AcceptResponseToDirective)),
            Action::RejectDirective(request_identifier) => Step::HigherProceduresNotification(self.directive_notification(request_identifier, directive_notification::NotificationType::RejectResponseToDirective)),
            Action::ConfirmDirective(request_identifier) => Step::HigherProceduresNotification(self.directive_notification(request_identifier, directive_notification::NotificationType::PositiveConfirmResponseToDirective)),
            Action::ConfirmInitiateAdServiceDirective => match self.initiate_ad_service_directive_request_identifier.take() {
                Some(request_identifier) => Step::HigherProceduresNotification(self.directive_notification(request_identifier, directive_notification::NotificationType::PositiveConfirmResponseToDirective)),
                None => Step::Continue,
            },
            Action::NegativeConfirmInitiateAdServiceDirective => match self.initiate_ad_service_directive_request_identifier.take() {
                Some(request_identifier) => Step::HigherProceduresNotification(self.directive_notification(request_identifier, directive_notification::NotificationType::NegativeConfirmResponseToDirective)),
                None => Step::Continue,
            },
            Action::AcceptRequestToTransferFrameDataUnit(request_identifier) => Step::HigherProceduresNotification(self.transfer_notification(request_identifier, transfer_notification::NotificationType::AcceptResponseToRequestToTransferFrameDataUnit)),
            Action::RejectRequestToTransferFrameDataUnit(request_identifier) => Step::HigherProceduresNotification(self.transfer_notification(request_identifier, transfer_notification::NotificationType::RejectResponseToRequestToTransferFrameDataUnit)),
            Action::StartTimer => {
                self.timer.start(self.managed_parameters.timer_initial_value);

                Step::Continue
            },
            Action::CancelTimer => {
                self.timer.cancel();

                Step::Continue
            },
            Action::PurgeSentQueue => self.purge_sent_queue(),
            Action::PurgeWaitQueue => match self.wait_queue.request_identifier.take() {
                Some(request_identifier) => Step::HigherProceduresNotification(self.transfer_notification(request_identifier, transfer_notification::NotificationType::RejectResponseToRequestToTransferFrameDataUnit)),
                None => Step::Continue,
            },
            Action::InitializeTransmissionCountAndSuspendState => {
                self.transmission_count = 1;
                self.suspend_state = SUSPEND_STATE_NOT_SUSPENDED;

                Step::Continue
            },
            Action::SetFrameSequenceNumbers(frame_sequence_number) => {
                self.transmitter_frame_sequence_number = frame_sequence_number;
                self.expected_acknowledgement_frame_sequence_number = frame_sequence_number;

                Step::Continue
            },
            Action::Alert(reason_code) => Step::HigherProceduresNotification(self.asynchronous_notification(asynchronous_notification::NotificationType::Alert(reason_code))),
            Action::Suspend => Step::HigherProceduresNotification(self.asynchronous_notification(asynchronous_notification::NotificationType::Suspend)),
            Action::RemoveAcknowledgedFramesFromSentQueue(report_value) => self.remove_acknowledged_frames_from_sent_queue(report_value),
            Action::InitiateRetransmission => {
                self.transmission_count = self.transmission_count.saturating_add(1);
                self.timer.start(self.managed_parameters.timer_initial_value);

                for index in 0..self.sent_queue.len() {
                    if let Some(entry) = self.sent_queue.get_mut(index) {
                        entry.to_be_retransmitted_flag = true;
                    }
                }

                Step::AbortRequest
            },
            Action::LookForFrameDataUnit => self.look_for_frame_data_unit(),
            Action::LookForDirective => self.look_for_directive(),
            Action::TransmitFrame(index) => Step::TransmitFrame(index),
            Action::TransmitTypeBcFrame(control_command) => self.transmit_type_bc_frame(control_command),
            Action::ReleaseTypeBcFrame => {
                let type_bc_frame = matches!(self.sent_queue.get(0), Some(entry) if entry.control_command.is_some());

                if type_bc_frame {
                    self.sent_queue.pop_front();
                }

                Step::Continue
            },
        }
    }

    /// CCSDS 232.1-B-2 - 5.2.2 'Purging the Sent_Queue'
    fn purge_sent_queue(&mut self) -> Step<Parameters> {
        let request_identifier = match self.sent_queue.pop_front() {
            Some(entry) => entry.request_identifier,
            None => return Step::Continue,
        };

        self.pending_actions.push_front(Action::PurgeSentQueue);

        match request_identifier {
            Some(request_identifier) => Step::HigherProceduresNotification(self.transfer_notification(request_identifier, transfer_notification::NotificationType::NegativeConfirmResponseToRequestToTransferFrameDataUnit)),
            None => Step::Continue,
        }
    }

    /// CCSDS 232.1-B-2 - 5.2.8 'Remove Acknowledged Frames from Sent_Queue'
    fn remove_acknowledged_frames_from_sent_queue(&mut self, report_value: u8) -> Step<Parameters> {
        let acknowledged = match self.sent_queue.get(0) {
            Some(entry) => entry.control_command.is_none() && entry.frame_sequence_number != report_value,
            None => false,
        };

        if !acknowledged {
            self.expected_acknowledgement_frame_sequence_number = report_value;
            self.transmission_count = 1;

            return Step::Continue;
        }

        let request_identifier = match self.sent_queue.pop_front() {
            Some(entry) => entry.request_identifier,
            None => None,
        };

        self.pending_actions.push_front(Action::RemoveAcknowledgedFramesFromSentQueue(report_value));

        match request_identifier {
            Some(request_identifier) => Step::HigherProceduresNotification(self.transfer_notification(request_identifier, transfer_notification::NotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit)),
            None => Step::Continue,
        }
    }

    /// CCSDS 232.1-B-2 - 5.2.10 'Look for FDU'
    fn look_for_frame_data_unit(&mut self) -> Step<Parameters> {
        if self.ad_out_flag != OutFlag::Ready {
            return Step::Continue;
        }

        for index in 0..self.sent_queue.len() {
            if let Some(entry) = self.sent_queue.get_mut(index)
                && entry.control_command.is_none()
                && entry.to_be_retransmitted_flag
            {
                entry.to_be_retransmitted_flag = false;
                self.ad_out_flag = OutFlag::NotReady;

                return Step::TransmitFrame(index);
            }
        }

        let outstanding_frames = self.transmitter_frame_sequence_number.wrapping_sub(self.expected_acknowledgement_frame_sequence_number);

        if outstanding_frames >= self.managed_parameters.fop_sliding_window_width || self.wait_queue.is_empty() {
            return Step::Continue;
        }

        self.transmit_type_ad_frame()
    }

    /// CCSDS 232.1-B-2 - 5.2.4 'Transmit Type-AD Frame'
    fn transmit_type_ad_frame(&mut self) -> Step<Parameters> {
        let sent_queue_was_empty = self.sent_queue.is_empty();

        let index = match self.sent_queue.push_back() {
            Some(index) => index,
            None => return Step::SentQueueFull,
        };

        let entry = match self.sent_queue.get_mut(index) {
            Some(entry) => entry,
            None => return Step::SentQueueFull,
        };

        let frame_data_unit = self.wait_queue.frame_data_unit();
        let frame_data_unit_length = frame_data_unit.len();

        match entry.buffer.get_mut(..frame_data_unit_length) {
            Some(buffer) => buffer.copy_from_slice(frame_data_unit),
            None => {
                self.sent_queue.length -= 1;

                return Step::FrameDataUnitTooLong;
            },
        }

        let request_identifier = self.wait_queue.request_identifier.take();

        entry.frame_data_unit_length = frame_data_unit_length;
        entry.frame_sequence_number = self.transmitter_frame_sequence_number;
        entry.control_command = None;
        entry.request_identifier = request_identifier;
        entry.to_be_retransmitted_flag = false;

        self.transmitter_frame_sequence_number = self.transmitter_frame_sequence_number.wrapping_add(1);

        if sent_queue_was_empty {
            self.transmission_count = 1;
        }

        self.timer.start(self.managed_parameters.timer_initial_value);
        self.ad_out_flag = OutFlag::NotReady;
        self.pending_actions.push_front(Action::TransmitFrame(index));

        match request_identifier {
            Some(request_identifier) => Step::HigherProceduresNotification(self.transfer_notification(request_identifier, transfer_notification::NotificationType::AcceptResponseToRequestToTransferFrameDataUnit)),
            None => Step::Continue,
        }
    }

    /// CCSDS 232.1-B-2 - 5.2.9 'Look for Directive'
    fn look_for_directive(&mut self) -> Step<Parameters> {
        if self.bc_out_flag != OutFlag::Ready {
            return Step::Continue;
        }

        if let Some(entry) = self.sent_queue.get_mut(0)
            && entry.control_command.is_some()
            && entry.to_be_retransmitted_flag
        {
            entry.to_be_retransmitted_flag = false;
            self.bc_out_flag = OutFlag::NotReady;

            return Step::TransmitFrame(0);
        }

        Step::Continue
    }

    /// CCSDS 232.1-B-2 - 5.2.5 'Transmit Type-BC Frame'
    fn transmit_type_bc_frame(&mut self, control_command: ControlCommand) -> Step<Parameters> {
        let index = match self.sent_queue.push_back() {
            Some(index) => index,
            None => return Step::SentQueueFull,
        };

        if let Some(entry) = self.sent_queue.get_mut(index) {
            entry.frame_data_unit_length = 0;
            entry.frame_sequence_number = 0;
            entry.control_command = Some(control_command);
            entry.request_identifier = None;
            entry.to_be_retransmitted_flag = false;
        }

        self.transmission_count = 1;
        self.timer.start(self.managed_parameters.timer_initial_value);
        self.bc_out_flag = OutFlag::NotReady;

        Step::TransmitFrame(index)
    }
}

#[cfg(test)]
mod test {
    use crate::function::frame_operation_procedure::Event;
    use crate::function::frame_operation_procedure::FrameOperationProcedureError;
    use crate::function::frame_operation_procedure::OutFlag;
    use crate::function::frame_operation_procedure::State;
    use crate::function::frame_operation_procedure::frame_operation_procedure::FrameOperationProcedure;
    use crate::function::frame_operation_procedure::sent_queue::SentQueue;
    use crate::function::frame_operation_procedure::sent_queue::SentQueueEntry;
    use crate::function::frame_operation_procedure::wait_queue::WaitQueue;
    use crate::function::managed_parameters::FrameOperationProcedureManagedParameters;
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::TimeoutType;
    use crate::function::test::GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER;
    use crate::function::test::HigherProceduresRecorder;
    use crate::function::test::LowerProceduresRecorder;
    use crate::function::test::TestParameters;
    use crate::function::test::TestTimer;
    use crate::function::test::abort_request;
    use crate::function::test::alert;
    use crate::function::test::directive;
    use crate::function::test::operate;
    use crate::function::test::recorded;
    use crate::function::test::suspend;
    use crate::function::test::transfer;
    use crate::function::test::type_ad_frame;
    use crate::function::test::type_bc_frame;
    use crate::function::test::type_bd_frame;
    use crate::service::ControlCommand;
    use crate::service::ServiceType;
    use crate::service::asynchronous_notification::ReasonCode;
    use crate::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
    use crate::service::directive_notification::NotificationType::AcceptResponseToDirective;
    use crate::service::directive_notification::NotificationType::NegativeConfirmResponseToDirective;
    use crate::service::directive_notification::NotificationType::PositiveConfirmResponseToDirective;
    use crate::service::directive_notification::NotificationType::RejectResponseToDirective;
    use crate::service::directive_request::DirectiveRequest;
    use crate::service::directive_request::DirectiveType;
    use crate::service::request_to_transfer_frame_data_unit::RequestToTransferFrameDataUnit;
    use crate::service::response::Response;
    use crate::service::response::ResponseType;
    use crate::service::transfer_notification::NotificationType::AcceptResponseToRequestToTransferFrameDataUnit;
    use crate::service::transfer_notification::NotificationType::NegativeConfirmResponseToRequestToTransferFrameDataUnit;
    use crate::service::transfer_notification::NotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit;
    use crate::service::transfer_notification::NotificationType::RejectResponseToRequestToTransferFrameDataUnit;

    type TestFrameOperationProcedure<'q, 'b> = FrameOperationProcedure<'q, 'b, TestParameters, TestTimer>;

    const TIMER_INITIAL_VALUE: u32 = 100;

    macro_rules! frame_operation_procedure {
        ($name:ident, $fop_sliding_window_width:expr, $transmission_limit:expr, $timeout_type:expr) => {
            let mut wait_queue_buffer = [0u8; 4];
            let mut sent_queue_buffers = [[0u8; 4]; 4];
            let mut sent_queue_entries = sent_queue_buffers.each_mut().map(|buffer| SentQueueEntry::new(buffer));
            let managed_parameters = FrameOperationProcedureManagedParameters {
                timer_initial_value: TIMER_INITIAL_VALUE,
                transmission_limit: $transmission_limit,
                fop_sliding_window_width: $fop_sliding_window_width,
                timeout_type: $timeout_type,
            };

            let mut $name: TestFrameOperationProcedure<'_, '_> = match FrameOperationProcedure::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, managed_parameters, TestTimer::default(), WaitQueue::new(&mut wait_queue_buffer), SentQueue::new(&mut sent_queue_entries)) {
                Ok(frame_operation_procedure) => frame_operation_procedure,
                Err(error) => panic!("{error:?}"),
            };
        };
    }

    struct Recorders {
        higher_procedures: HigherProceduresRecorder,
        lower_procedures: LowerProceduresRecorder,
    }

    impl Recorders {
        fn new() -> Self {
            Self {
                higher_procedures: HigherProceduresRecorder::new(),
                lower_procedures: LowerProceduresRecorder::new(),
            }
        }

        fn directive(&mut self, frame_operation_procedure: &mut TestFrameOperationProcedure<'_, '_>, request_identifier: u8, directive_type: DirectiveType) {
            let directive_request = DirectiveRequest::new(request_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, directive_type);

            assert_eq!(self.operate(frame_operation_procedure, &Event::DirectiveRequest(directive_request)), Ok(()));
        }

        fn request(&mut self, frame_operation_procedure: &mut TestFrameOperationProcedure<'_, '_>, request_identifier: u8, service_type: ServiceType) {
            let frame_data_unit = [request_identifier];
            let request_to_transfer_frame_data_unit = RequestToTransferFrameDataUnit::new(request_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, &frame_data_unit, service_type);

            assert_eq!(self.operate(frame_operation_procedure, &Event::RequestToTransferFrameDataUnit(request_to_transfer_frame_data_unit)), Ok(()));
        }

        fn communications_link_control_word(&mut self, frame_operation_procedure: &mut TestFrameOperationProcedure<'_, '_>, lockout_flag: bool, wait_flag: bool, retransmit_flag: bool, report_value: u8) {
            let communications_link_control_word_report = CommunicationsLinkControlWordReport {
                lockout_flag,
                wait_flag,
                retransmit_flag,
                farm_b_counter: 0,
                report_value,
            };

            assert_eq!(self.operate(frame_operation_procedure, &Event::CommunicationsLinkControlWordArrived(communications_link_control_word_report)), Ok(()));
        }

        fn timer_expired(&mut self, frame_operation_procedure: &mut TestFrameOperationProcedure<'_, '_>) {
            assert_eq!(self.operate(frame_operation_procedure, &Event::TimerExpired), Ok(()));
        }

        fn response(&mut self, frame_operation_procedure: &mut TestFrameOperationProcedure<'_, '_>, response_type: ResponseType) {
            let response = Response::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, response_type);

            assert_eq!(self.operate(frame_operation_procedure, &Event::Response(response)), Ok(()));
        }

        fn operate(&mut self, frame_operation_procedure: &mut TestFrameOperationProcedure<'_, '_>, event: &Event<'_, TestParameters>) -> Result<(), FrameOperationProcedureError> {
            operate(frame_operation_procedure, event, |notification| self.higher_procedures.record(notification), |request| self.lower_procedures.record(request))
        }

        /// Initiates the AD Service without a CLCW check and clears the recorders.
        fn initiate(&mut self, frame_operation_procedure: &mut TestFrameOperationProcedure<'_, '_>) {
            self.directive(frame_operation_procedure, 0, DirectiveType::InitiateAdServiceWithoutCommunicationsLinkControlWordCheck);
            self.higher_procedures.take();
            self.lower_procedures.take();
        }
    }

    #[test]
    fn validates_managed_parameters() {
        let mut wait_queue_buffer = [0u8; 1];
        let mut sent_queue_entries: [SentQueueEntry<'_, u8>; 0] = [];
        let managed_parameters = FrameOperationProcedureManagedParameters {
            timer_initial_value: TIMER_INITIAL_VALUE,
            transmission_limit: 1,
            fop_sliding_window_width: 0,
            timeout_type: TimeoutType::Alert,
        };

        let frame_operation_procedure = FrameOperationProcedure::<TestParameters, TestTimer>::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, managed_parameters, TestTimer::default(), WaitQueue::new(&mut wait_queue_buffer), SentQueue::new(&mut sent_queue_entries));

        assert_eq!(frame_operation_procedure.err(), Some(FrameOperationProcedureError::ManagedParametersError(ManagedParametersError::InvalidFopSlidingWindowWidth)));
    }

    #[test]
    fn initiates_ad_service_without_communications_link_control_word_check() {
        frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        assert_eq!(frame_operation_procedure.state, State::Initial);

        recorders.directive(&mut frame_operation_procedure, 1, DirectiveType::InitiateAdServiceWithoutCommunicationsLinkControlWordCheck);

        assert_eq!(frame_operation_procedure.state, State::Active);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(1, AcceptResponseToDirective), directive(1, PositiveConfirmResponseToDirective)]));

        recorders.directive(&mut frame_operation_procedure, 2, DirectiveType::InitiateAdServiceWithoutCommunicationsLinkControlWordCheck);

        assert_eq!(frame_operation_procedure.state, State::Active);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(2, RejectResponseToDirective)]));
    }

    #[test]
    fn transfers_type_ad_frames() {
        frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        recorders.request(&mut frame_operation_procedure, 1, ServiceType::SequenceControlledService);

        assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(1, RejectResponseToRequestToTransferFrameDataUnit)]));

        recorders.initiate(&mut frame_operation_procedure);
        recorders.request(&mut frame_operation_procedure, 1, ServiceType::SequenceControlledService);

        assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(1, AcceptResponseToRequestToTransferFrameDataUnit)]));
        assert_eq!(recorders.lower_procedures.take(), recorded(&[type_ad_frame(0, 1)]));
        assert_eq!(frame_operation_procedure.transmitter_frame_sequence_number, 1);
        assert_eq!(frame_operation_procedure.ad_out_flag, OutFlag::NotReady);
        assert!(frame_operation_procedure.timer.running);

        recorders.request(&mut frame_operation_procedure, 2, ServiceType::SequenceControlledService);

        assert_eq!(recorders.higher_procedures.take(), recorded(&[]));

        recorders.request(&mut frame_operation_procedure, 3, ServiceType::SequenceControlledService);

        assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(3, RejectResponseToRequestToTransferFrameDataUnit)]));

        recorders.response(&mut frame_operation_procedure, ResponseType::AdAccept);

        assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(2, AcceptResponseToRequestToTransferFrameDataUnit)]));
        assert_eq!(recorders.lower_procedures.take(), recorded(&[type_ad_frame(1, 2)]));

        recorders.response(&mut frame_operation_procedure, ResponseType::AdAccept);
        recorders.communications_link_control_word(&mut frame_operation_procedure, false, false, false, 1);

        assert_eq!(frame_operation_procedure.state, State::Active);
        assert_eq!(frame_operation_procedure.expected_acknowledgement_frame_sequence_number, 1);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(1, PositiveConfirmResponseToRequestToTransferFrameDataUnit)]));
        assert!(frame_operation_procedure.timer.running);

        recorders.communications_link_control_word(&mut frame_operation_procedure, false, false, false, 2);

        assert_eq!(frame_operation_procedure.expected_acknowledgement_frame_sequence_number, 2);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(2, PositiveConfirmResponseToRequestToTransferFrameDataUnit)]));
        assert!(!frame_operation_procedure.timer.running);
        assert!(frame_operation_procedure.sent_queue.is_empty());
    }

    #[test]
    fn limits_frames_to_fop_sliding_window_width() {
        frame_operation_procedure!(frame_operation_procedure, 1, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        recorders.initiate(&mut frame_operation_procedure);
        recorders.request(&mut frame_operation_procedure, 1, ServiceType::SequenceControlledService);
        recorders.response(&mut frame_operation_procedure, ResponseType::AdAccept);
        recorders.request(&mut frame_operation_procedure, 2, ServiceType::SequenceControlledService);
        recorders.higher_procedures.take();
        recorders.lower_procedures.take();

        recorders.response(&mut frame_operation_procedure, ResponseType::AdAccept);

        assert_eq!(recorders.lower_procedures.take(), recorded(&[]));

        recorders.communications_link_control_word(&mut frame_operation_procedure, false, false, false, 1);

        assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(1, PositiveConfirmResponseToRequestToTransferFrameDataUnit), transfer(2, AcceptResponseToRequestToTransferFrameDataUnit)]));
        assert_eq!(recorders.lower_procedures.take(), recorded(&[type_ad_frame(1, 2)]));
    }

    #[test]
    fn retransmits_negatively_acknowledged_frames() {
        frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        recorders.initiate(&mut frame_operation_procedure);

        for request_identifier in 1..=3 {
            recorders.request(&mut frame_operation_procedure, request_identifier, ServiceType::SequenceControlledService);
            recorders.response(&mut frame_operation_procedure, ResponseType::AdAccept);
        }

        recorders.higher_procedures.take();
        recorders.lower_procedures.take();

        recorders.communications_link_control_word(&mut frame_operation_procedure, false, false, true, 1);

        assert_eq!(frame_operation_procedure.state, State::RetransmitWithoutWait);
        assert_eq!(frame_operation_procedure.transmission_count, 2);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(1, PositiveConfirmResponseToRequestToTransferFrameDataUnit)]));
        assert_eq!(recorders.lower_procedures.take(), recorded(&[abort_request(), type_ad_frame(1, 2)]));

        recorders.communications_link_control_word(&mut frame_operation_procedure, false, false, true, 1);

        assert_eq!(frame_operation_procedure.state, State::RetransmitWithoutWait);
        assert_eq!(recorders.lower_procedures.take(), recorded(&[]));

        recorders.response(&mut frame_operation_procedure, ResponseType::AdAccept);

        assert_eq!(recorders.lower_procedures.take(), recorded(&[type_ad_frame(2, 3)]));

        recorders.communications_link_control_word(&mut frame_operation_procedure, false, true, true, 1);

        assert_eq!(frame_operation_procedure.state, State::RetransmitWithWait);

        recorders.communications_link_control_word(&mut frame_operation_procedure, false, false, true, 1);

        assert_eq!(frame_operation_procedure.state, State::RetransmitWithoutWait);
        assert_eq!(frame_operation_procedure.transmission_count, 3);
        assert_eq!(recorders.lower_procedures.take(), recorded(&[abort_request()]));

        recorders.communications_link_control_word(&mut frame_operation_procedure, false, true, true, 1);

        assert_eq!(frame_operation_procedure.state, State::RetransmitWithWait);

        recorders.communications_link_control_word(&mut frame_operation_procedure, false, false, true, 1);

        assert_eq!(frame_operation_procedure.state, State::RetransmitWithoutWait);
        assert_eq!(recorders.lower_procedures.take(), recorded(&[]));

        recorders.communications_link_control_word(&mut frame_operation_procedure, false, false, false, 3);

        assert_eq!(frame_operation_procedure.state, State::Active);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(2, PositiveConfirmResponseToRequestToTransferFrameDataUnit), transfer(3, PositiveConfirmResponseToRequestToTransferFrameDataUnit)]));
    }

    #[test]
    fn alerts_at_transmission_limit_of_one() {
        frame_operation_procedure!(frame_operation_procedure, 4, 1, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        recorders.initiate(&mut frame_operation_procedure);
        recorders.request(&mut frame_operation_procedure, 1, ServiceType::SequenceControlledService);
        recorders.response(&mut frame_operation_procedure, ResponseType::AdAccept);
        recorders.request(&mut frame_operation_procedure, 2, ServiceType::SequenceControlledService);
        recorders.higher_procedures.take();
        recorders.lower_procedures.take();

        recorders.communications_link_control_word(&mut frame_operation_procedure, false, false, true, 1);

        assert_eq!(frame_operation_procedure.state, State::Initial);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(1, PositiveConfirmResponseToRequestToTransferFrameDataUnit), transfer(2, NegativeConfirmResponseToRequestToTransferFrameDataUnit), alert(ReasonCode::Limit)]));
        assert!(!frame_operation_procedure.timer.running);
    }

    #[test]
    fn alerts_on_communications_link_control_word_exceptions() {
        let cases = [
            ((true, false, false, 0), ReasonCode::Lockout),
            ((false, false, false, 5), ReasonCode::ExpectedAcknowledgementFrameSequenceNumber),
            ((false, true, false, 1), ReasonCode::CommunicationsLinkControlWord),
            ((false, false, true, 1), ReasonCode::Synchronization),
            ((false, true, false, 0), ReasonCode::CommunicationsLinkControlWord),
        ];

        for ((lockout_flag, wait_flag, retransmit_flag, report_value), reason_code) in cases {
            frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
            let mut recorders = Recorders::new();

            recorders.initiate(&mut frame_operation_procedure);
            recorders.request(&mut frame_operation_procedure, 1, ServiceType::SequenceControlledService);
            recorders.higher_procedures.take();

            recorders.communications_link_control_word(&mut frame_operation_procedure, lockout_flag, wait_flag, retransmit_flag, report_value);

            assert_eq!(frame_operation_procedure.state, State::Initial);
            assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(1, NegativeConfirmResponseToRequestToTransferFrameDataUnit), alert(reason_code)]));
        }
    }

    #[test]
    fn alerts_on_invalid_communications_link_control_word() {
        frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        assert_eq!(recorders.operate(&mut frame_operation_procedure, &Event::InvalidCommunicationsLinkControlWordArrived), Ok(()));
        assert_eq!(recorders.higher_procedures.take(), recorded(&[]));

        recorders.initiate(&mut frame_operation_procedure);

        assert_eq!(recorders.operate(&mut frame_operation_procedure, &Event::InvalidCommunicationsLinkControlWordArrived), Ok(()));
        assert_eq!(frame_operation_procedure.state, State::Initial);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[alert(ReasonCode::CommunicationsLinkControlWord)]));
    }

    #[test]
    fn retransmits_on_timer_expiry() {
        frame_operation_procedure!(frame_operation_procedure, 4, 2, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        recorders.initiate(&mut frame_operation_procedure);
        recorders.request(&mut frame_operation_procedure, 1, ServiceType::SequenceControlledService);
        recorders.response(&mut frame_operation_procedure, ResponseType::AdAccept);
        recorders.higher_procedures.take();
        recorders.lower_procedures.take();

        recorders.timer_expired(&mut frame_operation_procedure);

        assert_eq!(frame_operation_procedure.state, State::Active);
        assert_eq!(recorders.lower_procedures.take(), recorded(&[abort_request(), type_ad_frame(0, 1)]));

        recorders.timer_expired(&mut frame_operation_procedure);

        assert_eq!(frame_operation_procedure.state, State::Initial);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(1, NegativeConfirmResponseToRequestToTransferFrameDataUnit), alert(ReasonCode::Timer)]));
    }

    #[test]
    fn suspends_and_resumes_ad_service() {
        frame_operation_procedure!(frame_operation_procedure, 4, 1, TimeoutType::Suspend);
        let mut recorders = Recorders::new();

        recorders.initiate(&mut frame_operation_procedure);
        recorders.request(&mut frame_operation_procedure, 1, ServiceType::SequenceControlledService);
        recorders.higher_procedures.take();

        recorders.timer_expired(&mut frame_operation_procedure);

        assert_eq!(frame_operation_procedure.state, State::Initial);
        assert_eq!(frame_operation_procedure.suspend_state, 1);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[suspend()]));
        assert_eq!(frame_operation_procedure.sent_queue.len(), 1);

        recorders.directive(&mut frame_operation_procedure, 2, DirectiveType::SetTransmitterFrameSequenceNumber(9));

        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(2, RejectResponseToDirective)]));

        recorders.directive(&mut frame_operation_procedure, 3, DirectiveType::ResumeAdService);

        assert_eq!(frame_operation_procedure.state, State::Active);
        assert_eq!(frame_operation_procedure.suspend_state, 0);
        assert!(frame_operation_procedure.timer.running);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(3, AcceptResponseToDirective), directive(3, PositiveConfirmResponseToDirective)]));

        recorders.directive(&mut frame_operation_procedure, 4, DirectiveType::ResumeAdService);

        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(4, RejectResponseToDirective)]));
    }

    #[test]
    fn initiates_ad_service_with_communications_link_control_word_check() {
        frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        recorders.directive(&mut frame_operation_procedure, 1, DirectiveType::InitiateAdServiceWithCommunicationsLinkControlWordCheck);

        assert_eq!(frame_operation_procedure.state, State::InitializingWithoutBcFrame);
        assert!(frame_operation_procedure.timer.running);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(1, AcceptResponseToDirective)]));

        recorders.communications_link_control_word(&mut frame_operation_procedure, false, false, false, 0);

        assert_eq!(frame_operation_procedure.state, State::Active);
        assert!(!frame_operation_procedure.timer.running);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(1, PositiveConfirmResponseToDirective)]));
    }

    #[test]
    fn alerts_when_initialization_times_out() {
        frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        recorders.directive(&mut frame_operation_procedure, 1, DirectiveType::InitiateAdServiceWithCommunicationsLinkControlWordCheck);
        recorders.higher_procedures.take();
        recorders.timer_expired(&mut frame_operation_procedure);

        assert_eq!(frame_operation_procedure.state, State::Initial);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(1, NegativeConfirmResponseToDirective), alert(ReasonCode::Timer)]));
    }

    #[test]
    fn initiates_ad_service_with_unlock() {
        frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        recorders.directive(&mut frame_operation_procedure, 1, DirectiveType::InitiateAdServiceWithUnlock);

        assert_eq!(frame_operation_procedure.state, State::InitializingWithBcFrame);
        assert_eq!(frame_operation_procedure.bc_out_flag, OutFlag::NotReady);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(1, AcceptResponseToDirective)]));
        assert_eq!(recorders.lower_procedures.take(), recorded(&[type_bc_frame(ControlCommand::Unlock)]));

        recorders.timer_expired(&mut frame_operation_procedure);

        assert_eq!(recorders.lower_procedures.take(), recorded(&[abort_request()]));

        recorders.response(&mut frame_operation_procedure, ResponseType::BcAccept);

        assert_eq!(recorders.lower_procedures.take(), recorded(&[type_bc_frame(ControlCommand::Unlock)]));

        recorders.communications_link_control_word(&mut frame_operation_procedure, true, false, false, 0);

        assert_eq!(frame_operation_procedure.state, State::InitializingWithBcFrame);

        recorders.communications_link_control_word(&mut frame_operation_procedure, false, false, false, 0);

        assert_eq!(frame_operation_procedure.state, State::Active);
        assert!(frame_operation_procedure.sent_queue.is_empty());
        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(1, PositiveConfirmResponseToDirective)]));
    }

    #[test]
    fn initiates_ad_service_with_set_receiver_frame_sequence_number() {
        frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        recorders.directive(&mut frame_operation_procedure, 1, DirectiveType::InitiateAdServiceWithSetReceiverFrameSequenceNumber(200));

        assert_eq!(frame_operation_procedure.state, State::InitializingWithBcFrame);
        assert_eq!(frame_operation_procedure.transmitter_frame_sequence_number, 200);
        assert_eq!(frame_operation_procedure.expected_acknowledgement_frame_sequence_number, 200);
        assert_eq!(recorders.lower_procedures.take(), recorded(&[type_bc_frame(ControlCommand::SetReceiverFrameSequenceNumber(200))]));

        recorders.directive(&mut frame_operation_procedure, 2, DirectiveType::InitiateAdServiceWithUnlock);

        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(1, AcceptResponseToDirective), directive(2, RejectResponseToDirective)]));
    }

    #[test]
    fn rejects_initiation_while_bc_out_flag_not_ready() {
        frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        frame_operation_procedure.bc_out_flag = OutFlag::NotReady;

        recorders.directive(&mut frame_operation_procedure, 1, DirectiveType::InitiateAdServiceWithUnlock);
        recorders.directive(&mut frame_operation_procedure, 2, DirectiveType::InitiateAdServiceWithSetReceiverFrameSequenceNumber(0));

        assert_eq!(frame_operation_procedure.state, State::Initial);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(1, RejectResponseToDirective), directive(2, RejectResponseToDirective)]));
    }

    #[test]
    fn terminates_ad_service() {
        frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        recorders.directive(&mut frame_operation_procedure, 1, DirectiveType::TerminateAdService);

        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(1, AcceptResponseToDirective), directive(1, PositiveConfirmResponseToDirective)]));

        recorders.initiate(&mut frame_operation_procedure);
        recorders.request(&mut frame_operation_procedure, 2, ServiceType::SequenceControlledService);
        recorders.request(&mut frame_operation_procedure, 3, ServiceType::SequenceControlledService);
        recorders.higher_procedures.take();

        recorders.directive(&mut frame_operation_procedure, 4, DirectiveType::TerminateAdService);

        assert_eq!(frame_operation_procedure.state, State::Initial);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(4, AcceptResponseToDirective), transfer(2, NegativeConfirmResponseToRequestToTransferFrameDataUnit), transfer(3, RejectResponseToRequestToTransferFrameDataUnit), alert(ReasonCode::Terminate), directive(4, PositiveConfirmResponseToDirective)]));
    }

    #[test]
    fn sets_variables_by_directive() {
        frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        recorders.directive(&mut frame_operation_procedure, 1, DirectiveType::SetTransmitterFrameSequenceNumber(9));
        recorders.directive(&mut frame_operation_procedure, 2, DirectiveType::SetFopSlidingWindowWidth(7));
        recorders.directive(&mut frame_operation_procedure, 3, DirectiveType::SetTimerInitialValue(5));
        recorders.directive(&mut frame_operation_procedure, 4, DirectiveType::SetTransmissionLimit(6));
        recorders.directive(&mut frame_operation_procedure, 5, DirectiveType::SetTimeoutType(1));
        recorders.directive(&mut frame_operation_procedure, 6, DirectiveType::SetFopSlidingWindowWidth(0));
        recorders.directive(&mut frame_operation_procedure, 7, DirectiveType::SetTimeoutType(2));

        assert_eq!(frame_operation_procedure.transmitter_frame_sequence_number, 9);
        assert_eq!(frame_operation_procedure.expected_acknowledgement_frame_sequence_number, 9);
        assert_eq!(frame_operation_procedure.managed_parameters, FrameOperationProcedureManagedParameters {
            timer_initial_value: 5,
            transmission_limit: 6,
            fop_sliding_window_width: 7,
            timeout_type: TimeoutType::Suspend,
        });
        assert_eq!(recorders.higher_procedures.take(), recorded(&[
            directive(1, AcceptResponseToDirective),
            directive(1, PositiveConfirmResponseToDirective),
            directive(2, AcceptResponseToDirective),
            directive(2, PositiveConfirmResponseToDirective),
            directive(3, AcceptResponseToDirective),
            directive(3, PositiveConfirmResponseToDirective),
            directive(4, AcceptResponseToDirective),
            directive(4, PositiveConfirmResponseToDirective),
            directive(5, AcceptResponseToDirective),
            directive(5, PositiveConfirmResponseToDirective),
            directive(6, RejectResponseToDirective),
            directive(7, RejectResponseToDirective),
        ]));

        recorders.initiate(&mut frame_operation_procedure);
        recorders.directive(&mut frame_operation_procedure, 8, DirectiveType::SetTransmitterFrameSequenceNumber(1));

        assert_eq!(recorders.higher_procedures.take(), recorded(&[directive(8, RejectResponseToDirective)]));
    }

    #[test]
    fn transfers_type_bd_frames() {
        frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        recorders.request(&mut frame_operation_procedure, 1, ServiceType::ExpeditedService);

        assert_eq!(frame_operation_procedure.bd_out_flag, OutFlag::NotReady);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(1, AcceptResponseToRequestToTransferFrameDataUnit)]));
        assert_eq!(recorders.lower_procedures.take(), recorded(&[type_bd_frame(1)]));

        recorders.request(&mut frame_operation_procedure, 2, ServiceType::ExpeditedService);

        assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(2, RejectResponseToRequestToTransferFrameDataUnit)]));

        recorders.response(&mut frame_operation_procedure, ResponseType::BdAccept);

        assert_eq!(frame_operation_procedure.bd_out_flag, OutFlag::Ready);
        assert_eq!(recorders.higher_procedures.take(), recorded(&[transfer(1, AcceptResponseToRequestToTransferFrameDataUnit)]));
    }

    #[test]
    fn alerts_on_lower_procedures_rejection() {
        for response_type in [ResponseType::AdReject, ResponseType::BcReject, ResponseType::BdReject] {
            frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
            let mut recorders = Recorders::new();

            recorders.initiate(&mut frame_operation_procedure);
            recorders.response(&mut frame_operation_procedure, response_type);

            assert_eq!(frame_operation_procedure.state, State::Initial);
            assert_eq!(recorders.higher_procedures.take(), recorded(&[alert(ReasonCode::LowerLayerInterface)]));
        }
    }

    #[test]
    fn rejects_frame_data_unit_too_long() {
        frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();
        let frame_data_unit = [0u8; 5];
        let request_to_transfer_frame_data_unit = RequestToTransferFrameDataUnit::new(1, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, &frame_data_unit, ServiceType::SequenceControlledService);

        recorders.initiate(&mut frame_operation_procedure);

        assert_eq!(recorders.operate(&mut frame_operation_procedure, &Event::RequestToTransferFrameDataUnit(request_to_transfer_frame_data_unit)), Err(FrameOperationProcedureError::FrameDataUnitTooLong));
        assert!(frame_operation_procedure.wait_queue.is_empty());
    }

    #[test]
    fn rejects_when_sent_queue_full() {
        frame_operation_procedure!(frame_operation_procedure, 8, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();

        recorders.initiate(&mut frame_operation_procedure);

        for request_identifier in 1..=4 {
            recorders.request(&mut frame_operation_procedure, request_identifier, ServiceType::SequenceControlledService);
            recorders.response(&mut frame_operation_procedure, ResponseType::AdAccept);
        }

        let frame_data_unit = [5u8];
        let request_to_transfer_frame_data_unit = RequestToTransferFrameDataUnit::new(5, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, &frame_data_unit, ServiceType::SequenceControlledService);

        assert_eq!(recorders.operate(&mut frame_operation_procedure, &Event::RequestToTransferFrameDataUnit(request_to_transfer_frame_data_unit)), Err(FrameOperationProcedureError::SentQueueFull));
        assert!(!frame_operation_procedure.wait_queue.is_empty());
    }

    #[test]
    fn transfers_type_ad_frames_through_every_event() {
        frame_operation_procedure!(frame_operation_procedure, 4, 3, TimeoutType::Alert);
        let mut recorders = Recorders::new();
        let frame_data_unit = [1u8];
        let directive_request = DirectiveRequest::new(0, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, DirectiveType::InitiateAdServiceWithoutCommunicationsLinkControlWordCheck);
        let request_to_transfer_frame_data_unit = RequestToTransferFrameDataUnit::new(1, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, &frame_data_unit, ServiceType::SequenceControlledService);
        let response = Response::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, ResponseType::AdAccept);
        let communications_link_control_word_report = CommunicationsLinkControlWordReport {
            lockout_flag: false,
            wait_flag: false,
            retransmit_flag: false,
            farm_b_counter: 0,
            report_value: 1,
        };

        assert_eq!(recorders.operate(&mut frame_operation_procedure, &Event::DirectiveRequest(directive_request)), Ok(()));
        assert_eq!(recorders.operate(&mut frame_operation_procedure, &Event::RequestToTransferFrameDataUnit(request_to_transfer_frame_data_unit)), Ok(()));
        assert_eq!(recorders.operate(&mut frame_operation_procedure, &Event::TimerExpired), Ok(()));
        assert_eq!(recorders.operate(&mut frame_operation_procedure, &Event::Response(response)), Ok(()));
        assert_eq!(recorders.operate(&mut frame_operation_procedure, &Event::CommunicationsLinkControlWordArrived(communications_link_control_word_report)), Ok(()));
        assert_eq!(recorders.operate(&mut frame_operation_procedure, &Event::InvalidCommunicationsLinkControlWordArrived), Ok(()));
        assert_eq!(recorders.higher_procedures.take(), recorded(&[
            directive(0, AcceptResponseToDirective),
            directive(0, PositiveConfirmResponseToDirective),
            transfer(1, AcceptResponseToRequestToTransferFrameDataUnit),
            transfer(1, PositiveConfirmResponseToRequestToTransferFrameDataUnit),
            alert(ReasonCode::CommunicationsLinkControlWord),
        ]));
        assert_eq!(recorders.lower_procedures.take(), recorded(&[type_ad_frame(0, 1), abort_request(), type_ad_frame(0, 1)]));
    }
}
