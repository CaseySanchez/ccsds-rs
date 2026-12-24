use core::ops::Range;
use core::time::Duration;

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
use crate::function::service_data_aggregation::AggregationBuffer;
use crate::function::service_data_aggregation::CLIENT_SERVICE_IDENTIFIER_SERVICE_DATA_AGGREGATION;
use crate::function::service_data_aggregation::ClientDataUnitLength;
use crate::function::service_data_aggregation::ServiceAccessPoint;
use crate::function::service_data_aggregation::service_data_aggregation::ServiceDataAggregation;
use crate::function::signify_green_part_segment_arrival_procedure::signify_green_part_segment_arrival_procedure::SignifyGreenPartSegmentArrivalProcedure;
use crate::function::signify_red_part_reception_procedure::signify_red_part_reception_procedure::SignifyRedPartReceptionProcedure;
use crate::function::signify_transmission_completion_procedure::signify_transmission_completion_procedure::SignifyTransmissionCompletionProcedure;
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
use crate::service::engine::EngineOutput;
use crate::service::licklider_transmission_protocol_service::Indication;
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
use crate::service::underlying_communication_protocol_service::segment_request::SegmentRequest;

/// RFC 5326 - 6 Internal Procedures
pub struct Engine<'s, Mib: ManagementInformationBase, EngineClock, Random, Cryptography, DataUnitLength> {
    pub management_information_base: Mib,
    pub clock: EngineClock,
    pub random_number_generator: Random,
    pub cryptography: Cryptography,
    pub client_data_unit_length: DataUnitLength,
    pub engine_state: EngineState<'s, Mib::Address>,
    pub outbox: IndicationOutbox<'s>,
    pub client_service_identifiers: &'s [u64],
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

impl<'s, Mib: ManagementInformationBase, EngineClock, Random, Cryptography, DataUnitLength> Engine<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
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

    /// RFC 5326 - 6 Internal Procedures
    pub fn next_expiration(&self) -> Option<Duration> {
        let mut next_expiration = self.service_data_aggregation.next_expiration(&self.management_information_base, &self.aggregation_buffers[..]);

        for transmission_session in self.engine_state.transmission_sessions.iter() {
            let state = match transmission_session.state {
                Some(state) => state,
                None => continue,
            };

            for checkpoint in transmission_session.checkpoints.iter().flatten() {
                next_expiration = next_expiration.into_iter().chain(checkpoint.timer.and_then(|timer| timer.expiration())).min();
            }

            next_expiration = next_expiration.into_iter().chain(state.cancellation.and_then(|cancellation| cancellation.timer).and_then(|timer| timer.expiration())).min();
        }

        for reception_session in self.engine_state.reception_sessions.iter() {
            let state = match reception_session.state {
                Some(state) => state,
                None => continue,
            };

            if state.cancellation.is_none() {

                for report_segment in reception_session.report_segments.iter().flatten() {
                    next_expiration = next_expiration.into_iter().chain(report_segment.timer.and_then(|timer| timer.expiration())).min();
                }
            }

            next_expiration = next_expiration.into_iter().chain(state.cancellation.and_then(|cancellation| cancellation.timer).and_then(|timer| timer.expiration())).min();
        }

        next_expiration
    }

    /// RFC 5326 - 6.20 Close Session
    fn close_completed_reception_sessions(&mut self) {
        for reception_session in self.engine_state.reception_sessions.iter_mut() {
            if is_reception_session_complete(reception_session) {
                reception_session.close();
            }
        }
    }
}

impl<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength> Engine<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength>
where
    Mib: ManagementInformationBase,
    EngineClock: Clock,
    Random: RandomNumberGenerator,
    Cryptography: AuthenticationCryptography,
    DataUnitLength: ClientDataUnitLength,
{
    /// RFC 5326 - 4.1 Transmission Request
    pub fn transmission_request<ClientServiceData: AsRef<[u8]>>(&mut self, transmission_request: TransmissionRequest<ClientServiceData>) -> EngineOutputs<'_, 's, 'static, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
        let result = match self.transmission_request_procedure.request(&self.management_information_base, &mut self.random_number_generator, &mut self.engine_state, &transmission_request, &mut self.outbox) {
            Ok(_) => Ok(()),
            Err(procedure_error) => Err(procedure_error),
        };

        self.conclude(result, None)
    }

    /// CCSDS 734.1-B-1 - 7.2.3.4.1 Transmission Initiation
    pub fn service_data_aggregation_transmission_request<ClientServiceData: AsRef<[u8]>>(&mut self, service_data_aggregation_transmission_request: ServiceDataAggregationTransmissionRequest<ClientServiceData>) -> EngineOutputs<'_, 's, 'static, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
        let now = self.clock.now();

        let result = match self.service_data_aggregation.retain(&self.management_information_base, self.aggregation_buffers, &service_data_aggregation_transmission_request, now) {
            Ok(Some(aggregation_buffer_index)) => match self.submit_aggregated_service_data_unit(aggregation_buffer_index) {
                Ok(()) => Ok(()),
                Err(procedure_error) => Err(EngineError::ProcedureError(procedure_error)),
            },
            Ok(None) => Ok(()),
            Err(service_data_aggregation_error) => Err(EngineError::ServiceDataAggregationError(service_data_aggregation_error)),
        };

        self.outputs(result, None)
    }

    /// RFC 5326 - 4.2 Cancellation Request
    pub fn cancel_transmission_request(&mut self, cancel_transmission_request: CancelTransmissionRequest) -> EngineOutputs<'_, 's, 'static, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
        let result = self.cancellation_request_procedure.cancel_transmission(&self.management_information_base, &mut self.engine_state, &cancel_transmission_request);

        self.conclude(result, None)
    }

    /// RFC 5326 - 4.2 Cancellation Request
    pub fn cancel_reception_request(&mut self, cancel_reception_request: CancelReceptionRequest) -> EngineOutputs<'_, 's, 'static, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
        let result = self.cancellation_request_procedure.cancel_reception(&self.management_information_base, &mut self.engine_state, &cancel_reception_request);

        self.conclude(result, None)
    }

    /// RFC 5326 - 6.1 Start Transmission
    pub fn start_transmission(&mut self, remote_engine_identifier: u64) -> EngineOutputs<'_, 's, 'static, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
        let result = self.start_transmission_procedure.start(&mut self.engine_state, remote_engine_identifier);

        self.conclude(result, None)
    }

    /// RFC 5326 - 6.4 Stop Transmission
    pub fn stop_transmission(&mut self, remote_engine_identifier: u64) -> EngineOutputs<'_, 's, 'static, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
        let result = self.stop_transmission_procedure.stop(&mut self.engine_state, remote_engine_identifier);

        self.conclude(result, None)
    }

    /// RFC 5326 - 6.6 Resume Timers
    pub fn start_reception(&mut self, remote_engine_identifier: u64) -> EngineOutputs<'_, 's, 'static, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
        let now = self.clock.now();
        let result = self.resume_timers_procedure.resume(&self.management_information_base, &mut self.engine_state, remote_engine_identifier, now);

        self.conclude(result, None)
    }

    /// RFC 5326 - 6.5 Suspend Timers
    pub fn stop_reception(&mut self, remote_engine_identifier: u64) -> EngineOutputs<'_, 's, 'static, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
        let now = self.clock.now();
        let result = self.suspend_timers_procedure.suspend(&self.management_information_base, &mut self.engine_state, remote_engine_identifier, now);

        self.conclude(result, None)
    }

    /// RFC 5326 - 6 Internal Procedures
    pub fn expire_timers(&mut self) -> EngineOutputs<'_, 's, 'static, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
        let now = self.clock.now();
        let mut result = self.retransmit_expired(now);

        while result.is_ok()
            && let Some(aggregation_buffer_index) = self.service_data_aggregation.expire(&self.management_information_base, self.aggregation_buffers, now)
        {
            result = self.submit_aggregated_service_data_unit(aggregation_buffer_index);
        }

        self.conclude(result, None)
    }

    /// RFC 5326 - 6 Internal Procedures
    pub fn receive<'a>(&mut self, segment: &'a [u8], underlying_communication_protocols_address: Mib::Address) -> EngineOutputs<'_, 's, 'a, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
        let (decoded_segment, segment_length) = match Segment::decode(segment) {
            Ok(decoded) => decoded,
            Err(_) => return self.outputs(Ok(()), None),
        };

        if decoded_segment.validate().is_err() {
            return self.outputs(Ok(()), None);
        }

        let segment_type_code = decoded_segment.segment_header.segment_type_code;
        let session_identifier = decoded_segment.segment_header.session_identifier;
        let local_engine_identifier = self.management_information_base.local_engine_configuration_information().local_engine_identifier;

        let remote_engine_identifier = if session_identifier.session_originator == local_engine_identifier {
            self.engine_state
                .transmission_session_index(session_identifier.session_number)
                .and_then(|transmission_session_index| self.engine_state.transmission_sessions[transmission_session_index].state)
                .map(|state| state.destination_ltp_engine_identifier)
        } else {
            Some(session_identifier.session_originator)
        };

        let authentication_status = self.licklider_transmission_protocol_authentication.verify(&self.management_information_base, &mut self.cryptography, remote_engine_identifier, &decoded_segment, &segment[..segment_length]);

        match authentication_status {
            AuthenticationStatus::Rejected => return self.outputs(Ok(()), None),
            AuthenticationStatus::Unauthenticated => {
                let authentication_required = remote_engine_identifier
                    .and_then(|remote_engine_identifier| self.management_information_base.remote_engine_configuration_information(remote_engine_identifier))
                    .is_some_and(|remote_engine_configuration_information| remote_engine_configuration_information.require_authentication_on_incoming_sessions);
                let first_segment = segment_type_code.is_data_segment() && session_identifier.session_originator != local_engine_identifier && self.engine_state.reception_session_index(session_identifier).is_none();

                if authentication_required && first_segment {
                    return self.outputs(Ok(()), None);
                }
            },
            AuthenticationStatus::Authenticated => {},
        }

        let mut green_part_bytes = None;

        let result = match decoded_segment.segment_content {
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

        self.conclude(result, green_part_bytes)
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
    fn retransmit_expired(&mut self, now: Duration) -> Result<(), ProcedureError> {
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
    fn transmit(&mut self) -> Result<Option<TransmittedSegment<Mib::Address>>, EngineError<Cryptography::Error>> {
        let management_information_base = &self.management_information_base;
        let cryptography = &self.cryptography;
        let licklider_transmission_protocol_authentication = &self.licklider_transmission_protocol_authentication;
        let authentication_overhead = |remote_engine_identifier| licklider_transmission_protocol_authentication.overhead(management_information_base, cryptography, remote_engine_identifier);

        let dequeued_segment = match self.start_transmission_procedure.dequeue(management_information_base, &mut self.engine_state, authentication_overhead, &mut *self.transmission_buffer) {
            Ok(Some(dequeued_segment)) => dequeued_segment,
            Ok(None) => return Ok(None),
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

        let now = self.clock.now();

        Ok(Some(TransmittedSegment {
            length: dequeued_segment.length,
            authenticated_length,
            underlying_communication_protocols_address: dequeued_segment.underlying_communication_protocols_address,
            dequeue_result: self.signify_dequeue(&dequeued_segment, now),
        }))
    }

    /// CCSDS 734.1-B-1 - 7.2.3.4.3 Transmission Completion
    fn client_service_data(&self, client_service_data: ClientServiceData, engine_indication: &EngineIndication) -> Option<&[u8]> {
        let block = match engine_indication {
            EngineIndication::RedPartReception { .. } | EngineIndication::ReceptionSessionCancellation { .. } => &*self.engine_state.reception_sessions[client_service_data.session_index].block,
            _ => &*self.engine_state.transmission_sessions[client_service_data.session_index].block,
        };

        block.get(..client_service_data.length)
    }

    /// RFC 5326 - 6 Internal Procedures
    fn conclude<'a>(&mut self, result: Result<(), ProcedureError>, green_part_bytes: Option<&'a [u8]>) -> EngineOutputs<'_, 's, 'a, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
        let result = match result {
            Ok(()) => Ok(()),
            Err(procedure_error) => Err(EngineError::ProcedureError(procedure_error)),
        };

        self.outputs(result, green_part_bytes)
    }

    /// RFC 5326 - 6 Internal Procedures
    fn outputs<'a>(&mut self, result: Result<(), EngineError<Cryptography::Error>>, green_part_bytes: Option<&'a [u8]>) -> EngineOutputs<'_, 's, 'a, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
        EngineOutputs {
            engine: self,
            green_part_bytes,
            engine_error: result.err(),
            procedure: PendingProcedure::StartTransmission,
        }
    }
}

/// RFC 5326 - 5 Requirements from the Operating Environment
struct TransmittedSegment<Address> {
    length: usize,
    authenticated_length: Option<usize>,
    underlying_communication_protocols_address: Address,
    dequeue_result: Result<(), ProcedureError>,
}

/// RFC 5326 - 7 Notices to Client Service
struct Notice {
    engine_indication: EngineIndication,
    client_data_capsule: Option<LocatedClientDataCapsule>,
}

/// CCSDS 734.1-B-1 - 7.2.1 Discussion-LTP SDA Definitions
struct LocatedClientDataCapsule {
    service_access_point: ServiceAccessPoint,
    client_data_unit: Range<usize>,
}

/// RFC 5326 - 6 Internal Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingProcedure {
    StartTransmission,
    NoticesToClientService { index: usize, position: usize },
    CloseSession,
}

/// RFC 5326 - 6 Internal Procedures
#[must_use]
pub struct EngineOutputs<'e, 's, 'a, Mib: ManagementInformationBase, EngineClock, Random, Cryptography: AuthenticationCryptography, DataUnitLength> {
    engine: &'e mut Engine<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength>,
    green_part_bytes: Option<&'a [u8]>,
    engine_error: Option<EngineError<Cryptography::Error>>,
    procedure: PendingProcedure,
}

impl<'e, 's, 'a, Mib, EngineClock, Random, Cryptography, DataUnitLength> EngineOutputs<'e, 's, 'a, Mib, EngineClock, Random, Cryptography, DataUnitLength>
where
    Mib: ManagementInformationBase,
    EngineClock: Clock,
    Random: RandomNumberGenerator,
    Cryptography: AuthenticationCryptography,
    DataUnitLength: ClientDataUnitLength,
{
    /// RFC 5326 - 6 Internal Procedures
    pub fn poll(&mut self) -> Result<Option<EngineOutput<'_, Mib::Address>>, EngineError<Cryptography::Error>> {
        if self.procedure == PendingProcedure::StartTransmission {
            match self.engine.transmit() {
                Ok(Some(transmitted_segment)) => {
                    if let Err(procedure_error) = transmitted_segment.dequeue_result {
                        self.engine_error.get_or_insert(EngineError::ProcedureError(procedure_error));
                        self.procedure = PendingProcedure::NoticesToClientService { index: 0, position: 0 };
                    }

                    let segment = match transmitted_segment.authenticated_length {
                        Some(authenticated_length) => &self.engine.authentication_buffer[..authenticated_length],
                        None => &self.engine.transmission_buffer[..transmitted_segment.length],
                    };

                    return Ok(Some(EngineOutput::SegmentRequest(SegmentRequest::new(segment, transmitted_segment.underlying_communication_protocols_address))));
                },
                Ok(None) => {},
                Err(engine_error) => {
                    self.engine_error.get_or_insert(engine_error);
                },
            }

            self.procedure = PendingProcedure::NoticesToClientService { index: 0, position: 0 };
        }

        if let Some(notice) = self.next_notice() {
            return Ok(Some(self.output(notice)));
        }

        self.procedure = PendingProcedure::CloseSession;

        match self.engine_error.take() {
            Some(engine_error) => Err(engine_error),
            None => Ok(None),
        }
    }

    /// RFC 5326 - 7 Notices to Client Service
    fn next_notice(&mut self) -> Option<Notice> {
        while let PendingProcedure::NoticesToClientService { index, position } = self.procedure {
            if index >= self.engine.outbox.length {
                return None;
            }

            self.procedure = PendingProcedure::NoticesToClientService { index: index + 1, position: 0 };

            let engine_indication = match self.engine.outbox.indications[index] {
                Some(engine_indication) => engine_indication,
                None => continue,
            };

            let client_service_data = match engine_indication {
                EngineIndication::GreenPartSegmentArrival { .. } if self.green_part_bytes.is_none() => continue,
                EngineIndication::RedPartReception { client_service_data, .. }
                | EngineIndication::InitialTransmissionCompletion { client_service_data, .. }
                | EngineIndication::TransmissionSessionCompletion { client_service_data, .. }
                | EngineIndication::TransmissionSessionCancellation { client_service_data, .. }
                | EngineIndication::ReceptionSessionCancellation { client_service_data, .. } => client_service_data,
                _ => return Some(Notice { engine_indication, client_data_capsule: None }),
            };

            let aggregated_service_data_unit = match self.engine.client_service_data(client_service_data, &engine_indication) {
                Some(aggregated_service_data_unit) => aggregated_service_data_unit,
                None => continue,
            };

            if client_service_data.client_service_identifier != CLIENT_SERVICE_IDENTIFIER_SERVICE_DATA_AGGREGATION {
                return Some(Notice { engine_indication, client_data_capsule: None });
            }

            let mut client_data_capsules = self.engine.service_data_aggregation.extract(&self.engine.client_data_unit_length, aggregated_service_data_unit);

            client_data_capsules.position = position;

            if let Some(client_data_capsule) = client_data_capsules.next() {
                let client_data_unit_end = client_data_capsules.position;
                let client_data_unit_start = client_data_unit_end - client_data_capsule.client_data_unit.len();

                self.procedure = PendingProcedure::NoticesToClientService { index, position: client_data_unit_end };

                return Some(Notice {
                    engine_indication,
                    client_data_capsule: Some(LocatedClientDataCapsule {
                        service_access_point: ServiceAccessPoint {
                            client_service_identifier: client_data_capsule.client_service_identifier,
                        },
                        client_data_unit: client_data_unit_start..client_data_unit_end,
                    }),
                });
            }
        }

        None
    }

    /// RFC 5326 - 7 Notices to Client Service
    fn output(&self, notice: Notice) -> EngineOutput<'_, Mib::Address> {
        let indication = match notice.engine_indication {
            EngineIndication::TransmissionSessionStart { session_identifier } => Indication::TransmissionSessionStartIndication(TransmissionSessionStartIndication::new(session_identifier)),
            EngineIndication::ReceptionSessionStart { session_identifier } => Indication::ReceptionSessionStartIndication(ReceptionSessionStartIndication::new(session_identifier)),
            EngineIndication::GreenPartSegmentArrival {
                session_identifier,
                offset,
                end_of_block,
                source_ltp_engine_identifier,
            } => Indication::GreenPartSegmentArrivalIndication(GreenPartSegmentArrivalIndication::new(session_identifier, self.green_part_bytes.unwrap_or_default(), offset, end_of_block, source_ltp_engine_identifier)),
            EngineIndication::RedPartReception {
                session_identifier,
                client_service_data,
                end_of_block,
                source_ltp_engine_identifier,
            } => {
                let block = &self.engine.engine_state.reception_sessions[client_service_data.session_index].block;

                let red_part_bytes = match &notice.client_data_capsule {
                    Some(client_data_capsule) => &block[client_data_capsule.client_data_unit.clone()],
                    None => &block[..client_service_data.length],
                };

                Indication::RedPartReceptionIndication(RedPartReceptionIndication::new(session_identifier, red_part_bytes, end_of_block, source_ltp_engine_identifier))
            },
            EngineIndication::InitialTransmissionCompletion { session_identifier, .. } => Indication::InitialTransmissionCompletionIndication(InitialTransmissionCompletionIndication::new(session_identifier)),
            EngineIndication::TransmissionSessionCompletion { session_identifier, .. } => Indication::TransmissionSessionCompletionIndication(TransmissionSessionCompletionIndication::new(session_identifier)),
            EngineIndication::TransmissionSessionCancellation { session_identifier, reason_code, .. } => Indication::TransmissionSessionCancellationIndication(TransmissionSessionCancellationIndication::new(session_identifier, reason_code)),
            EngineIndication::ReceptionSessionCancellation { session_identifier, reason_code, .. } => Indication::ReceptionSessionCancellationIndication(ReceptionSessionCancellationIndication::new(session_identifier, reason_code)),
        };

        match notice.client_data_capsule {
            Some(client_data_capsule) => EngineOutput::ServiceDataAggregationIndication(ServiceDataAggregationIndication::new(client_data_capsule.service_access_point, indication)),
            None => EngineOutput::Indication(indication),
        }
    }
}

impl<'e, 's, 'a, Mib: ManagementInformationBase, EngineClock, Random, Cryptography: AuthenticationCryptography, DataUnitLength> Drop for EngineOutputs<'e, 's, 'a, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
    /// RFC 5326 - 6.20 Close Session
    fn drop(&mut self) {
        self.engine.outbox.clear();
        self.engine.close_completed_reception_sessions();
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::ProcedureError;
    use crate::function::management_information_base::ManagementInformationBase;
    use crate::function::service_data_aggregation::ServiceDataAggregationError;
    use crate::function::test::CLIENT_SERVICE_IDENTIFIER;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
    use crate::service::engine::EngineError;
    use crate::service::engine::EngineOutput;
    use crate::service::licklider_transmission_protocol_service::Indication;
    use crate::service::licklider_transmission_protocol_service::cancel_reception_request::CancelReceptionRequest;
    use crate::service::licklider_transmission_protocol_service::cancel_transmission_request::CancelTransmissionRequest;
    use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;
    use crate::service::service_data_aggregation_service::service_data_aggregation_transmission_request::ServiceDataAggregationTransmissionRequest;
    use crate::service::test::TestIndication;
    use crate::service::test::block;
    use crate::service::test::forward;
    use crate::service::test::is_idle;
    use crate::service::test::request;
    use crate::service::test::test_engines;

    fn transmission_request(data: &[u8], length_of_the_red_part_of_the_data: usize) -> TransmissionRequest<&[u8]> {
        TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, data, length_of_the_red_part_of_the_data).unwrap()
    }

    #[test]
    fn returns_each_segment_before_the_notices() {
        test_engines!(sender, receiver);

        let block = block();

        sender.engine.management_information_base.maximum_segment_length = 24;

        let session_identifier = SessionIdentifier::new(LOCAL_ENGINE_IDENTIFIER, 1);
        let mut engine_outputs = sender.engine.transmission_request(transmission_request(&block, 40));
        let mut segment_count = 0;

        let first_indication = loop {
            match engine_outputs.poll().unwrap().unwrap() {
                EngineOutput::SegmentRequest(segment_request) => {
                    assert_eq!(segment_request.underlying_communication_protocols_address, REMOTE_ENGINE_IDENTIFIER as u16);
                    assert!(segment_request.segment.len() <= 24);

                    segment_count += 1;
                },
                EngineOutput::Indication(Indication::TransmissionSessionStartIndication(indication)) => break indication,
                engine_output => panic!("{engine_output:?}"),
            }
        };

        assert!(segment_count > 1);
        assert_eq!(first_indication.session_identifier, session_identifier);
        assert!(matches!(engine_outputs.poll(), Ok(Some(EngineOutput::Indication(Indication::InitialTransmissionCompletionIndication(_))))));
        assert_eq!(engine_outputs.poll(), Ok(None));
        assert_eq!(engine_outputs.poll(), Ok(None));

        drop(engine_outputs);

        assert!(is_idle(&receiver));
    }

    #[test]
    fn returns_a_rejection_once() {
        test_engines!(sender, receiver);

        let mut engine_outputs = sender.engine.transmission_request(transmission_request(&[], 0));

        assert_eq!(engine_outputs.poll(), Err(EngineError::ProcedureError(ProcedureError::EmptyBlock)));
        assert_eq!(engine_outputs.poll(), Ok(None));

        drop(engine_outputs);

        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn returns_a_rejection_after_the_notices() {
        test_engines!(sender, receiver);

        let block = block();

        sender.engine.management_information_base.maximum_segment_length = 1;

        let mut engine_outputs = sender.engine.transmission_request(transmission_request(&block, 40));

        assert!(matches!(engine_outputs.poll(), Ok(Some(EngineOutput::Indication(Indication::TransmissionSessionStartIndication(_))))));
        assert_eq!(engine_outputs.poll(), Err(EngineError::ProcedureError(ProcedureError::MaximumSegmentLengthTooSmall)));
        assert_eq!(engine_outputs.poll(), Ok(None));

        drop(engine_outputs);

        assert!(is_idle(&receiver));
    }

    #[test]
    fn discards_the_notices_not_polled() {
        test_engines!(sender, receiver);

        let block = block();

        drop(sender.engine.transmission_request(transmission_request(&block, 40)));

        assert_eq!(request!(sender.expire_timers()), Ok(()));
        assert_eq!(sender.loopback.count, 1);
        assert!(sender.recorder.indications().eq([TestIndication::InitialTransmissionCompletion]));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn closes_a_reception_session_not_polled() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(request!(sender.transmission_request(transmission_request(&block, 0))), Ok(()));

        let length = sender.loopback.lengths[0];

        drop(receiver.engine.receive(&sender.loopback.segments[0][..length], LOCAL_ENGINE_IDENTIFIER as u16));

        assert!(is_idle(&receiver));
    }

    #[test]
    fn returns_the_green_part_bytes_received() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(request!(sender.transmission_request(transmission_request(&block, 0))), Ok(()));

        let length = sender.loopback.lengths[0];
        let mut engine_outputs = receiver.engine.receive(&sender.loopback.segments[0][..length], LOCAL_ENGINE_IDENTIFIER as u16);

        assert!(matches!(engine_outputs.poll(), Ok(Some(EngineOutput::Indication(Indication::ReceptionSessionStartIndication(_))))));

        match engine_outputs.poll() {
            Ok(Some(EngineOutput::Indication(Indication::GreenPartSegmentArrivalIndication(indication)))) => {
                assert_eq!(indication.green_part_bytes, &block);
                assert_eq!(indication.offset, 0);
                assert!(indication.end_of_block);
            },
            engine_output => panic!("{engine_output:?}"),
        }

        assert_eq!(engine_outputs.poll(), Ok(None));
    }

    #[test]
    fn holds_segments_while_transmission_is_stopped() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(request!(sender.stop_transmission(REMOTE_ENGINE_IDENTIFIER)), Ok(()));
        assert_eq!(request!(sender.transmission_request(transmission_request(&block, 40))), Ok(()));
        assert_eq!(sender.loopback.count, 0);
        assert_eq!(request!(sender.start_transmission(REMOTE_ENGINE_IDENTIFIER)), Ok(()));
        assert_eq!(sender.loopback.count, 1);
        assert!(is_idle(&receiver));
    }

    #[test]
    fn suspends_timers_while_reception_is_stopped() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(request!(sender.transmission_request(transmission_request(&block, 40))), Ok(()));
        assert_eq!(request!(sender.stop_reception(REMOTE_ENGINE_IDENTIFIER)), Ok(()));

        sender.engine.clock.now = Duration::from_secs(10);

        assert_eq!(request!(sender.expire_timers()), Ok(()));
        assert_eq!(sender.loopback.count, 1);
        assert_eq!(request!(sender.start_reception(REMOTE_ENGINE_IDENTIFIER)), Ok(()));

        sender.engine.clock.now = Duration::from_secs(20);

        assert_eq!(request!(sender.expire_timers()), Ok(()));
        assert_eq!(sender.loopback.count, 2);
        assert!(is_idle(&receiver));
    }

    #[test]
    fn cancels_a_transmission() {
        test_engines!(sender, receiver);

        let block = block();
        let cancel_transmission_request = CancelTransmissionRequest::new(SessionIdentifier::new(LOCAL_ENGINE_IDENTIFIER, 1));

        assert_eq!(request!(sender.cancel_transmission_request(cancel_transmission_request)), Err(EngineError::ProcedureError(ProcedureError::UnknownSession)));
        assert_eq!(request!(sender.transmission_request(transmission_request(&block, 40))), Ok(()));
        assert_eq!(request!(sender.cancel_transmission_request(cancel_transmission_request)), Ok(()));
        assert_eq!(sender.loopback.count, 2);
        assert!(is_idle(&receiver));
    }

    #[test]
    fn cancels_a_reception() {
        test_engines!(sender, receiver);

        let block = block();
        let cancel_reception_request = CancelReceptionRequest::new(SessionIdentifier::new(LOCAL_ENGINE_IDENTIFIER, 1));

        sender.engine.management_information_base.maximum_segment_length = 24;

        assert_eq!(request!(receiver.cancel_reception_request(cancel_reception_request)), Err(EngineError::ProcedureError(ProcedureError::UnknownSession)));
        assert_eq!(request!(sender.transmission_request(transmission_request(&block, 40))), Ok(()));
        assert!(forward(&mut sender, &mut receiver, |index| index > 0) > 1);
        assert_eq!(receiver.loopback.count, 0);
        assert_eq!(request!(receiver.cancel_reception_request(cancel_reception_request)), Ok(()));
        assert_eq!(receiver.loopback.count, 1);

        forward(&mut receiver, &mut sender, |_| false);

        assert_eq!(sender.recorder.indications().last(), Some(TestIndication::TransmissionSessionCancellation { reason_code: ReasonCode::ClientServiceCanceledSession }));
    }

    #[test]
    fn returns_a_client_data_unit_per_capsule() {
        test_engines!(sender, receiver);

        sender.engine.management_information_base.service_data_aggregation_aggregation_size = 5;

        let client_data_units: [(u64, &[u8]); 2] = [(1, &[1, 0xA]), (4, &[2, 0xB, 0xC])];

        for (client_service_identifier, client_data_unit) in client_data_units {
            let transmission_request = TransmissionRequest::new(client_service_identifier, REMOTE_ENGINE_IDENTIFIER, client_data_unit, client_data_unit.len()).unwrap();

            assert_eq!(request!(sender.service_data_aggregation_transmission_request(ServiceDataAggregationTransmissionRequest::new(transmission_request).unwrap())), Ok(()));
        }

        let length = sender.loopback.lengths[0];
        let mut engine_outputs = receiver.engine.receive(&sender.loopback.segments[0][..length], LOCAL_ENGINE_IDENTIFIER as u16);
        let mut index = 0;

        while let Some(engine_output) = engine_outputs.poll().unwrap() {
            if let EngineOutput::ServiceDataAggregationIndication(service_data_aggregation_indication) = engine_output {
                let (client_service_identifier, client_data_unit) = client_data_units[index];

                assert_eq!(service_data_aggregation_indication.service_access_point.client_service_identifier, client_service_identifier);
                assert!(matches!(service_data_aggregation_indication.indication, Indication::RedPartReceptionIndication(indication) if indication.red_part_bytes == client_data_unit));

                index += 1;
            }
        }

        assert_eq!(index, client_data_units.len());
    }

    #[test]
    fn rejects_a_client_data_unit_beyond_the_aggregation_buffer() {
        test_engines!(sender, receiver);

        let transmission_request = TransmissionRequest::new(1, REMOTE_ENGINE_IDENTIFIER, [0u8; 64], 64).unwrap();

        assert_eq!(
            request!(sender.service_data_aggregation_transmission_request(ServiceDataAggregationTransmissionRequest::new(transmission_request).unwrap())),
            Err(EngineError::ServiceDataAggregationError(ServiceDataAggregationError::AggregationBufferFull))
        );
        assert!(is_idle(&receiver));
    }

    #[test]
    fn discards_a_corrupt_segment() {
        test_engines!(sender, receiver);

        assert_eq!(request!(receiver.receive(&[0xFF, 0x80], 1)), Ok(()));
        assert_eq!(receiver.recorder.count, 0);
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn reports_no_expiration_when_idle() {
        test_engines!(sender, receiver);

        assert_eq!(sender.engine.next_expiration(), None);
        assert_eq!(receiver.engine.next_expiration(), None);
    }

    #[test]
    fn reports_the_checkpoint_timer_expiration() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(request!(sender.transmission_request(transmission_request(&block, 40))), Ok(()));

        let expected_arrival_time = match sender.engine.engine_state.transmission_sessions[0].checkpoints[0].and_then(|checkpoint| checkpoint.timer) {
            Some(timer) => timer.expected_arrival_time,
            None => panic!("missing checkpoint timer"),
        };

        assert_eq!(sender.engine.next_expiration(), Some(expected_arrival_time));

        sender.engine.clock.now = expected_arrival_time;

        assert_eq!(request!(sender.expire_timers()), Ok(()));
        assert_eq!(sender.loopback.count, 2);
        assert!(sender.engine.next_expiration().is_some_and(|next_expiration| next_expiration > expected_arrival_time));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn reports_no_expiration_while_timers_are_suspended() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(request!(sender.transmission_request(transmission_request(&block, 40))), Ok(()));
        assert_eq!(request!(sender.stop_reception(REMOTE_ENGINE_IDENTIFIER)), Ok(()));
        assert_eq!(sender.engine.next_expiration(), None);
        assert_eq!(request!(sender.start_reception(REMOTE_ENGINE_IDENTIFIER)), Ok(()));
        assert!(sender.engine.next_expiration().is_some());
        assert!(is_idle(&receiver));
    }

    #[test]
    fn reports_the_report_segment_timer_expiration() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(request!(sender.transmission_request(transmission_request(&block, 40))), Ok(()));
        assert_eq!(forward(&mut sender, &mut receiver, |_| false), 1);

        let expected_arrival_time = match receiver.engine.engine_state.reception_sessions[0].report_segments[0].and_then(|report_segment| report_segment.timer) {
            Some(timer) => timer.expected_arrival_time,
            None => panic!("missing report segment timer"),
        };

        assert_eq!(receiver.engine.next_expiration(), Some(expected_arrival_time));

        receiver.engine.clock.now = expected_arrival_time;

        assert_eq!(request!(receiver.expire_timers()), Ok(()));
        assert_eq!(receiver.loopback.count, 2);
    }

    #[test]
    fn reports_the_service_data_aggregation_time_limit() {
        test_engines!(sender, receiver);

        let transmission_request = TransmissionRequest::new(1, REMOTE_ENGINE_IDENTIFIER, [1u8, 0xA], 2).unwrap();
        let time_limit = Duration::from_secs(5) + sender.engine.management_information_base.local_engine_configuration_information().service_data_aggregation_aggregation_time + Duration::from_nanos(1);

        sender.engine.clock.now = Duration::from_secs(5);

        assert_eq!(request!(sender.service_data_aggregation_transmission_request(ServiceDataAggregationTransmissionRequest::new(transmission_request).unwrap())), Ok(()));
        assert_eq!(sender.loopback.count, 0);
        assert_eq!(sender.engine.next_expiration(), Some(time_limit));

        sender.engine.clock.now = time_limit;

        assert_eq!(request!(sender.expire_timers()), Ok(()));
        assert_eq!(sender.loopback.count, 1);
        assert!(is_idle(&receiver));
    }
}
