pub mod managed_parameters;
pub mod frame_operation_procedure;
pub mod frame_acceptance_and_reporting_mechanism;

/// CCSDS 232.1-B-2 - 5.1.9 Timer_Initial_Value (T1_Initial)
pub trait Timer {
    fn start(&mut self, timer_initial_value: u32);

    fn cancel(&mut self);
}

#[cfg(test)]
pub(crate) mod test {
    use crate::function::Timer;
    use crate::function::frame_acceptance_and_reporting_mechanism::frame_acceptance_and_reporting_mechanism::FrameAcceptanceAndReportingMechanism;
    use crate::function::frame_operation_procedure::Event;
    use crate::function::frame_operation_procedure::FrameOperationProcedureError;
    use crate::function::frame_operation_procedure::HigherProceduresNotification;
    use crate::function::frame_operation_procedure::LowerProceduresRequest;
    use crate::function::frame_operation_procedure::Output;
    use crate::function::frame_operation_procedure::State;
    use crate::function::frame_operation_procedure::frame_operation_procedure::FrameOperationProcedure;
    use crate::function::frame_operation_procedure::sent_queue::SentQueue;
    use crate::function::frame_operation_procedure::sent_queue::SentQueueEntry;
    use crate::function::frame_operation_procedure::wait_queue::WaitQueue;
    use crate::function::managed_parameters::FrameAcceptanceAndReportingMechanismManagedParameters;
    use crate::function::managed_parameters::FrameOperationProcedureManagedParameters;
    use crate::function::managed_parameters::TimeoutType;
    use crate::function::managed_parameters::TypeAdFrameRetransmission;
    use crate::service::BypassFlag;
    use crate::service::CommunicationsOperationProcedureParameters;
    use crate::service::ControlCommand;
    use crate::service::ControlCommandFlag;
    use crate::service::ServiceType;
    use crate::service::TransferFrameDataField;
    use crate::service::asynchronous_notification::AsynchronousNotification;
    use crate::service::asynchronous_notification::ReasonCode;
    use crate::service::asynchronous_notification;
    use crate::service::directive_notification::DirectiveNotification;
    use crate::service::directive_notification::NotificationType::AcceptResponseToDirective;
    use crate::service::directive_notification::NotificationType::PositiveConfirmResponseToDirective;
    use crate::service::directive_notification;
    use crate::service::directive_request::DirectiveRequest;
    use crate::service::directive_request::DirectiveType;
    use crate::service::frame_data_unit_arrived_indication::FrameDataUnitArrivedIndication;
    use crate::service::request_to_transfer_frame_data_unit::RequestToTransferFrameDataUnit;
    use crate::service::response::Response;
    use crate::service::response::ResponseType;
    use crate::service::transfer_notification::NotificationType::AcceptResponseToRequestToTransferFrameDataUnit;
    use crate::service::transfer_notification::NotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit;
    use crate::service::transfer_notification::TransferNotification;
    use crate::service::transfer_notification;
    use crate::service::valid_frame_arrived_indication::ValidFrameArrivedIndication;

    pub const GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER: u8 = 7;

    const RECORDER_CAPACITY: usize = 32;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct TestParameters;

    impl CommunicationsOperationProcedureParameters for TestParameters {
        type GlobalVirtualChannelIdentifier = u8;
        type RequestIdentifier = u8;
    }

    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
    pub struct TestTimer {
        pub running: bool,
        pub timer_initial_value: u32,
        pub starts: u32,
        pub cancels: u32,
    }

    impl Timer for TestTimer {
        fn start(&mut self, timer_initial_value: u32) {
            self.running = true;
            self.timer_initial_value = timer_initial_value;
            self.starts += 1;
        }

        fn cancel(&mut self) {
            self.running = false;
            self.cancels += 1;
        }
    }

    pub struct HigherProceduresRecorder {
        pub notifications: [Option<HigherProceduresNotification<TestParameters>>; RECORDER_CAPACITY],
        pub length: usize,
    }

    impl HigherProceduresRecorder {
        pub(crate) fn new() -> Self {
            Self {
                notifications: [None; RECORDER_CAPACITY],
                length: 0,
            }
        }

        /// Returns the recorded notifications and clears the recorder.
        pub fn take(&mut self) -> [Option<HigherProceduresNotification<TestParameters>>; RECORDER_CAPACITY] {
            let notifications = self.notifications;

            self.notifications = [None; RECORDER_CAPACITY];
            self.length = 0;

            notifications
        }
    }

    impl HigherProceduresRecorder {
        pub fn record(&mut self, notification: &HigherProceduresNotification<TestParameters>) {
            if let Some(slot) = self.notifications.get_mut(self.length) {
                *slot = Some(*notification);
                self.length += 1;
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum LowerProceduresRecord {
        TransmitRequestForFrame {
            bypass_flag: BypassFlag,
            control_command_flag: ControlCommandFlag,
            frame_sequence_number: u8,
            control_command: Option<ControlCommand>,
            first_octet: Option<u8>,
        },
        AbortRequest,
    }

    pub struct LowerProceduresRecorder {
        pub records: [Option<LowerProceduresRecord>; RECORDER_CAPACITY],
        pub length: usize,
    }

    impl LowerProceduresRecorder {
        pub(crate) fn new() -> Self {
            Self {
                records: [None; RECORDER_CAPACITY],
                length: 0,
            }
        }

        /// Returns the recorded requests and clears the recorder.
        pub fn take(&mut self) -> [Option<LowerProceduresRecord>; RECORDER_CAPACITY] {
            let records = self.records;

            self.records = [None; RECORDER_CAPACITY];
            self.length = 0;

            records
        }
    }

    impl LowerProceduresRecorder {
        pub fn record(&mut self, request: &LowerProceduresRequest<'_, TestParameters>) {
            let record = match request {
                LowerProceduresRequest::TransmitRequestForFrame(transmit_request_for_frame) => {
                    let (control_command, first_octet) = match transmit_request_for_frame.transfer_frame_data_field {
                        TransferFrameDataField::FrameDataUnit(frame_data_unit) => (None, frame_data_unit.first().copied()),
                        TransferFrameDataField::ControlCommand(control_command) => (Some(control_command), None),
                    };

                    LowerProceduresRecord::TransmitRequestForFrame {
                        bypass_flag: transmit_request_for_frame.bypass_flag,
                        control_command_flag: transmit_request_for_frame.control_command_flag,
                        frame_sequence_number: transmit_request_for_frame.frame_sequence_number,
                        control_command,
                        first_octet,
                    }
                },
                LowerProceduresRequest::AbortRequest(_) => LowerProceduresRecord::AbortRequest,
            };

            if let Some(slot) = self.records.get_mut(self.length) {
                *slot = Some(record);
                self.length += 1;
            }
        }
    }

    /// Passes an event to FOP-1 and each resulting output to the Higher and Lower Procedures.
    pub fn operate<Higher, Lower>(frame_operation_procedure: &mut FrameOperationProcedure<'_, '_, TestParameters, TestTimer>, event: &Event<'_, TestParameters>, mut higher_procedures: Higher, mut lower_procedures: Lower) -> Result<(), FrameOperationProcedureError>
    where
        Higher: FnMut(&HigherProceduresNotification<TestParameters>),
        Lower: FnMut(&LowerProceduresRequest<'_, TestParameters>),
    {
        let type_bd_frame = match frame_operation_procedure.operate(event) {
            Ok(type_bd_frame) => type_bd_frame,
            Err(frame_operation_procedure_error) => return Err(frame_operation_procedure_error),
        };

        loop {
            match frame_operation_procedure.output() {
                Ok(Some(Output::HigherProceduresNotification(notification))) => higher_procedures(&notification),
                Ok(Some(Output::LowerProceduresRequest(request))) => lower_procedures(&request),
                Ok(None) => break,
                Err(frame_operation_procedure_error) => return Err(frame_operation_procedure_error),
            }
        }

        if let Some(type_bd_frame) = type_bd_frame {
            lower_procedures(&type_bd_frame);
        }

        Ok(())
    }

    pub fn directive(request_identifier: u8, notification_type: directive_notification::NotificationType) -> Option<HigherProceduresNotification<TestParameters>> {
        Some(HigherProceduresNotification::DirectiveNotification(DirectiveNotification::new(request_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, notification_type)))
    }

    pub fn transfer(request_identifier: u8, notification_type: transfer_notification::NotificationType) -> Option<HigherProceduresNotification<TestParameters>> {
        Some(HigherProceduresNotification::TransferNotification(TransferNotification::new(request_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, notification_type)))
    }

    pub fn alert(reason_code: ReasonCode) -> Option<HigherProceduresNotification<TestParameters>> {
        Some(HigherProceduresNotification::AsynchronousNotification(AsynchronousNotification::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, asynchronous_notification::NotificationType::Alert(reason_code))))
    }

    pub fn suspend() -> Option<HigherProceduresNotification<TestParameters>> {
        Some(HigherProceduresNotification::AsynchronousNotification(AsynchronousNotification::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, asynchronous_notification::NotificationType::Suspend)))
    }

    pub fn type_ad_frame(frame_sequence_number: u8, first_octet: u8) -> Option<LowerProceduresRecord> {
        Some(LowerProceduresRecord::TransmitRequestForFrame {
            bypass_flag: BypassFlag::TypeA,
            control_command_flag: ControlCommandFlag::TypeD,
            frame_sequence_number,
            control_command: None,
            first_octet: Some(first_octet),
        })
    }

    pub fn type_bc_frame(control_command: ControlCommand) -> Option<LowerProceduresRecord> {
        Some(LowerProceduresRecord::TransmitRequestForFrame {
            bypass_flag: BypassFlag::TypeB,
            control_command_flag: ControlCommandFlag::TypeC,
            frame_sequence_number: 0,
            control_command: Some(control_command),
            first_octet: None,
        })
    }

    pub fn type_bd_frame(first_octet: u8) -> Option<LowerProceduresRecord> {
        Some(LowerProceduresRecord::TransmitRequestForFrame {
            bypass_flag: BypassFlag::TypeB,
            control_command_flag: ControlCommandFlag::TypeD,
            frame_sequence_number: 0,
            control_command: None,
            first_octet: Some(first_octet),
        })
    }

    pub fn abort_request() -> Option<LowerProceduresRecord> {
        Some(LowerProceduresRecord::AbortRequest)
    }

    /// Pads `prefix` with `None` to the recorder capacity.
    pub fn recorded<T: Copy>(prefix: &[Option<T>]) -> [Option<T>; RECORDER_CAPACITY] {
        let mut records = [None; RECORDER_CAPACITY];

        for (index, record) in prefix.iter().enumerate() {
            if let Some(slot) = records.get_mut(index) {
                *slot = *record;
            }
        }

        records
    }

    struct LoopbackFrame {
        bypass_flag: BypassFlag,
        control_command_flag: ControlCommandFlag,
        frame_sequence_number: u8,
        control_command: Option<ControlCommand>,
        frame_data_unit: [u8; LOOPBACK_FRAME_DATA_UNIT_CAPACITY],
        frame_data_unit_length: usize,
    }

    const LOOPBACK_FRAME_DATA_UNIT_CAPACITY: usize = 8;

    /// Holds the most recent frame transmitted by FOP-1.
    #[derive(Default)]
    struct Loopback {
        frame: Option<LoopbackFrame>,
    }

    impl Loopback {
        fn valid_frame_arrived_indication(&self) -> Option<ValidFrameArrivedIndication<'_, TestParameters>> {
            let frame = match &self.frame {
                Some(frame) => frame,
                None => return None,
            };

            let transfer_frame_data_field = match frame.control_command {
                Some(control_command) => TransferFrameDataField::ControlCommand(control_command),
                None => TransferFrameDataField::FrameDataUnit(frame.frame_data_unit.get(..frame.frame_data_unit_length).unwrap_or_default()),
            };

            Some(ValidFrameArrivedIndication::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, frame.bypass_flag, frame.control_command_flag, frame.frame_sequence_number, transfer_frame_data_field))
        }
    }

    impl Loopback {
        fn transmit(&mut self, request: &LowerProceduresRequest<'_, TestParameters>) {
            if let LowerProceduresRequest::TransmitRequestForFrame(transmit_request_for_frame) = request {
                let mut frame = LoopbackFrame {
                    bypass_flag: transmit_request_for_frame.bypass_flag,
                    control_command_flag: transmit_request_for_frame.control_command_flag,
                    frame_sequence_number: transmit_request_for_frame.frame_sequence_number,
                    control_command: None,
                    frame_data_unit: [0; LOOPBACK_FRAME_DATA_UNIT_CAPACITY],
                    frame_data_unit_length: 0,
                };

                match transmit_request_for_frame.transfer_frame_data_field {
                    TransferFrameDataField::ControlCommand(control_command) => frame.control_command = Some(control_command),
                    TransferFrameDataField::FrameDataUnit(frame_data_unit) => {
                        if let Some(buffer) = frame.frame_data_unit.get_mut(..frame_data_unit.len()) {
                            buffer.copy_from_slice(frame_data_unit);
                            frame.frame_data_unit_length = frame_data_unit.len();
                        }
                    },
                }

                self.frame = Some(frame);
            }
        }
    }

    /// Records the frame data units FARM-1 delivers.
    #[derive(Default)]
    struct RecordingUser {
        frame_data_unit: [u8; LOOPBACK_FRAME_DATA_UNIT_CAPACITY],
        frame_data_unit_length: usize,
    }

    impl RecordingUser {
        fn frame_data_unit(&self) -> &[u8] {
            self.frame_data_unit.get(..self.frame_data_unit_length).unwrap_or_default()
        }
    }

    impl RecordingUser {
        fn record(&mut self, frame_data_unit_arrived_indication: &FrameDataUnitArrivedIndication<'_, TestParameters>) {
            let frame_data_unit = frame_data_unit_arrived_indication.frame_data_unit;

            if let Some(buffer) = self.frame_data_unit.get_mut(..frame_data_unit.len()) {
                buffer.copy_from_slice(frame_data_unit);
                self.frame_data_unit_length = frame_data_unit.len();
            }
        }
    }

    struct EndToEnd<'q, 'b> {
        frame_operation_procedure: FrameOperationProcedure<'q, 'b, TestParameters, TestTimer>,
        frame_acceptance_and_reporting_mechanism: FrameAcceptanceAndReportingMechanism<TestParameters>,
        higher_procedures: HigherProceduresRecorder,
        loopback: Loopback,
        user: RecordingUser,
    }

    impl EndToEnd<'_, '_> {
        fn directive(&mut self, request_identifier: u8, directive_type: DirectiveType) {
            let directive_request = DirectiveRequest::new(request_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, directive_type);

            self.operate(&Event::DirectiveRequest(directive_request));
        }

        fn request(&mut self, request_identifier: u8, frame_data_unit: &[u8], service_type: ServiceType) {
            let request_to_transfer_frame_data_unit = RequestToTransferFrameDataUnit::new(request_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, frame_data_unit, service_type);

            self.operate(&Event::RequestToTransferFrameDataUnit(request_to_transfer_frame_data_unit));
        }

        /// Passes the transmitted frame to FARM-1 and the Lower Procedures response to FOP-1.
        fn deliver(&mut self, response_type: ResponseType) {
            let valid_frame_arrived_indication = match self.loopback.valid_frame_arrived_indication() {
                Some(valid_frame_arrived_indication) => valid_frame_arrived_indication,
                None => panic!("no frame"),
            };

            if let Some(frame_data_unit_arrived_indication) = self.frame_acceptance_and_reporting_mechanism.accept(&valid_frame_arrived_indication, true) {
                self.user.record(&frame_data_unit_arrived_indication);
            }

            let response = Response::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, response_type);

            self.operate(&Event::Response(response));
        }

        /// Passes the FARM-1 report to FOP-1.
        fn report(&mut self) {
            let communications_link_control_word_report = self.frame_acceptance_and_reporting_mechanism.report();

            self.operate(&Event::CommunicationsLinkControlWordArrived(communications_link_control_word_report));
        }

        fn operate(&mut self, event: &Event<'_, TestParameters>) {
            let loopback = &mut self.loopback;
            let higher_procedures = &mut self.higher_procedures;

            assert_eq!(operate(&mut self.frame_operation_procedure, event, |notification| higher_procedures.record(notification), |request| loopback.transmit(request)), Ok(()));
        }
    }

    #[test]
    fn transfers_frame_data_units_through_loopback() {
        let mut wait_queue_buffer = [0u8; LOOPBACK_FRAME_DATA_UNIT_CAPACITY];
        let mut sent_queue_buffers = [[0u8; LOOPBACK_FRAME_DATA_UNIT_CAPACITY]; 2];
        let mut sent_queue_entries = sent_queue_buffers.each_mut().map(|buffer| SentQueueEntry::new(buffer));
        let frame_operation_procedure_managed_parameters = FrameOperationProcedureManagedParameters {
            timer_initial_value: 100,
            transmission_limit: 3,
            fop_sliding_window_width: 2,
            timeout_type: TimeoutType::Alert,
        };

        let frame_acceptance_and_reporting_mechanism_managed_parameters = FrameAcceptanceAndReportingMechanismManagedParameters {
            type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed,
            farm_sliding_window_width: 4,
            farm_positive_window_width: 2,
            farm_negative_window_width: 2,
            communications_link_control_word_reporting_period: 1_000_000,
        };

        let frame_operation_procedure = match FrameOperationProcedure::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, frame_operation_procedure_managed_parameters, TestTimer::default(), WaitQueue::new(&mut wait_queue_buffer), SentQueue::new(&mut sent_queue_entries)) {
            Ok(frame_operation_procedure) => frame_operation_procedure,
            Err(error) => panic!("{error:?}"),
        };

        let frame_acceptance_and_reporting_mechanism = match FrameAcceptanceAndReportingMechanism::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, frame_acceptance_and_reporting_mechanism_managed_parameters) {
            Ok(frame_acceptance_and_reporting_mechanism) => frame_acceptance_and_reporting_mechanism,
            Err(error) => panic!("{error:?}"),
        };

        let mut end_to_end = EndToEnd {
            frame_operation_procedure,
            frame_acceptance_and_reporting_mechanism,
            higher_procedures: HigherProceduresRecorder::new(),
            loopback: Loopback::default(),
            user: RecordingUser::default(),
        };

        end_to_end.frame_acceptance_and_reporting_mechanism.receiver_frame_sequence_number = 40;
        end_to_end.directive(1, DirectiveType::InitiateAdServiceWithSetReceiverFrameSequenceNumber(10));
        end_to_end.deliver(ResponseType::BcAccept);

        assert_eq!(end_to_end.frame_acceptance_and_reporting_mechanism.receiver_frame_sequence_number, 10);

        end_to_end.report();

        assert_eq!(end_to_end.frame_operation_procedure.state, State::Active);
        assert_eq!(end_to_end.higher_procedures.take(), recorded(&[directive(1, AcceptResponseToDirective), directive(1, PositiveConfirmResponseToDirective)]));

        end_to_end.request(2, b"COP-1", ServiceType::SequenceControlledService);
        end_to_end.deliver(ResponseType::AdAccept);

        assert_eq!(end_to_end.user.frame_data_unit(), b"COP-1");
        assert_eq!(end_to_end.frame_acceptance_and_reporting_mechanism.receiver_frame_sequence_number, 11);

        end_to_end.report();

        assert_eq!(end_to_end.higher_procedures.take(), recorded(&[transfer(2, AcceptResponseToRequestToTransferFrameDataUnit), transfer(2, PositiveConfirmResponseToRequestToTransferFrameDataUnit)]));
        assert!(end_to_end.frame_operation_procedure.sent_queue.is_empty());

        end_to_end.request(3, b"BD", ServiceType::ExpeditedService);
        end_to_end.deliver(ResponseType::BdAccept);

        assert_eq!(end_to_end.user.frame_data_unit(), b"BD");
        assert_eq!(end_to_end.frame_acceptance_and_reporting_mechanism.report().farm_b_counter, 2);
        assert_eq!(end_to_end.higher_procedures.take(), recorded(&[transfer(3, AcceptResponseToRequestToTransferFrameDataUnit), transfer(3, AcceptResponseToRequestToTransferFrameDataUnit)]));
    }
}
