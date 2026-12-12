use core::time::Duration;

use ccsds_io_rs::sender::Sender;

use crate::function::ClientServiceData;
use crate::function::EngineIndication;
use crate::function::IndicationOutbox;
use crate::function::ProcedureError;
use crate::function::RandomNumberGenerator;
use crate::function::acknowledge_cancellation_procedure::acknowledge_cancellation_procedure::AcknowledgeCancellationProcedure;
use crate::function::cancellation_request_procedure::cancellation_request_procedure::CancellationRequestProcedure;
use crate::function::data_segment_reception_procedure::data_segment_reception_procedure::DataSegmentReception;
use crate::function::data_segment_reception_procedure::data_segment_reception_procedure::DataSegmentReceptionProcedure;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::handle_miscolored_segment_procedure::handle_miscolored_segment_procedure::HandleMiscoloredSegmentProcedure;
use crate::function::is_reception_session_complete;
use crate::function::licklider_transmission_protocol_authentication::AuthenticationCryptography;
use crate::function::licklider_transmission_protocol_authentication::AuthenticationStatus;
use crate::function::licklider_transmission_protocol_authentication::licklider_transmission_protocol_authentication::LickliderTransmissionProtocolAuthentication;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::resume_timers_procedure::resume_timers_procedure::ResumeTimersProcedure;
use crate::function::retransmit_cancellation_segment_procedure::retransmit_cancellation_segment_procedure::RetransmitCancellationSegmentProcedure;
use crate::function::retransmit_checkpoint_procedure::retransmit_checkpoint_procedure::RetransmitCheckpointProcedure;
use crate::function::retransmit_data_procedure::retransmit_data_procedure::RetransmitDataProcedure;
use crate::function::retransmit_report_segment_procedure::retransmit_report_segment_procedure::RetransmitReportSegmentProcedure;
use crate::function::send_reception_report_procedure::send_reception_report_procedure::SendReceptionReportProcedure;
use crate::function::signify_green_part_segment_arrival_procedure::signify_green_part_segment_arrival_procedure::SignifyGreenPartSegmentArrivalProcedure;
use crate::function::signify_red_part_reception_procedure::signify_red_part_reception_procedure::SignifyRedPartReceptionProcedure;
use crate::function::signify_transmission_completion_procedure::signify_transmission_completion_procedure::SignifyTransmissionCompletionProcedure;
use crate::function::service_data_aggregation::AggregationBuffer;
use crate::function::service_data_aggregation::CLIENT_SERVICE_IDENTIFIER_SERVICE_DATA_AGGREGATION;
use crate::function::service_data_aggregation::ClientDataUnitLength;
use crate::function::service_data_aggregation::ServiceAccessPoint;
use crate::function::service_data_aggregation::service_data_aggregation::ServiceDataAggregation;
use crate::function::start_cancel_timer_procedure::start_cancel_timer_procedure::StartCancelTimerProcedure;
use crate::function::start_checkpoint_timer_procedure::start_checkpoint_timer_procedure::StartCheckpointTimerProcedure;
use crate::function::start_report_segment_timer_procedure::start_report_segment_timer_procedure::StartReportSegmentTimerProcedure;
use crate::function::start_transmission_procedure::DequeuedSegment;
use crate::function::start_transmission_procedure::start_transmission_procedure::StartTransmissionProcedure;
use crate::function::stop_cancel_timer_procedure::stop_cancel_timer_procedure::StopCancelTimerProcedure;
use crate::function::stop_report_segment_timer_procedure::stop_report_segment_timer_procedure::StopReportSegmentTimerProcedure;
use crate::function::stop_transmission_procedure::stop_transmission_procedure::StopTransmissionProcedure;
use crate::function::suspend_timers_procedure::suspend_timers_procedure::SuspendTimersProcedure;
use crate::function::transmission_request_procedure::transmission_request_procedure::TransmissionRequestProcedure;
use crate::protocol_data_unit::segment::data_segment::data_segment::DataSegment;
use crate::protocol_data_unit::segment::report_segment::report_segment::ReportSegment;
use crate::protocol_data_unit::segment::segment::Segment;
use crate::protocol_data_unit::segment::segment::SegmentContent;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
use crate::service::engine::Clock;
use crate::service::engine::EngineError;
use crate::service::licklider_transmission_protocol_service::cancel_reception_request::CancelReceptionRequest;
use crate::service::licklider_transmission_protocol_service::cancel_transmission_request::CancelTransmissionRequest;
use crate::service::licklider_transmission_protocol_service::green_part_segment_arrival_indication::GreenPartSegmentArrivalIndication;
use crate::service::licklider_transmission_protocol_service::initial_transmission_completion_indication::InitialTransmissionCompletionIndication;
use crate::service::licklider_transmission_protocol_service::reception_session_cancellation_indication::ReceptionSessionCancellationIndication;
use crate::service::licklider_transmission_protocol_service::reception_session_start_indication::ReceptionSessionStartIndication;
use crate::service::licklider_transmission_protocol_service::red_part_reception_indication::RedPartReceptionIndication;
use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;
use crate::service::licklider_transmission_protocol_service::transmission_session_cancellation_indication::TransmissionSessionCancellationIndication;
use crate::service::licklider_transmission_protocol_service::transmission_session_completion_indication::TransmissionSessionCompletionIndication;
use crate::service::licklider_transmission_protocol_service::transmission_session_start_indication::TransmissionSessionStartIndication;
use crate::service::service_data_aggregation_service::service_data_aggregation_indication::ServiceDataAggregationIndication;
use crate::service::service_data_aggregation_service::service_data_aggregation_transmission_request::ServiceDataAggregationTransmissionRequest;
use crate::service::underlying_communication_protocol_service::SegmentIndication;
use crate::service::underlying_communication_protocol_service::SegmentRequest;

/// RFC 5326 - 6 Internal Procedures
pub struct Engine<'s, Mib: ManagementInformationBase, EngineClock, Random, Cryptography, DataUnitLength, LowerLayer, User> {
    pub management_information_base: Mib,
    pub clock: EngineClock,
    pub random_number_generator: Random,
    pub cryptography: Cryptography,
    pub client_data_unit_length: DataUnitLength,
    pub engine_state: EngineState<'s, Mib::Address>,
    pub outbox: IndicationOutbox<'s>,
    pub client_service_identifiers: &'s [u64],
    pub lower_layer: LowerLayer,
    pub user: User,
    pub transmission_buffer: &'s mut [u8],
    pub authentication_buffer: &'s mut [u8],
    pub aggregation_buffers: &'s mut [AggregationBuffer<'s>],
    pub service_data_aggregation: ServiceDataAggregation,
    pub licklider_transmission_protocol_authentication: LickliderTransmissionProtocolAuthentication,
    pub transmission_request_procedure: TransmissionRequestProcedure,
    pub cancellation_request_procedure: CancellationRequestProcedure,
    pub start_transmission_procedure: StartTransmissionProcedure,
    pub stop_transmission_procedure: StopTransmissionProcedure,
    pub start_checkpoint_timer_procedure: StartCheckpointTimerProcedure,
    pub start_report_segment_timer_procedure: StartReportSegmentTimerProcedure,
    pub start_cancel_timer_procedure: StartCancelTimerProcedure,
    pub suspend_timers_procedure: SuspendTimersProcedure,
    pub resume_timers_procedure: ResumeTimersProcedure,
    pub retransmit_checkpoint_procedure: RetransmitCheckpointProcedure,
    pub retransmit_report_segment_procedure: RetransmitReportSegmentProcedure,
    pub retransmit_cancellation_segment_procedure: RetransmitCancellationSegmentProcedure,
    pub data_segment_reception_procedure: DataSegmentReceptionProcedure,
    pub signify_red_part_reception_procedure: SignifyRedPartReceptionProcedure,
    pub signify_green_part_segment_arrival_procedure: SignifyGreenPartSegmentArrivalProcedure,
    pub send_reception_report_procedure: SendReceptionReportProcedure,
    pub signify_transmission_completion_procedure: SignifyTransmissionCompletionProcedure,
    pub retransmit_data_procedure: RetransmitDataProcedure,
    pub stop_report_segment_timer_procedure: StopReportSegmentTimerProcedure,
    pub acknowledge_cancellation_procedure: AcknowledgeCancellationProcedure,
    pub stop_cancel_timer_procedure: StopCancelTimerProcedure,
    pub handle_miscolored_segment_procedure: HandleMiscoloredSegmentProcedure,
}

impl<'s, Mib: ManagementInformationBase, EngineClock, Random, Cryptography, DataUnitLength, LowerLayer, User> Engine<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength, LowerLayer, User> {
    /// RFC 5326 - 6 Internal Procedures
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        management_information_base: Mib,
        clock: EngineClock,
        random_number_generator: Random,
        cryptography: Cryptography,
        client_data_unit_length: DataUnitLength,
        engine_state: EngineState<'s, Mib::Address>,
        outbox: IndicationOutbox<'s>,
        client_service_identifiers: &'s [u64],
        lower_layer: LowerLayer,
        user: User,
        transmission_buffer: &'s mut [u8],
        authentication_buffer: &'s mut [u8],
        aggregation_buffers: &'s mut [AggregationBuffer<'s>],
    ) -> Self {
        Self {
            management_information_base,
            clock,
            random_number_generator,
            cryptography,
            client_data_unit_length,
            engine_state,
            outbox,
            client_service_identifiers,
            lower_layer,
            user,
            transmission_buffer,
            authentication_buffer,
            aggregation_buffers,
            service_data_aggregation: ServiceDataAggregation::new(),
            licklider_transmission_protocol_authentication: LickliderTransmissionProtocolAuthentication::new(),
            transmission_request_procedure: TransmissionRequestProcedure::new(),
            cancellation_request_procedure: CancellationRequestProcedure::new(),
            start_transmission_procedure: StartTransmissionProcedure::new(),
            stop_transmission_procedure: StopTransmissionProcedure::new(),
            start_checkpoint_timer_procedure: StartCheckpointTimerProcedure::new(),
            start_report_segment_timer_procedure: StartReportSegmentTimerProcedure::new(),
            start_cancel_timer_procedure: StartCancelTimerProcedure::new(),
            suspend_timers_procedure: SuspendTimersProcedure::new(),
            resume_timers_procedure: ResumeTimersProcedure::new(),
            retransmit_checkpoint_procedure: RetransmitCheckpointProcedure::new(),
            retransmit_report_segment_procedure: RetransmitReportSegmentProcedure::new(),
            retransmit_cancellation_segment_procedure: RetransmitCancellationSegmentProcedure::new(),
            data_segment_reception_procedure: DataSegmentReceptionProcedure::new(),
            signify_red_part_reception_procedure: SignifyRedPartReceptionProcedure::new(),
            signify_green_part_segment_arrival_procedure: SignifyGreenPartSegmentArrivalProcedure::new(),
            send_reception_report_procedure: SendReceptionReportProcedure::new(),
            signify_transmission_completion_procedure: SignifyTransmissionCompletionProcedure::new(),
            retransmit_data_procedure: RetransmitDataProcedure::new(),
            stop_report_segment_timer_procedure: StopReportSegmentTimerProcedure::new(),
            acknowledge_cancellation_procedure: AcknowledgeCancellationProcedure::new(),
            stop_cancel_timer_procedure: StopCancelTimerProcedure::new(),
            handle_miscolored_segment_procedure: HandleMiscoloredSegmentProcedure::new(),
        }
    }
}

impl<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength, LowerLayer, User, UserError, LowerLayerError, CryptographyError> Engine<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength, LowerLayer, User>
where
    Mib: ManagementInformationBase,
    EngineClock: Clock,
    Random: RandomNumberGenerator,
    Cryptography: AuthenticationCryptography<Error = CryptographyError>,
    DataUnitLength: ClientDataUnitLength,
    LowerLayer: for<'p> Sender<SegmentRequest<'p, Mib::Address>, Error = LowerLayerError>,
    User: Sender<TransmissionSessionStartIndication, Error = UserError>
        + Sender<ReceptionSessionStartIndication, Error = UserError>
        + for<'p> Sender<GreenPartSegmentArrivalIndication<'p>, Error = UserError>
        + for<'p> Sender<RedPartReceptionIndication<'p>, Error = UserError>
        + Sender<InitialTransmissionCompletionIndication, Error = UserError>
        + Sender<TransmissionSessionCompletionIndication, Error = UserError>
        + Sender<TransmissionSessionCancellationIndication, Error = UserError>
        + Sender<ReceptionSessionCancellationIndication, Error = UserError>
        + for<'p> Sender<ServiceDataAggregationIndication<RedPartReceptionIndication<'p>>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<InitialTransmissionCompletionIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<TransmissionSessionCompletionIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<TransmissionSessionCancellationIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<ReceptionSessionCancellationIndication>, Error = UserError>,
{
    /// RFC 5326 - 4.1 Transmission Request
    pub async fn transmission_request(&mut self, transmission_request: &TransmissionRequest<'_>) -> Result<(), EngineError<UserError, LowerLayerError, CryptographyError>> {
        let result = match self.transmission_request_procedure.request(&self.management_information_base, &mut self.random_number_generator, &mut self.engine_state, transmission_request, &mut self.outbox) {
            Ok(_) => Ok(()),
            Err(procedure_error) => Err(procedure_error),
        };

        self.conclude(result, None).await
    }

    /// CCSDS 734.1-B-1 - 7.2.3.4.1 Transmission Initiation
    pub async fn service_data_aggregation_transmission_request(&mut self, service_data_aggregation_transmission_request: &ServiceDataAggregationTransmissionRequest<'_>) -> Result<(), EngineError<UserError, LowerLayerError, CryptographyError>> {
        let now = self.clock.now();
        let result = match self.service_data_aggregation.retain(&self.management_information_base, self.aggregation_buffers, service_data_aggregation_transmission_request, now) {
            Ok(Some(aggregation_buffer_index)) => self.submit_aggregated_service_data_unit(aggregation_buffer_index),
            Ok(None) => Ok(()),
            Err(service_data_aggregation_error) => return Err(EngineError::ServiceDataAggregationError(service_data_aggregation_error)),
        };

        self.conclude(result, None).await
    }

    /// RFC 5326 - 4.2 Cancellation Request
    pub async fn cancel_transmission(&mut self, cancel_transmission_request: &CancelTransmissionRequest) -> Result<(), EngineError<UserError, LowerLayerError, CryptographyError>> {
        let result = self.cancellation_request_procedure.cancel_transmission(&self.management_information_base, &mut self.engine_state, cancel_transmission_request);

        self.conclude(result, None).await
    }

    /// RFC 5326 - 4.2 Cancellation Request
    pub async fn cancel_reception(&mut self, cancel_reception_request: &CancelReceptionRequest) -> Result<(), EngineError<UserError, LowerLayerError, CryptographyError>> {
        let result = self.cancellation_request_procedure.cancel_reception(&self.management_information_base, &mut self.engine_state, cancel_reception_request);

        self.conclude(result, None).await
    }

    /// RFC 5326 - 6.1 Start Transmission
    pub async fn start_transmission(&mut self, remote_engine_identifier: u64) -> Result<(), EngineError<UserError, LowerLayerError, CryptographyError>> {
        let result = self.start_transmission_procedure.start(&mut self.engine_state, remote_engine_identifier);

        self.conclude(result, None).await
    }

    /// RFC 5326 - 6.4 Stop Transmission
    pub async fn stop_transmission(&mut self, remote_engine_identifier: u64) -> Result<(), EngineError<UserError, LowerLayerError, CryptographyError>> {
        let result = self.stop_transmission_procedure.stop(&mut self.engine_state, remote_engine_identifier);

        self.conclude(result, None).await
    }

    /// RFC 5326 - 6.6 Resume Timers
    pub async fn start_reception(&mut self, remote_engine_identifier: u64) -> Result<(), EngineError<UserError, LowerLayerError, CryptographyError>> {
        let now = self.clock.now();
        let result = self.resume_timers_procedure.resume(&self.management_information_base, &mut self.engine_state, remote_engine_identifier, now);

        self.conclude(result, None).await
    }

    /// RFC 5326 - 6.5 Suspend Timers
    pub async fn stop_reception(&mut self, remote_engine_identifier: u64) -> Result<(), EngineError<UserError, LowerLayerError, CryptographyError>> {
        let now = self.clock.now();
        let result = self.suspend_timers_procedure.suspend(&self.management_information_base, &mut self.engine_state, remote_engine_identifier, now);

        self.conclude(result, None).await
    }

    /// RFC 5326 - 6 Internal Procedures
    pub async fn poll(&mut self) -> Result<(), EngineError<UserError, LowerLayerError, CryptographyError>> {
        let now = self.clock.now();
        let mut result = self.expire_timers(now);

        while result.is_ok()
            && let Some(aggregation_buffer_index) = self.service_data_aggregation.expire(&self.management_information_base, self.aggregation_buffers, now)
        {
            result = self.submit_aggregated_service_data_unit(aggregation_buffer_index);
        }

        self.conclude(result, None).await
    }

    /// RFC 5326 - 6 Internal Procedures
    pub async fn segment_indication(&mut self, segment_indication: &SegmentIndication<'_, Mib::Address>) -> Result<(), EngineError<UserError, LowerLayerError, CryptographyError>> {
        let (segment, segment_length) = match Segment::decode(segment_indication.segment) {
            Ok(decoded) => decoded,
            Err(_) => return Ok(()),
        };

        if segment.validate().is_err() {
            return Ok(());
        }

        let segment_type_code = segment.segment_header.segment_type_code;
        let session_identifier = segment.segment_header.session_identifier;
        let local_engine_identifier = self.management_information_base.local_engine_configuration_information().local_engine_identifier;
        let remote_engine_identifier = if session_identifier.session_originator == local_engine_identifier {
            self.engine_state
                .transmission_session_index(session_identifier.session_number)
                .and_then(|transmission_session_index| self.engine_state.transmission_sessions[transmission_session_index].state)
                .map(|state| state.destination_ltp_engine_identifier)
        } else {
            Some(session_identifier.session_originator)
        };
        let authentication_status = self.licklider_transmission_protocol_authentication.verify(&self.management_information_base, &mut self.cryptography, remote_engine_identifier, &segment, &segment_indication.segment[..segment_length]);

        match authentication_status {
            AuthenticationStatus::Rejected => return Ok(()),
            AuthenticationStatus::Unauthenticated => {
                let authentication_required = remote_engine_identifier
                    .and_then(|remote_engine_identifier| self.management_information_base.remote_engine_configuration_information(remote_engine_identifier))
                    .is_some_and(|remote_engine_configuration_information| remote_engine_configuration_information.require_authentication_on_incoming_sessions);
                let first_segment = segment_type_code.is_data_segment() && session_identifier.session_originator != local_engine_identifier && self.engine_state.reception_session_index(session_identifier).is_none();

                if authentication_required && first_segment {
                    return Ok(());
                }
            },
            AuthenticationStatus::Authenticated => {},
        }
        let underlying_communication_protocols_address = segment_indication.underlying_communication_protocols_address;
        let mut green_part_bytes = None;
        let result = match segment.segment_content {
            SegmentContent::DataSegment(data_segment) => {
                if segment_type_code.is_green_data() {
                    green_part_bytes = Some(data_segment.client_service_data);
                }

                self.receive_data_segment(segment_type_code, session_identifier, &data_segment, underlying_communication_protocols_address)
            },
            SegmentContent::ReportSegment(report_segment) => self.receive_report_segment(session_identifier, &report_segment, underlying_communication_protocols_address),
            SegmentContent::ReportAcknowledgmentSegment(report_acknowledgment_segment) => {
                self.stop_report_segment_timer_procedure.stop(&mut self.engine_state, session_identifier, report_acknowledgment_segment.report_serial_number);

                Ok(())
            },
            SegmentContent::CancelSegment(cancel_segment) => match segment_type_code {
                SegmentTypeCode::CancelSegmentFromBlockSender => self.acknowledge_cancellation_procedure.acknowledge_cancel_segment_from_block_sender(&self.management_information_base, &mut self.engine_state, session_identifier, cancel_segment.reason_code, &mut self.outbox),
                _ => self.acknowledge_cancellation_procedure.acknowledge_cancel_segment_from_block_receiver(&self.management_information_base, &mut self.engine_state, session_identifier, cancel_segment.reason_code, underlying_communication_protocols_address, &mut self.outbox),
            },
            SegmentContent::CancelAcknowledgmentSegment => {
                match segment_type_code {
                    SegmentTypeCode::CancelAcknowledgmentSegmentToBlockSender => self.stop_cancel_timer_procedure.stop_to_block_sender(&self.management_information_base, &mut self.engine_state, session_identifier),
                    _ => self.stop_cancel_timer_procedure.stop_to_block_receiver(&mut self.engine_state, session_identifier),
                };

                Ok(())
            },
        };

        self.conclude(result, green_part_bytes).await
    }

    /// CCSDS 734.1-B-1 - 7.2.3.4.1 Transmission Initiation
    fn submit_aggregated_service_data_unit(&mut self, aggregation_buffer_index: usize) -> Result<(), ProcedureError> {
        let aggregation_buffer = &mut self.aggregation_buffers[aggregation_buffer_index];
        let destination_ltp_engine_identifier = match aggregation_buffer.remote_engine_identifier {
            Some(remote_engine_identifier) => remote_engine_identifier,
            None => return Ok(()),
        };
        let aggregated_service_data_unit = aggregation_buffer.aggregated_service_data_unit();
        let transmission_request = TransmissionRequest {
            destination_client_service_identifier: CLIENT_SERVICE_IDENTIFIER_SERVICE_DATA_AGGREGATION,
            destination_ltp_engine_identifier,
            client_service_data_to_send: aggregated_service_data_unit,
            length_of_the_red_part_of_the_data: aggregated_service_data_unit.len(),
        };
        let result = self.transmission_request_procedure.request(&self.management_information_base, &mut self.random_number_generator, &mut self.engine_state, &transmission_request, &mut self.outbox);

        aggregation_buffer.clear();

        match result {
            Ok(_) => Ok(()),
            Err(procedure_error) => Err(procedure_error),
        }
    }

    /// RFC 5326 - 8.2 Receiver
    fn receive_data_segment(&mut self, segment_type_code: SegmentTypeCode, session_identifier: SessionIdentifier, data_segment: &DataSegment<'_>, underlying_communication_protocols_address: Mib::Address) -> Result<(), ProcedureError> {
        let data_segment_reception = self.data_segment_reception_procedure.receive(
            &self.management_information_base,
            &mut self.random_number_generator,
            &mut self.engine_state,
            self.client_service_identifiers,
            segment_type_code,
            session_identifier,
            data_segment,
            underlying_communication_protocols_address,
            &mut self.outbox,
        );

        match data_segment_reception {
            Ok(DataSegmentReception::Discarded) => Ok(()),
            Ok(DataSegmentReception::Miscolored { reception_session_index }) => self.handle_miscolored_segment_procedure.handle(&self.management_information_base, &mut self.engine_state, reception_session_index, &mut self.outbox),
            Ok(DataSegmentReception::GreenPart { reception_session_index }) => self.signify_green_part_segment_arrival_procedure.signify(&self.engine_state, reception_session_index, segment_type_code, data_segment, &mut self.outbox),
            Ok(DataSegmentReception::RedPart { reception_session_index }) => self.receive_red_part(segment_type_code, reception_session_index, data_segment),
            Err(procedure_error) => Err(procedure_error),
        }
    }

    /// RFC 5326 - 8.2 Receiver
    fn receive_red_part(&mut self, segment_type_code: SegmentTypeCode, reception_session_index: usize, data_segment: &DataSegment<'_>) -> Result<(), ProcedureError> {
        let checkpoint_serial_number = match data_segment.checkpoint_serial_number {
            Some(checkpoint_serial_number) if segment_type_code.is_checkpoint() => checkpoint_serial_number,
            _ => return Ok(()),
        };

        let redundant = self.engine_state.reception_sessions[reception_session_index]
            .report_segments
            .iter()
            .flatten()
            .any(|report_segment| report_segment.checkpoint_serial_number == checkpoint_serial_number);
        let result = if redundant {
            self.retransmit_report_segment_procedure.retransmit_for_checkpoint(&self.management_information_base, &mut self.engine_state, reception_session_index, checkpoint_serial_number, &mut self.outbox)
        } else {
            self.send_reception_report_procedure.send(&self.management_information_base, &mut self.engine_state, reception_session_index, data_segment, &mut self.outbox)
        };

        if let Err(procedure_error) = result {
            return Err(procedure_error);
        }

        if self.engine_state.reception_sessions[reception_session_index].state.is_none() {
            return Ok(());
        }

        self.signify_red_part_reception_procedure.signify(&mut self.engine_state, reception_session_index, &mut self.outbox)
    }

    /// RFC 5326 - 8.1 Sender
    fn receive_report_segment(&mut self, session_identifier: SessionIdentifier, report_segment: &ReportSegment<'_>, underlying_communication_protocols_address: Mib::Address) -> Result<(), ProcedureError> {
        match self.retransmit_data_procedure.retransmit(&self.management_information_base, &mut self.engine_state, session_identifier, report_segment, underlying_communication_protocols_address, &mut self.outbox) {
            Ok(Some(transmission_session_index)) => self.signify_transmission_completion_procedure.signify(&mut self.engine_state, transmission_session_index, &mut self.outbox),
            Ok(None) => Ok(()),
            Err(procedure_error) => Err(procedure_error),
        }
    }

    /// RFC 5326 - 6 Internal Procedures
    fn expire_timers(&mut self, now: Duration) -> Result<(), ProcedureError> {
        for transmission_session_index in 0..self.engine_state.transmission_sessions.len() {
            for checkpoint_index in 0..self.engine_state.transmission_sessions[transmission_session_index].checkpoints.len() {
                let checkpoint_serial_number = match self.engine_state.transmission_sessions[transmission_session_index].checkpoints[checkpoint_index] {
                    Some(checkpoint) if checkpoint.timer.is_some_and(|timer| timer.is_expired(now)) => checkpoint.checkpoint_serial_number,
                    _ => continue,
                };

                if self.engine_state.transmission_sessions[transmission_session_index].state.is_none() {
                    break;
                }

                if let Err(procedure_error) = self.retransmit_checkpoint_procedure.retransmit(&self.management_information_base, &mut self.engine_state, transmission_session_index, checkpoint_serial_number, &mut self.outbox) {
                    return Err(procedure_error);
                }
            }

            let cancellation_expired = match self.engine_state.transmission_sessions[transmission_session_index].state {
                Some(state) => state.cancellation.is_some_and(|cancellation| cancellation.timer.is_some_and(|timer| timer.is_expired(now))),
                None => false,
            };

            if cancellation_expired && let Err(procedure_error) = self.retransmit_cancellation_segment_procedure.retransmit_from_block_sender(&self.management_information_base, &mut self.engine_state, transmission_session_index) {
                return Err(procedure_error);
            }
        }

        for reception_session_index in 0..self.engine_state.reception_sessions.len() {
            for report_segment_index in 0..self.engine_state.reception_sessions[reception_session_index].report_segments.len() {
                let report_serial_number = match self.engine_state.reception_sessions[reception_session_index].report_segments[report_segment_index] {
                    Some(report_segment) if report_segment.timer.is_some_and(|timer| timer.is_expired(now)) => report_segment.report_serial_number,
                    _ => continue,
                };

                if self.engine_state.reception_sessions[reception_session_index].state.is_none_or(|state| state.cancellation.is_some()) {
                    break;
                }

                if let Err(procedure_error) = self.retransmit_report_segment_procedure.retransmit(&self.management_information_base, &mut self.engine_state, reception_session_index, report_serial_number, &mut self.outbox) {
                    return Err(procedure_error);
                }
            }

            let cancellation_expired = match self.engine_state.reception_sessions[reception_session_index].state {
                Some(state) => state.cancellation.is_some_and(|cancellation| cancellation.timer.is_some_and(|timer| timer.is_expired(now))),
                None => false,
            };

            if cancellation_expired && let Err(procedure_error) = self.retransmit_cancellation_segment_procedure.retransmit_from_block_receiver(&self.management_information_base, &mut self.engine_state, reception_session_index) {
                return Err(procedure_error);
            }
        }

        Ok(())
    }

    /// RFC 5326 - 5 Requirements from the Operating Environment
    fn signify_dequeue(&mut self, dequeued_segment: &DequeuedSegment<Mib::Address>, now: Duration) -> Result<(), ProcedureError> {
        let segment_type_code = dequeued_segment.segment_type_code;
        let session_identifier = dequeued_segment.session_identifier;

        if segment_type_code.is_checkpoint() && let Err(procedure_error) = self.start_checkpoint_timer_procedure.start(&self.management_information_base, &mut self.engine_state, dequeued_segment, now, &mut self.outbox) {
            return Err(procedure_error);
        }

        if segment_type_code == SegmentTypeCode::ReportSegment
            && let Some(report_serial_number) = dequeued_segment.report_serial_number
        {
            self.start_report_segment_timer_procedure.start(&self.management_information_base, &mut self.engine_state, session_identifier, report_serial_number, now);
        }

        if segment_type_code.is_cancel_segment() {
            self.start_cancel_timer_procedure.start(&self.management_information_base, &mut self.engine_state, session_identifier, segment_type_code, now);
        }

        if segment_type_code.is_data_segment()
            && segment_type_code.is_end_of_block()
            && session_identifier.session_originator == self.management_information_base.local_engine_configuration_information().local_engine_identifier
            && let Some(transmission_session_index) = self.engine_state.transmission_session_index(session_identifier.session_number)
        {
            if let Err(procedure_error) = self.signify_transmission_completion_procedure.signify_end_of_block_transmission(&mut self.engine_state, transmission_session_index, &mut self.outbox) {
                return Err(procedure_error);
            }

            return self.signify_transmission_completion_procedure.signify(&mut self.engine_state, transmission_session_index, &mut self.outbox);
        }

        Ok(())
    }

    /// RFC 5326 - 6.1 Start Transmission
    async fn transmit(&mut self) -> Result<(), EngineError<UserError, LowerLayerError, CryptographyError>> {
        loop {
            let management_information_base = &self.management_information_base;
            let cryptography = &self.cryptography;
            let licklider_transmission_protocol_authentication = &self.licklider_transmission_protocol_authentication;
            let authentication_overhead = |remote_engine_identifier| licklider_transmission_protocol_authentication.overhead(management_information_base, cryptography, remote_engine_identifier);
            let dequeued_segment = match self.start_transmission_procedure.dequeue(management_information_base, &mut self.engine_state, authentication_overhead, &mut *self.transmission_buffer) {
                Ok(Some(dequeued_segment)) => dequeued_segment,
                Ok(None) => return Ok(()),
                Err(procedure_error) => return Err(EngineError::ProcedureError(procedure_error)),
            };

            let segment = match self.transmission_buffer.get(..dequeued_segment.length) {
                Some(segment) => segment,
                None => return Err(EngineError::ProcedureError(ProcedureError::MaximumSegmentLengthTooSmall)),
            };

            let authenticated_length = match dequeued_segment.remote_engine_identifier {
                Some(remote_engine_identifier) => match self.licklider_transmission_protocol_authentication.authenticate(&self.management_information_base, &mut self.cryptography, remote_engine_identifier, segment, &mut *self.authentication_buffer) {
                    Ok(authenticated_length) => authenticated_length,
                    Err(error) => return Err(EngineError::LickliderTransmissionProtocolAuthenticationError(error)),
                },
                None => None,
            };

            let segment = match authenticated_length {
                Some(authenticated_length) => &self.authentication_buffer[..authenticated_length],
                None => segment,
            };

            if let Err(lower_layer_error) = self.lower_layer.send(&SegmentRequest::new(segment, dequeued_segment.underlying_communication_protocols_address)).await {
                return Err(EngineError::LowerLayerError(lower_layer_error));
            }

            let now = self.clock.now();

            if let Err(procedure_error) = self.signify_dequeue(&dequeued_segment, now) {
                return Err(EngineError::ProcedureError(procedure_error));
            }
        }
    }

    /// RFC 5326 - 7 Notices to Client Service
    async fn deliver(&mut self, green_part_bytes: Option<&[u8]>) -> Result<(), EngineError<UserError, LowerLayerError, CryptographyError>> {
        let mut result = Ok(());

        for index in 0..self.outbox.length {
            let engine_indication = match self.outbox.indications[index] {
                Some(engine_indication) => engine_indication,
                None => continue,
            };

            let user_result = match engine_indication {
                EngineIndication::TransmissionSessionStart { session_identifier } => self.user.send(&TransmissionSessionStartIndication::new(session_identifier)).await,
                EngineIndication::ReceptionSessionStart { session_identifier } => self.user.send(&ReceptionSessionStartIndication::new(session_identifier)).await,
                EngineIndication::GreenPartSegmentArrival {
                    session_identifier,
                    offset,
                    end_of_block,
                    source_ltp_engine_identifier,
                } => match green_part_bytes {
                    Some(green_part_bytes) => self.user.send(&GreenPartSegmentArrivalIndication::new(session_identifier, green_part_bytes, offset, end_of_block, source_ltp_engine_identifier)).await,
                    None => Ok(()),
                },
                EngineIndication::RedPartReception {
                    session_identifier,
                    client_service_data,
                    end_of_block,
                    source_ltp_engine_identifier,
                } => {
                    let red_part_bytes = match self.engine_state.reception_sessions[client_service_data.session_index].block.get(..client_service_data.length) {
                        Some(red_part_bytes) => red_part_bytes,
                        None => continue,
                    };

                    if client_service_data.client_service_identifier == CLIENT_SERVICE_IDENTIFIER_SERVICE_DATA_AGGREGATION {
                        let mut capsule_result = Ok(());

                        for client_data_capsule in self.service_data_aggregation.extract(&self.client_data_unit_length, red_part_bytes) {
                            let service_access_point = ServiceAccessPoint {
                                client_service_identifier: client_data_capsule.client_service_identifier,
                            };

                            capsule_result = self.user.send(&ServiceDataAggregationIndication::new(service_access_point, RedPartReceptionIndication::new(session_identifier, client_data_capsule.client_data_unit, end_of_block, source_ltp_engine_identifier))).await;

                            if capsule_result.is_err() {
                                break;
                            }
                        }

                        capsule_result
                    } else {
                        self.user.send(&RedPartReceptionIndication::new(session_identifier, red_part_bytes, end_of_block, source_ltp_engine_identifier)).await
                    }
                },
                EngineIndication::InitialTransmissionCompletion { session_identifier, client_service_data } => {
                    let indication = InitialTransmissionCompletionIndication::new(session_identifier);

                    match Self::transmission_service_data_aggregation_capsules(&self.engine_state, client_service_data) {
                        Some(aggregated_service_data_unit) => Self::deliver_to_capsules(&mut self.user, &self.service_data_aggregation, &self.client_data_unit_length, aggregated_service_data_unit, indication).await,
                        None => self.user.send(&indication).await,
                    }
                },
                EngineIndication::TransmissionSessionCompletion { session_identifier, client_service_data } => {
                    let indication = TransmissionSessionCompletionIndication::new(session_identifier);

                    match Self::transmission_service_data_aggregation_capsules(&self.engine_state, client_service_data) {
                        Some(aggregated_service_data_unit) => Self::deliver_to_capsules(&mut self.user, &self.service_data_aggregation, &self.client_data_unit_length, aggregated_service_data_unit, indication).await,
                        None => self.user.send(&indication).await,
                    }
                },
                EngineIndication::TransmissionSessionCancellation {
                    session_identifier,
                    reason_code,
                    client_service_data,
                } => {
                    let indication = TransmissionSessionCancellationIndication::new(session_identifier, reason_code);

                    match Self::transmission_service_data_aggregation_capsules(&self.engine_state, client_service_data) {
                        Some(aggregated_service_data_unit) => Self::deliver_to_capsules(&mut self.user, &self.service_data_aggregation, &self.client_data_unit_length, aggregated_service_data_unit, indication).await,
                        None => self.user.send(&indication).await,
                    }
                },
                EngineIndication::ReceptionSessionCancellation {
                    session_identifier,
                    reason_code,
                    client_service_data,
                } => {
                    let indication = ReceptionSessionCancellationIndication::new(session_identifier, reason_code);
                    let aggregated_service_data_unit = if client_service_data.client_service_identifier == CLIENT_SERVICE_IDENTIFIER_SERVICE_DATA_AGGREGATION {
                        self.engine_state.reception_sessions[client_service_data.session_index].block.get(..client_service_data.length)
                    } else {
                        None
                    };

                    match aggregated_service_data_unit {
                        Some(aggregated_service_data_unit) => Self::deliver_to_capsules(&mut self.user, &self.service_data_aggregation, &self.client_data_unit_length, aggregated_service_data_unit, indication).await,
                        None => self.user.send(&indication).await,
                    }
                },
            };

            if let Err(user_error) = user_result {
                result = Err(EngineError::UserError(user_error));

                break;
            }
        }

        self.outbox.clear();

        result
    }

    /// CCSDS 734.1-B-1 - 7.2.3.4.3 Transmission Completion
    fn transmission_service_data_aggregation_capsules<'e>(engine_state: &'e EngineState<'s, Mib::Address>, client_service_data: ClientServiceData) -> Option<&'e [u8]> {
        if client_service_data.client_service_identifier != CLIENT_SERVICE_IDENTIFIER_SERVICE_DATA_AGGREGATION {
            return None;
        }

        engine_state.transmission_sessions[client_service_data.session_index].block.get(..client_service_data.length)
    }

    /// CCSDS 734.1-B-1 - 7.2.3.4.3 Transmission Completion
    async fn deliver_to_capsules<Indication: Copy>(user: &mut User, service_data_aggregation: &ServiceDataAggregation, client_data_unit_length: &DataUnitLength, aggregated_service_data_unit: &[u8], indication: Indication) -> Result<(), UserError>
    where
        User: Sender<ServiceDataAggregationIndication<Indication>, Error = UserError>,
    {
        for client_data_capsule in service_data_aggregation.extract(client_data_unit_length, aggregated_service_data_unit) {
            let service_access_point = ServiceAccessPoint {
                client_service_identifier: client_data_capsule.client_service_identifier,
            };

            if let Err(user_error) = user.send(&ServiceDataAggregationIndication::new(service_access_point, indication)).await {
                return Err(user_error);
            }
        }

        Ok(())
    }

    /// RFC 5326 - 6.20 Close Session
    fn close_completed_reception_sessions(&mut self) {
        for reception_session in self.engine_state.reception_sessions.iter_mut() {
            if is_reception_session_complete(reception_session) {
                reception_session.close();
            }
        }
    }

    /// RFC 5326 - 6 Internal Procedures
    async fn conclude(&mut self, result: Result<(), ProcedureError>, green_part_bytes: Option<&[u8]>) -> Result<(), EngineError<UserError, LowerLayerError, CryptographyError>> {
        let transmit_result = self.transmit().await;
        let deliver_result = self.deliver(green_part_bytes).await;

        self.close_completed_reception_sessions();

        if let Err(procedure_error) = result {
            return Err(EngineError::ProcedureError(procedure_error));
        }

        if let Err(engine_error) = transmit_result {
            return Err(engine_error);
        }

        deliver_result
    }
}

impl<'s, 'r, Mib, EngineClock, Random, Cryptography, DataUnitLength, LowerLayer, User, UserError, LowerLayerError, CryptographyError> Sender<TransmissionRequest<'r>> for Engine<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength, LowerLayer, User>
where
    Mib: ManagementInformationBase,
    EngineClock: Clock,
    Random: RandomNumberGenerator,
    Cryptography: AuthenticationCryptography<Error = CryptographyError>,
    DataUnitLength: ClientDataUnitLength,
    LowerLayer: for<'p> Sender<SegmentRequest<'p, Mib::Address>, Error = LowerLayerError>,
    User: Sender<TransmissionSessionStartIndication, Error = UserError>
        + Sender<ReceptionSessionStartIndication, Error = UserError>
        + for<'p> Sender<GreenPartSegmentArrivalIndication<'p>, Error = UserError>
        + for<'p> Sender<RedPartReceptionIndication<'p>, Error = UserError>
        + Sender<InitialTransmissionCompletionIndication, Error = UserError>
        + Sender<TransmissionSessionCompletionIndication, Error = UserError>
        + Sender<TransmissionSessionCancellationIndication, Error = UserError>
        + Sender<ReceptionSessionCancellationIndication, Error = UserError>
        + for<'p> Sender<ServiceDataAggregationIndication<RedPartReceptionIndication<'p>>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<InitialTransmissionCompletionIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<TransmissionSessionCompletionIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<TransmissionSessionCancellationIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<ReceptionSessionCancellationIndication>, Error = UserError>,
{
    type Error = EngineError<UserError, LowerLayerError, CryptographyError>;

    /// CCSDS 734.1-B-1 - 4.4.1 Transmission.request
    async fn send(&mut self, transmission_request: &TransmissionRequest<'r>) -> Result<(), Self::Error> {
        self.transmission_request(transmission_request).await
    }
}

impl<'s, 'r, Mib, EngineClock, Random, Cryptography, DataUnitLength, LowerLayer, User, UserError, LowerLayerError, CryptographyError> Sender<ServiceDataAggregationTransmissionRequest<'r>> for Engine<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength, LowerLayer, User>
where
    Mib: ManagementInformationBase,
    EngineClock: Clock,
    Random: RandomNumberGenerator,
    Cryptography: AuthenticationCryptography<Error = CryptographyError>,
    DataUnitLength: ClientDataUnitLength,
    LowerLayer: for<'p> Sender<SegmentRequest<'p, Mib::Address>, Error = LowerLayerError>,
    User: Sender<TransmissionSessionStartIndication, Error = UserError>
        + Sender<ReceptionSessionStartIndication, Error = UserError>
        + for<'p> Sender<GreenPartSegmentArrivalIndication<'p>, Error = UserError>
        + for<'p> Sender<RedPartReceptionIndication<'p>, Error = UserError>
        + Sender<InitialTransmissionCompletionIndication, Error = UserError>
        + Sender<TransmissionSessionCompletionIndication, Error = UserError>
        + Sender<TransmissionSessionCancellationIndication, Error = UserError>
        + Sender<ReceptionSessionCancellationIndication, Error = UserError>
        + for<'p> Sender<ServiceDataAggregationIndication<RedPartReceptionIndication<'p>>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<InitialTransmissionCompletionIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<TransmissionSessionCompletionIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<TransmissionSessionCancellationIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<ReceptionSessionCancellationIndication>, Error = UserError>,
{
    type Error = EngineError<UserError, LowerLayerError, CryptographyError>;

    /// CCSDS 734.1-B-1 - 7.2.2 Service Interface
    async fn send(&mut self, service_data_aggregation_transmission_request: &ServiceDataAggregationTransmissionRequest<'r>) -> Result<(), Self::Error> {
        self.service_data_aggregation_transmission_request(service_data_aggregation_transmission_request).await
    }
}

impl<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength, LowerLayer, User, UserError, LowerLayerError, CryptographyError> Sender<CancelTransmissionRequest> for Engine<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength, LowerLayer, User>
where
    Mib: ManagementInformationBase,
    EngineClock: Clock,
    Random: RandomNumberGenerator,
    Cryptography: AuthenticationCryptography<Error = CryptographyError>,
    DataUnitLength: ClientDataUnitLength,
    LowerLayer: for<'p> Sender<SegmentRequest<'p, Mib::Address>, Error = LowerLayerError>,
    User: Sender<TransmissionSessionStartIndication, Error = UserError>
        + Sender<ReceptionSessionStartIndication, Error = UserError>
        + for<'p> Sender<GreenPartSegmentArrivalIndication<'p>, Error = UserError>
        + for<'p> Sender<RedPartReceptionIndication<'p>, Error = UserError>
        + Sender<InitialTransmissionCompletionIndication, Error = UserError>
        + Sender<TransmissionSessionCompletionIndication, Error = UserError>
        + Sender<TransmissionSessionCancellationIndication, Error = UserError>
        + Sender<ReceptionSessionCancellationIndication, Error = UserError>
        + for<'p> Sender<ServiceDataAggregationIndication<RedPartReceptionIndication<'p>>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<InitialTransmissionCompletionIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<TransmissionSessionCompletionIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<TransmissionSessionCancellationIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<ReceptionSessionCancellationIndication>, Error = UserError>,
{
    type Error = EngineError<UserError, LowerLayerError, CryptographyError>;

    /// CCSDS 734.1-B-1 - 4.4.2 CancelTransmission.request
    async fn send(&mut self, cancel_transmission_request: &CancelTransmissionRequest) -> Result<(), Self::Error> {
        self.cancel_transmission(cancel_transmission_request).await
    }
}

impl<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength, LowerLayer, User, UserError, LowerLayerError, CryptographyError> Sender<CancelReceptionRequest> for Engine<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength, LowerLayer, User>
where
    Mib: ManagementInformationBase,
    EngineClock: Clock,
    Random: RandomNumberGenerator,
    Cryptography: AuthenticationCryptography<Error = CryptographyError>,
    DataUnitLength: ClientDataUnitLength,
    LowerLayer: for<'p> Sender<SegmentRequest<'p, Mib::Address>, Error = LowerLayerError>,
    User: Sender<TransmissionSessionStartIndication, Error = UserError>
        + Sender<ReceptionSessionStartIndication, Error = UserError>
        + for<'p> Sender<GreenPartSegmentArrivalIndication<'p>, Error = UserError>
        + for<'p> Sender<RedPartReceptionIndication<'p>, Error = UserError>
        + Sender<InitialTransmissionCompletionIndication, Error = UserError>
        + Sender<TransmissionSessionCompletionIndication, Error = UserError>
        + Sender<TransmissionSessionCancellationIndication, Error = UserError>
        + Sender<ReceptionSessionCancellationIndication, Error = UserError>
        + for<'p> Sender<ServiceDataAggregationIndication<RedPartReceptionIndication<'p>>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<InitialTransmissionCompletionIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<TransmissionSessionCompletionIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<TransmissionSessionCancellationIndication>, Error = UserError>
        + Sender<ServiceDataAggregationIndication<ReceptionSessionCancellationIndication>, Error = UserError>,
{
    type Error = EngineError<UserError, LowerLayerError, CryptographyError>;

    /// CCSDS 734.1-B-1 - 4.4.3 CancelReception.request
    async fn send(&mut self, cancel_reception_request: &CancelReceptionRequest) -> Result<(), Self::Error> {
        self.cancel_reception(cancel_reception_request).await
    }
}
