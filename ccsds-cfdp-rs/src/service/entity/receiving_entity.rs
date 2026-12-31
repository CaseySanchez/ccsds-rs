use core::time::Duration;

use crate::function::ProcedureError;
use crate::function::checksum_procedure::checksum_procedure::CHECKSUM_TYPE_NULL;
use crate::function::checksum_procedure::checksum_procedure::ChecksumProcedure;
use crate::function::fault_handling_procedure::fault_handling_procedure::FaultHandlingProcedure;
use crate::function::filestore_procedure::filestore_procedure::FilestoreProcedure;
use crate::function::inactivity_monitor_procedure::inactivity_monitor_procedure::InactivityMonitorProcedure;
use crate::function::keep_alive_procedure::keep_alive_procedure::KeepAliveProcedure;
use crate::function::lost_segment_detection_procedure::lost_segment_detection_procedure::LostSegmentDetectionProcedure;
use crate::function::management_information_base::DispositionOfIncompleteReceivedFile;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::management_information_base::RemoteEntityConfigurationInformation;
use crate::function::notice_of_cancellation_procedure::notice_of_cancellation_procedure::NoticeOfCancellationProcedure;
use crate::function::notice_of_completion_procedure::notice_of_completion_procedure::NoticeOfCompletionProcedure;
use crate::function::notice_of_suspension_procedure::notice_of_suspension_procedure::NoticeOfSuspensionProcedure;
use crate::function::positive_acknowledgment_procedure::positive_acknowledgment_procedure::PositiveAcknowledgmentExpiration;
use crate::function::positive_acknowledgment_procedure::positive_acknowledgment_procedure::PositiveAcknowledgmentProcedure;
use crate::function::protocol_data_unit_generation_procedure::protocol_data_unit_generation_procedure::ProtocolDataUnitContent;
use crate::function::protocol_data_unit_generation_procedure::protocol_data_unit_generation_procedure::ProtocolDataUnitGenerationProcedure;
use crate::function::protocol_data_unit_generation_procedure::protocol_data_unit_generation_procedure::ProtocolDataUnitHeaderParameters;
use crate::function::report_procedure::report_procedure::ReportProcedure;
use crate::function::resume_procedure::resume_procedure::ResumeProcedure;
use crate::function::transaction::Extent;
use crate::function::transaction::FaultLogEntry;
use crate::function::transaction::Notice;
use crate::function::transaction::Timer;
use crate::function::transaction::receiving_transaction::ReceivedEndOfFile;
use crate::function::transaction::receiving_transaction::ReceivingTransactionState;
use crate::function::transaction::receiving_transaction::ReceptionPhase;
use crate::function::transaction::transaction_history::TerminatedTransaction;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::file_data::FileData;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DirectiveCodeOfAcknowledgedProtocolDataUnit;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::acknowledgment::Acknowledgment;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::end_of_file::EndOfFile;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::metadata::Metadata;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::ResponseRequired;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::Direction;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
use crate::protocol_data_unit::type_length_value_parameter::filestore_response::StatusCode;
use crate::service::cfdp_service::TransactionIdentifier;
use crate::service::entity::Clock;
use crate::service::entity::Step;
use crate::service::entity::entity::Entity;
use crate::service::entity::entity::ReceivedHeader;
use crate::service::entity::entity::Work;
use crate::service::entity::entity::forward;
use crate::service::entity::entity::is_complete;

impl<'s, Mib: ManagementInformationBase, EntityClock: Clock> Entity<'s, Mib, EntityClock> {
    fn receiving_state(&mut self, index: usize) -> Option<&mut ReceivingTransactionState> {
        self.entity_state.receiving_transactions[index].state.as_mut()
    }

    fn start_timer(&self, interval: Duration, inhibited: bool) -> Timer {
        let now = self.clock.now();
        let mut timer = Timer::start(now, interval);

        if inhibited {
            timer.suspend(now);
        }

        timer
    }

    /// CCSDS 727.0-B-5 - 4.6.1.2.2 Copy File Procedures at the Receiving Entity
    fn associate(&mut self, received_header: &ReceivedHeader) -> Result<Option<usize>, ProcedureError> {
        let transaction_identifier = received_header.transaction_identifier;

        if let Some(index) = self.receiving_transaction_index(transaction_identifier) {
            return match self.monitor_receiving(index) {
                Ok(()) => Ok(Some(index)),
                Err(procedure_error) => Err(procedure_error),
            };
        }

        if self.entity_state.transaction_history.contains(TerminatedTransaction {
            transaction_identifier,
            direction: Direction::TowardFileReceiver,
        }) {
            return Ok(None);
        }

        let remote_entity_configuration_information = match self.remote_entity_configuration_information(transaction_identifier.source_entity_identifier) {
            Ok(remote_entity_configuration_information) => remote_entity_configuration_information,
            Err(procedure_error) => return Err(procedure_error),
        };

        let index = match self.entity_state.receiving_transactions.iter().position(|receiving_transaction| receiving_transaction.state.is_none()) {
            Some(index) => index,
            None => return Err(ProcedureError::ReceivingTransactionPoolFull),
        };

        let acknowledged = received_header.transmission_mode == TransmissionMode::Acknowledged;
        let frozen = acknowledged && !self.remote_entity_state(transaction_identifier.source_entity_identifier).reception_opportunity;
        let mut state = ReceivingTransactionState::new(transaction_identifier, received_header.transmission_mode, received_header.large_file_flag, frozen);

        if acknowledged {
            state.keep_alive_timer = remote_entity_configuration_information.keep_alive_interval.map(|keep_alive_interval| self.start_timer(keep_alive_interval, frozen));
        }

        self.entity_state.receiving_transactions[index].state = Some(state);

        match self.monitor_receiving(index) {
            Ok(()) => Ok(Some(index)),
            Err(procedure_error) => Err(procedure_error),
        }
    }

    /// CCSDS 727.0-B-5 - 4.10 Inactivity Monitor Procedures
    fn monitor_receiving(&mut self, index: usize) -> Result<(), ProcedureError> {
        let now = self.clock.now();

        let source_entity_identifier = match self.entity_state.receiving_transactions[index].state {
            Some(state) if !state.is_finished() => state.transaction_identifier.source_entity_identifier,
            _ => return Ok(()),
        };

        let transaction_inactivity_limit = match self.remote_entity_configuration_information(source_entity_identifier) {
            Ok(remote_entity_configuration_information) => remote_entity_configuration_information.transaction_inactivity_limit,
            Err(procedure_error) => return Err(procedure_error),
        };

        if let Some(state) = self.receiving_state(index) {
            let inhibited = state.is_inhibited();

            InactivityMonitorProcedure.monitor(&mut state.inactivity_timer, now, transaction_inactivity_limit, inhibited);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.6.1.2.3 Copy File Procedures at the Receiving Entity
    pub(crate) fn receive_metadata(&mut self, received_header: &ReceivedHeader, metadata: &Metadata<'_>) -> Result<(), ProcedureError> {
        let (source_file_name, destination_file_name, options) = match (metadata.source_file_name(), metadata.destination_file_name(), metadata.options()) {
            (Ok(source_file_name), Ok(destination_file_name), Ok(options)) => (source_file_name.value(), destination_file_name.value(), options),
            _ => return Ok(()),
        };

        let index = match self.associate(received_header) {
            Ok(Some(index)) => index,
            Ok(None) => return Ok(()),
            Err(procedure_error) => return Err(procedure_error),
        };

        let receiving_transaction = &mut self.entity_state.receiving_transactions[index];

        let state = match &mut receiving_transaction.state {
            Some(state) if !state.metadata_received && !state.is_finished() => state,
            _ => return Ok(()),
        };

        if let Err(transaction_error) = receiving_transaction.transaction_metadata.store(source_file_name, destination_file_name, options.buffer()) {
            return Err(ProcedureError::TransactionError(transaction_error));
        }

        state.metadata_received = true;
        state.closure_requested = metadata.closure_requested();
        state.checksum_type = metadata.checksum_type();
        state.negative_acknowledgment_expirations = 0;
        state.evaluation_pending |= state.transmission_mode == TransmissionMode::Acknowledged && state.end_of_file.is_some();

        let notice = Notice::MetadataReceived {
            receiving_transaction_index: index,
            transaction_identifier: state.transaction_identifier,
            file_size: if source_file_name.is_empty() { None } else { Some(metadata.file_size().value()) },
        };

        self.push(notice)
    }

    /// CCSDS 727.0-B-5 - 4.6.1.2.7 Copy File Procedures at the Receiving Entity
    pub(crate) fn receive_file_data<'a>(&mut self, received_header: &ReceivedHeader, file_data: &FileData<'a>) -> Result<Work<'a>, ProcedureError> {
        let (offset, file_data_octets) = match (file_data.offset(), file_data.file_data()) {
            (Ok(offset), Ok(file_data_octets)) => (offset.value(), file_data_octets),
            _ => return Ok(Work::Idle),
        };

        let end = match offset.checked_add(file_data_octets.len() as u64) {
            Some(end) => end,
            None => return Ok(Work::Idle),
        };

        let index = match self.associate(received_header) {
            Ok(Some(index)) => index,
            Ok(None) => return Ok(Work::Idle),
            Err(procedure_error) => return Err(procedure_error),
        };

        let state = match &mut self.entity_state.receiving_transactions[index].state {
            Some(state) if state.reception_phase == ReceptionPhase::Receiving => state,
            _ => return Ok(Work::Idle),
        };

        if state.end_of_file.is_some_and(|end_of_file| end > end_of_file.file_size) {
            return match self.declare_receiving_fault(index, ConditionCode::FileSizeError) {
                Ok(_) => Ok(Work::Idle),
                Err(procedure_error) => Err(procedure_error),
            };
        }

        state.progress = state.progress.max(end);

        Ok(Work::ReceivedFileData {
            index,
            transaction_identifier: received_header.transaction_identifier,
            offset,
            file_data: file_data_octets,
            record_continuation_state: file_data.record_continuation_state(),
        })
    }

    /// CCSDS 727.0-B-5 - 4.6.1.2.7 Copy File Procedures at the Receiving Entity
    pub(crate) fn store_file_data(&mut self, work: &mut Work<'_>) -> Result<Option<Step<Mib::Address>>, ProcedureError> {
        let (index, transaction_identifier, offset, length, record_continuation_state) = match work {
            Work::ReceivedFileData {
                index,
                transaction_identifier,
                offset,
                file_data,
                record_continuation_state,
            } => (*index, *transaction_identifier, *offset, file_data.len() as u64, *record_continuation_state),
            _ => return Ok(None),
        };

        let receiving_transaction = &mut self.entity_state.receiving_transactions[index];

        if let Some(gap) = receiving_transaction.received_extents.next_gap(Extent::new(offset, offset + length)) {
            if let Err(transaction_error) = receiving_transaction.received_extents.add(gap) {
                *work = Work::Idle;

                return Err(ProcedureError::TransactionError(transaction_error));
            }

            if let Some(state) = &mut receiving_transaction.state {
                state.negative_acknowledgment_expirations = 0;
            }

            return Ok(Some(Step::WriteReceivedFile {
                transaction_identifier,
                offset: gap.start,
                file_data_start: (gap.start - offset) as usize,
                file_data_end: (gap.end - offset) as usize,
            }));
        }

        *work = Work::Idle;

        let immediate_negative_acknowledgment_mode_enabled = match self.remote_entity_configuration_information(transaction_identifier.source_entity_identifier) {
            Ok(remote_entity_configuration_information) => remote_entity_configuration_information.immediate_negative_acknowledgment_mode_enabled,
            Err(procedure_error) => return Err(procedure_error),
        };

        let receiving_transaction = &mut self.entity_state.receiving_transactions[index];

        if let Some(state) = &mut receiving_transaction.state
            && state.transmission_mode == TransmissionMode::Acknowledged
        {
            if state.end_of_file.is_some() {
                state.evaluation_pending = true;
            } else if immediate_negative_acknowledgment_mode_enabled && LostSegmentDetectionProcedure.is_unrequested(state, &receiving_transaction.received_extents) {
                LostSegmentDetectionProcedure.issue(state, false);
            }
        }

        if self.management_information_base.local_entity_configuration_information().file_segment_received_indication_required
            && let Err(procedure_error) = self.push(Notice::FileSegmentReceived {
                transaction_identifier,
                offset,
                length,
                record_continuation_state,
            })
        {
            return Err(procedure_error);
        }

        Ok(None)
    }

    /// CCSDS 727.0-B-5 - 4.6.1.2.9 Copy File Procedures at the Receiving Entity
    pub(crate) fn receive_end_of_file(&mut self, received_header: &ReceivedHeader, end_of_file: &EndOfFile<'_>) -> Result<(), ProcedureError> {
        let condition_code = end_of_file.condition_code();

        let associated = if is_complete(condition_code) {
            self.associate(received_header)
        } else {
            Ok(self.receiving_transaction_index(received_header.transaction_identifier))
        };

        let index = match associated {
            Ok(Some(index)) => index,
            Ok(None) => {
                self.acknowledge_unassociated(received_header, DirectiveCodeOfAcknowledgedProtocolDataUnit::EndOfFile, condition_code);

                return Ok(());
            },
            Err(procedure_error) => return Err(procedure_error),
        };

        let state = match &mut self.entity_state.receiving_transactions[index].state {
            Some(state) => state,
            None => return Ok(()),
        };

        if state.transmission_mode == TransmissionMode::Acknowledged {
            state.end_of_file_acknowledgment = Some(condition_code);
        }

        if state.canceled || state.closing || condition_code == ConditionCode::SuspendRequestReceived {
            return Ok(());
        }

        if !is_complete(condition_code) {
            let fault_location = match end_of_file.fault_location() {
                Ok(Some(fault_location)) => Some(fault_location.value()),
                _ => None,
            };

            return self.cancel_by_sending_entity(index, condition_code, fault_location);
        }

        if state.end_of_file.is_some() || state.is_finished() {
            return Ok(());
        }

        let file_size = end_of_file.file_size().value();
        let transaction_identifier = state.transaction_identifier;
        let progress_exceeds_file_size = state.progress > file_size;

        state.end_of_file = Some(ReceivedEndOfFile {
            file_size,
            file_checksum: end_of_file.file_checksum(),
        });
        state.evaluation_pending = true;
        KeepAliveProcedure.cease(state);

        if self.management_information_base.local_entity_configuration_information().end_of_file_received_indication_required
            && let Err(procedure_error) = self.push(Notice::EndOfFileReceived { transaction_identifier })
        {
            return Err(procedure_error);
        }

        if progress_exceeds_file_size && let Err(procedure_error) = self.declare_receiving_fault(index, ConditionCode::FileSizeError) {
            return Err(procedure_error);
        }

        self.detect_deferred_lost_segments(index)
    }

    /// CCSDS 727.0-B-5 - 4.6.4.6 Deferred Lost Segment Detection Procedures at the Receiving Entity
    fn detect_deferred_lost_segments(&mut self, index: usize) -> Result<(), ProcedureError> {
        let receiving_transaction = &mut self.entity_state.receiving_transactions[index];

        let state = match &mut receiving_transaction.state {
            Some(state) if state.transmission_mode == TransmissionMode::Acknowledged && !state.is_finished() => state,
            _ => return Ok(()),
        };

        if !LostSegmentDetectionProcedure.is_missing(state, &receiving_transaction.received_extents) {
            return Ok(());
        }

        if LostSegmentDetectionProcedure.is_unrequested(state, &receiving_transaction.received_extents) {
            LostSegmentDetectionProcedure.issue(state, false);
        }

        self.start_negative_acknowledgment_timer(index)
    }

    /// CCSDS 727.0-B-5 - 4.6.4.6 Deferred Lost Segment Detection Procedures at the Receiving Entity
    fn start_negative_acknowledgment_timer(&mut self, index: usize) -> Result<(), ProcedureError> {
        let state = match self.entity_state.receiving_transactions[index].state {
            Some(state) if !state.is_finished() => state,
            _ => return Ok(()),
        };

        let negative_acknowledgment_timer_interval = match self.remote_entity_configuration_information(state.transaction_identifier.source_entity_identifier) {
            Ok(remote_entity_configuration_information) => remote_entity_configuration_information.negative_acknowledgment_timer_interval,
            Err(procedure_error) => return Err(procedure_error),
        };

        let negative_acknowledgment_timer = negative_acknowledgment_timer_interval.map(|interval| self.start_timer(interval, state.is_inhibited()));

        if let Some(state) = self.receiving_state(index) {
            state.negative_acknowledgment_timer = negative_acknowledgment_timer;
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.6.4.4.3 Prompted
    pub(crate) fn receive_prompt(&mut self, received_header: &ReceivedHeader, response_required: ResponseRequired) -> Result<(), ProcedureError> {
        let index = match self.receiving_transaction_index(received_header.transaction_identifier) {
            Some(index) => index,
            None => return Ok(()),
        };

        if let Err(procedure_error) = self.monitor_receiving(index) {
            return Err(procedure_error);
        }

        if let Some(state) = self.receiving_state(index)
            && state.transmission_mode == TransmissionMode::Acknowledged
            && state.end_of_file.is_none()
            && !state.is_finished()
        {
            match response_required {
                ResponseRequired::NegativeAcknowledgment => LostSegmentDetectionProcedure.issue(state, false),
                ResponseRequired::KeepAlive => KeepAliveProcedure.request(state),
            }
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    pub(crate) fn receive_acknowledgment_of_finished(&mut self, received_header: &ReceivedHeader, acknowledgment: &Acknowledgment<'_>) -> Result<(), ProcedureError> {
        if acknowledgment.directive_code_of_acknowledged_protocol_data_unit() != Ok(DirectiveCodeOfAcknowledgedProtocolDataUnit::Finished) {
            return Ok(());
        }

        let index = match self.receiving_transaction_index(received_header.transaction_identifier) {
            Some(index) => index,
            None => return Ok(()),
        };

        if let Some(state) = self.receiving_state(index)
            && PositiveAcknowledgmentProcedure.receive_expected_response(&mut state.positive_acknowledgment, acknowledgment.condition_code())
        {
            state.finished_pending = false;
            state.closing = true;
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.6.1.2.8 Copy File Procedures at the Receiving Entity
    fn evaluate(&mut self, index: usize) -> Result<(), ProcedureError> {
        let receiving_transaction = &mut self.entity_state.receiving_transactions[index];
        let file_present = receiving_transaction.transaction_metadata.destination_file_name().is_some();

        let state = match &mut receiving_transaction.state {
            Some(state) => state,
            None => return Ok(()),
        };

        state.evaluation_pending = false;

        let end_of_file = match state.end_of_file {
            Some(end_of_file) => end_of_file,
            None => return Ok(()),
        };

        if LostSegmentDetectionProcedure.is_missing(state, &receiving_transaction.received_extents) {
            return self.check(index);
        }

        if !ChecksumProcedure.is_available(state.checksum_type) {
            state.checksum_type = CHECKSUM_TYPE_NULL;

            if let Err(procedure_error) = self.declare_receiving_fault(index, ConditionCode::UnsupportedChecksumType) {
                return Err(procedure_error);
            }

            if let Some(state) = self.receiving_state(index)
                && !state.is_finished()
                && !state.suspended
            {
                state.evaluation_pending = true;
            }

            return Ok(());
        }

        if state.checksum_type == CHECKSUM_TYPE_NULL || !file_present || end_of_file.file_size == 0 {
            return self.verify(index, 0);
        }

        state.reception_phase = ReceptionPhase::ComputingChecksum { offset: 0, file_checksum: 0 };

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.2.4 Checksum Verification Procedure
    fn verify(&mut self, index: usize, calculated_file_checksum: u32) -> Result<(), ProcedureError> {
        let local_entity_identifier = self.local_entity_identifier();
        let receiving_transaction = &mut self.entity_state.receiving_transactions[index];

        let next_reception_phase = if receiving_transaction.transaction_metadata.destination_file_name().is_some() {
            ReceptionPhase::CompletingFile
        } else {
            ReceptionPhase::ExecutingFilestoreRequests { index: 0 }
        };

        let state = match &mut receiving_transaction.state {
            Some(state) => state,
            None => return Ok(()),
        };

        let checksums_equal = state.end_of_file.is_some_and(|end_of_file| end_of_file.file_checksum == calculated_file_checksum);

        if checksums_equal || state.checksum_type == CHECKSUM_TYPE_NULL {
            state.condition_code = if checksums_equal { ConditionCode::NoError } else { ConditionCode::UnsupportedChecksumType };
            state.delivery_code = DeliveryCode::DataComplete;
            state.reception_phase = next_reception_phase;

            return Ok(());
        }

        state.reception_phase = ReceptionPhase::Receiving;

        let handler_code = match self.declare_receiving_fault(index, ConditionCode::FileChecksumFailure) {
            Ok(handler_code) => handler_code,
            Err(procedure_error) => return Err(procedure_error),
        };

        if handler_code != HandlerCode::IgnoreError {
            return self.check(index);
        }

        if let Some(state) = self.receiving_state(index) {
            state.condition_code = ConditionCode::FileChecksumFailure;
            state.delivery_code = DeliveryCode::DataIncomplete;
            state.fault_location = Some(local_entity_identifier);
            state.reception_phase = next_reception_phase;
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.6.3.3 Unacknowledged Mode Procedures at the Receiving Entity
    fn check(&mut self, index: usize) -> Result<(), ProcedureError> {
        let state = match self.entity_state.receiving_transactions[index].state {
            Some(state) if state.transmission_mode == TransmissionMode::Unacknowledged && !state.is_finished() => state,
            _ => return Ok(()),
        };

        let source_entity_identifier = state.transaction_identifier.source_entity_identifier;

        let check_limit = match self.remote_entity_configuration_information(source_entity_identifier) {
            Ok(remote_entity_configuration_information) => remote_entity_configuration_information.check_limit,
            Err(procedure_error) => return Err(procedure_error),
        };

        if state.check_timer_expirations > 0 && state.check_timer_expirations >= check_limit {
            if let Err(procedure_error) = self.declare_receiving_fault(index, ConditionCode::CheckLimitReached) {
                return Err(procedure_error);
            }

            if let Some(state) = self.receiving_state(index) {
                state.check_timer_expirations = 0;
            }
        }

        let check_timer = self.start_timer(self.management_information_base.check_timer_interval(source_entity_identifier), false);

        if let Some(state) = self.receiving_state(index)
            && !state.is_finished()
        {
            state.check_timer = Some(check_timer);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.2.4 Checksum Verification Procedure
    pub(crate) fn read_received_file(&mut self, transaction_identifier: TransactionIdentifier, offset: u64, file_data: &[u8]) -> Result<(), ProcedureError> {
        let index = match self.receiving_transaction_index(transaction_identifier) {
            Some(index) => index,
            None => return Ok(()),
        };

        let state = match &mut self.entity_state.receiving_transactions[index].state {
            Some(state) if state.request_outstanding => state,
            _ => return Ok(()),
        };

        let (file_checksum, file_size) = match (state.reception_phase, state.end_of_file) {
            (ReceptionPhase::ComputingChecksum { offset: requested_offset, file_checksum }, Some(end_of_file)) if requested_offset == offset => (file_checksum, end_of_file.file_size),
            _ => return Ok(()),
        };

        let end = offset.saturating_add(file_data.len() as u64);

        if file_data.is_empty() || end > file_size {
            return Err(ProcedureError::UnexpectedVirtualFilestoreResult);
        }

        let file_checksum = ChecksumProcedure.compute(state.checksum_type, file_checksum, offset, file_data);

        state.request_outstanding = false;
        state.reception_phase = ReceptionPhase::ComputingChecksum { offset: end, file_checksum };

        if end < file_size {
            return Ok(());
        }

        self.verify(index, file_checksum)
    }

    /// CCSDS 727.0-B-5 - 4.6.1.2.5 Copy File Procedures at the Receiving Entity
    pub(crate) fn reject_received_file(&mut self, transaction_identifier: TransactionIdentifier) -> Result<(), ProcedureError> {
        let local_entity_identifier = self.local_entity_identifier();

        let index = match self.receiving_transaction_index(transaction_identifier) {
            Some(index) => index,
            None => return Ok(()),
        };

        let state = match &mut self.entity_state.receiving_transactions[index].state {
            Some(state) if !state.is_finished() => state,
            _ => return Ok(()),
        };

        let reception_phase = state.reception_phase;

        state.request_outstanding = false;
        state.reception_phase = ReceptionPhase::Receiving;

        let handler_code = match self.declare_receiving_fault(index, ConditionCode::FilestoreRejection) {
            Ok(handler_code) => handler_code,
            Err(procedure_error) => return Err(procedure_error),
        };

        if reception_phase == ReceptionPhase::Receiving {
            return Ok(());
        }

        if handler_code != HandlerCode::IgnoreError {
            return self.check(index);
        }

        if let Some(state) = self.receiving_state(index) {
            state.condition_code = ConditionCode::FilestoreRejection;
            state.file_status = FileStatus::DiscardedDueToFilestoreRejection;
            state.fault_location = Some(local_entity_identifier);
            state.reception_phase = ReceptionPhase::ExecutingFilestoreRequests { index: 0 };
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.11.1.2 Notice of Completion Procedures at the Receiving Entity
    pub(crate) fn complete_received_file(&mut self, transaction_identifier: TransactionIdentifier) -> Result<(), ProcedureError> {
        let index = match self.receiving_transaction_index(transaction_identifier) {
            Some(index) => index,
            None => return Ok(()),
        };

        if let Some(state) = self.receiving_state(index)
            && state.request_outstanding
            && state.reception_phase == ReceptionPhase::CompletingFile
        {
            state.request_outstanding = false;
            state.file_status = FileStatus::RetainedInFilestoreSuccessfully;
            state.reception_phase = ReceptionPhase::ExecutingFilestoreRequests { index: 0 };
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.9 Filestore Procedures
    pub(crate) fn execute_filestore_request(&mut self, transaction_identifier: TransactionIdentifier, status_code: StatusCode, filestore_message: &[u8]) -> Result<(), ProcedureError> {
        let index = match self.receiving_transaction_index(transaction_identifier) {
            Some(index) => index,
            None => return Ok(()),
        };

        let filestore_request_index = match self.entity_state.receiving_transactions[index].state {
            Some(ReceivingTransactionState {
                request_outstanding: true,
                reception_phase: ReceptionPhase::ExecutingFilestoreRequests { index: filestore_request_index },
                ..
            }) => filestore_request_index,
            _ => return Ok(()),
        };

        let result = FilestoreProcedure.record(&mut self.entity_state.receiving_transactions[index], filestore_request_index, status_code, filestore_message);

        if let Some(state) = self.receiving_state(index) {
            state.request_outstanding = false;
            state.filestore_request_failed |= !FilestoreProcedure.is_successful(status_code);
            state.reception_phase = ReceptionPhase::ExecutingFilestoreRequests { index: filestore_request_index + 1 };
        }

        result
    }

    /// CCSDS 727.0-B-5 - 4.6.1.2 Copy File Procedures at the Receiving Entity
    pub(crate) fn poll_receiving(&mut self, index: usize) -> Result<Option<Step<Mib::Address>>, ProcedureError> {
        let mut state = match self.entity_state.receiving_transactions[index].state {
            Some(state) => state,
            None => return Ok(None),
        };

        let remote_entity_configuration_information = match self.remote_entity_configuration_information(state.transaction_identifier.source_entity_identifier) {
            Ok(remote_entity_configuration_information) => remote_entity_configuration_information,
            Err(procedure_error) => return Err(procedure_error),
        };

        let header_parameters = self.header_parameters(
            Direction::TowardFileSender,
            state.transmission_mode,
            state.large_file_flag,
            state.transaction_identifier,
            self.local_entity_identifier(),
            &remote_entity_configuration_information,
        );
        let unitdata_transfer_address = remote_entity_configuration_information.unitdata_transfer_address;

        if let Some(condition_code) = state.end_of_file_acknowledgment.take() {
            self.entity_state.receiving_transactions[index].state = Some(state);

            let content = ProtocolDataUnitContent::Acknowledgment {
                directive_code_of_acknowledged_protocol_data_unit: DirectiveCodeOfAcknowledgedProtocolDataUnit::EndOfFile,
                condition_code,
                transaction_status: if state.closing { TransactionStatus::Terminated } else { TransactionStatus::Active },
            };

            return forward(self.entity_state.transmission_buffer, &header_parameters, &content, unitdata_transfer_address);
        }

        if state.disposition_pending {
            state.disposition_pending = false;
            self.entity_state.receiving_transactions[index].state = Some(state);

            if state.progress > 0 {
                return Ok(Some(match state.file_status {
                    FileStatus::RetainedInFilestoreSuccessfully => Step::RetainIncompleteReceivedFile { index },
                    _ => Step::DiscardIncompleteReceivedFile { index },
                }));
            }
        }

        if state.closing {
            return Ok(None);
        }

        match self.poll_delivery(index, &state) {
            Ok(None) => {},
            result => return result,
        }

        if !self.entity_state.notice_outbox.is_empty() {
            return Ok(None);
        }

        self.poll_directives(index, &header_parameters, &remote_entity_configuration_information)
    }

    /// CCSDS 727.0-B-5 - 4.6.4.3 Acknowledged Mode Procedures at the Receiving Entity
    fn poll_directives(&mut self, index: usize, header_parameters: &ProtocolDataUnitHeaderParameters, remote_entity_configuration_information: &RemoteEntityConfigurationInformation<Mib::Address>) -> Result<Option<Step<Mib::Address>>, ProcedureError> {
        let now = self.clock.now();
        let unitdata_transfer_address = remote_entity_configuration_information.unitdata_transfer_address;
        let segment_requests_maximum = ProtocolDataUnitGenerationProcedure.segment_requests_maximum(self.entity_state.transmission_buffer.len(), header_parameters);
        let receiving_transaction = &mut self.entity_state.receiving_transactions[index];

        let state = match &mut receiving_transaction.state {
            Some(state) if !state.is_inhibited() && !state.closing => state,
            _ => return Ok(None),
        };

        if state.negative_acknowledgment_sequence.is_some() && segment_requests_maximum == 0 {
            state.negative_acknowledgment_sequence = None;

            return Err(ProcedureError::TransmissionBufferTooSmall);
        }

        if let Some(negative_acknowledgment_scope) = LostSegmentDetectionProcedure.next_scope(state, &receiving_transaction.received_extents, segment_requests_maximum) {
            let content = ProtocolDataUnitContent::NegativeAcknowledgment {
                negative_acknowledgment_scope,
                received_extents: &receiving_transaction.received_extents,
            };

            return forward(self.entity_state.transmission_buffer, header_parameters, &content, unitdata_transfer_address);
        }

        if state.keep_alive_pending {
            state.keep_alive_pending = false;

            return forward(self.entity_state.transmission_buffer, header_parameters, &ProtocolDataUnitContent::KeepAlive { progress: state.progress }, unitdata_transfer_address);
        }

        if !state.finished_pending {
            return Ok(None);
        }

        state.finished_pending = false;

        if state.transmission_mode == TransmissionMode::Acknowledged {
            PositiveAcknowledgmentProcedure.start(&mut state.positive_acknowledgment, state.condition_code, now, remote_entity_configuration_information.positive_acknowledgment_timer_interval);
        } else {
            state.closing = true;
        }

        let content = ProtocolDataUnitContent::Finished {
            condition_code: state.condition_code,
            delivery_code: state.delivery_code,
            file_status: state.file_status,
            filestore_responses: &receiving_transaction.filestore_responses[..receiving_transaction.filestore_responses_length],
            fault_location: state.fault_location.filter(|_| !is_complete(state.condition_code)),
        };

        forward(self.entity_state.transmission_buffer, header_parameters, &content, unitdata_transfer_address)
    }

    /// CCSDS 727.0-B-5 - 4.11.1.2 Notice of Completion Procedures at the Receiving Entity
    fn poll_delivery(&mut self, index: usize, state: &ReceivingTransactionState) -> Result<Option<Step<Mib::Address>>, ProcedureError> {
        if state.request_outstanding {
            return Ok(None);
        }

        let step = match state.reception_phase {
            ReceptionPhase::Finished => return Ok(None),
            ReceptionPhase::Receiving => {
                if !state.evaluation_pending {
                    return Ok(None);
                }

                if let Err(procedure_error) = self.evaluate(index) {
                    return Err(procedure_error);
                }

                return match self.entity_state.receiving_transactions[index].state {
                    Some(state) if self.entity_state.notice_outbox.is_empty() && state.reception_phase != ReceptionPhase::Receiving => self.poll_delivery(index, &state),
                    _ => Ok(None),
                };
            },
            ReceptionPhase::ComputingChecksum { offset, .. } => {
                let file_size = state.end_of_file.map_or(0, |end_of_file| end_of_file.file_size);
                let remaining_length = usize::try_from(file_size.saturating_sub(offset)).unwrap_or(usize::MAX);

                Step::ReadReceivedFile {
                    index,
                    offset,
                    maximum_length: remaining_length.min(self.entity_state.transmission_buffer.len()),
                }
            },
            ReceptionPhase::CompletingFile => Step::CompleteReceivedFile {
                index,
                file_size: state.end_of_file.map_or(0, |end_of_file| end_of_file.file_size),
            },
            ReceptionPhase::ExecutingFilestoreRequests { index: filestore_request_index } => {
                if state.faulted || self.entity_state.receiving_transactions[index].transaction_metadata.filestore_request(filestore_request_index).is_none() {
                    return self.finish_receiving(index);
                }

                if state.filestore_request_failed {
                    return self.skip_filestore_requests(index, filestore_request_index);
                }

                Step::ExecuteFilestoreRequest { index, filestore_request_index }
            },
        };

        if let Some(state) = self.receiving_state(index) {
            state.request_outstanding = true;
        }

        Ok(Some(step))
    }

    /// CCSDS 727.0-B-5 - 4.9.5 Filestore Procedures
    fn skip_filestore_requests(&mut self, index: usize, filestore_request_index: usize) -> Result<Option<Step<Mib::Address>>, ProcedureError> {
        let mut filestore_request_index = filestore_request_index;

        while self.entity_state.receiving_transactions[index].transaction_metadata.filestore_request(filestore_request_index).is_some() {
            let result = FilestoreProcedure.record(&mut self.entity_state.receiving_transactions[index], filestore_request_index, StatusCode::NotPerformed, &[]);

            filestore_request_index += 1;

            if let Some(state) = self.receiving_state(index) {
                state.reception_phase = ReceptionPhase::ExecutingFilestoreRequests { index: filestore_request_index };
            }

            if let Err(procedure_error) = result {
                return Err(procedure_error);
            }
        }

        self.finish_receiving(index)
    }

    /// CCSDS 727.0-B-5 - 4.11.1.2 Notice of Completion Procedures at the Receiving Entity
    fn finish_receiving(&mut self, index: usize) -> Result<Option<Step<Mib::Address>>, ProcedureError> {
        if let Some(state) = self.receiving_state(index) {
            NoticeOfCompletionProcedure.complete_receiving(state);
        }

        match self.notify_transaction_finished(index) {
            Ok(()) => Ok(None),
            Err(procedure_error) => Err(procedure_error),
        }
    }

    /// CCSDS 727.0-B-5 - 4.11.1.2.2 Notice of Completion Procedures at the Receiving Entity
    fn notify_transaction_finished(&mut self, index: usize) -> Result<(), ProcedureError> {
        if !self.management_information_base.local_entity_configuration_information().transaction_finished_indication_required_when_acting_as_receiving_entity {
            return Ok(());
        }

        let state = match self.entity_state.receiving_transactions[index].state {
            Some(state) => state,
            None => return Ok(()),
        };

        self.push(Notice::TransactionFinishedAtReceivingEntity {
            receiving_transaction_index: index,
            transaction_identifier: state.transaction_identifier,
            status_report: ReportProcedure.report_receiving(&state),
            condition_code: state.condition_code,
            file_status: state.file_status,
            delivery_code: state.delivery_code,
        })
    }

    /// CCSDS 727.0-B-5 - 4.8 Fault Handling Procedures
    fn declare_receiving_fault(&mut self, index: usize, condition_code: ConditionCode) -> Result<HandlerCode, ProcedureError> {
        let default_fault_handlers = self.management_information_base.local_entity_configuration_information().default_fault_handlers;
        let receiving_transaction = &mut self.entity_state.receiving_transactions[index];

        let state = match &mut receiving_transaction.state {
            Some(state) if !state.closing => state,
            _ => return Ok(HandlerCode::AbandonTransaction),
        };

        let handler_code = if state.canceled {
            HandlerCode::AbandonTransaction
        } else {
            FaultHandlingProcedure.select(&default_fault_handlers, &receiving_transaction.transaction_metadata, condition_code)
        };

        state.faulted = true;

        let transaction_identifier = state.transaction_identifier;
        let progress = state.progress;

        if let Err(procedure_error) = self.push(Notice::FaultLog(FaultLogEntry {
            transaction_identifier,
            condition_code,
            handler_code,
        })) {
            return Err(procedure_error);
        }

        let result = match handler_code {
            HandlerCode::IssueNoticeOfCancellation | HandlerCode::Reserved(_) => self.cancel_receiving(index, condition_code),
            HandlerCode::IssueNoticeOfSuspension => self.suspend_receiving(index, condition_code),
            HandlerCode::IgnoreError => self.push(Notice::Fault {
                transaction_identifier,
                condition_code,
                progress,
            }),
            HandlerCode::AbandonTransaction => self.abandon_receiving(index, condition_code),
        };

        match result {
            Ok(()) => Ok(handler_code),
            Err(procedure_error) => Err(procedure_error),
        }
    }

    /// CCSDS 727.0-B-5 - 4.8.2 Fault Handling Procedures
    pub(crate) fn abandon_receiving(&mut self, index: usize, condition_code: ConditionCode) -> Result<(), ProcedureError> {
        match self.entity_state.receiving_transactions[index].state {
            Some(state) if !state.closing => {},
            _ => return Ok(()),
        }

        if let Err(procedure_error) = self.dispose(index, condition_code) {
            return Err(procedure_error);
        }

        let state = match self.receiving_state(index) {
            Some(state) => state,
            None => return Ok(()),
        };

        state.disposition_pending |= !state.is_finished();
        state.terminate();
        state.finished_pending = false;
        state.closing = true;

        let notice = Notice::Abandoned {
            transaction_identifier: state.transaction_identifier,
            condition_code,
            progress: state.progress,
        };

        self.push(notice)
    }

    /// CCSDS 727.0-B-5 - 4.11.1.2.2 Notice of Completion Procedures at the Receiving Entity
    fn dispose(&mut self, index: usize, condition_code: ConditionCode) -> Result<(), ProcedureError> {
        let state = match self.entity_state.receiving_transactions[index].state {
            Some(state) if !state.is_finished() => state,
            _ => return Ok(()),
        };

        let disposition_of_incomplete_received_file = match self.remote_entity_configuration_information(state.transaction_identifier.source_entity_identifier) {
            Ok(remote_entity_configuration_information) => remote_entity_configuration_information.disposition_of_incomplete_received_file,
            Err(procedure_error) => return Err(procedure_error),
        };

        let file_status = match disposition_of_incomplete_received_file {
            _ if condition_code == ConditionCode::FilestoreRejection => FileStatus::DiscardedDueToFilestoreRejection,
            _ if state.progress == 0 => FileStatus::Unreported,
            DispositionOfIncompleteReceivedFile::Discard => FileStatus::DiscardedDeliberately,
            DispositionOfIncompleteReceivedFile::Retain => FileStatus::RetainedInFilestoreSuccessfully,
        };

        if let Some(state) = self.receiving_state(index) {
            state.file_status = file_status;
            state.delivery_code = DeliveryCode::DataIncomplete;
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.11.2.3 Notice of Cancellation Procedures at the Receiving Entity
    pub(crate) fn cancel_receiving(&mut self, index: usize, condition_code: ConditionCode) -> Result<(), ProcedureError> {
        let local_entity_identifier = self.local_entity_identifier();

        match self.entity_state.receiving_transactions[index].state {
            Some(state) if !state.canceled && !state.closing && (condition_code != ConditionCode::CancelRequestReceived || !state.is_finished()) => {},
            _ => return Ok(()),
        }

        if let Err(procedure_error) = self.dispose(index, condition_code) {
            return Err(procedure_error);
        }

        if let Some(state) = self.receiving_state(index) {
            NoticeOfCancellationProcedure.cancel_receiving(state, condition_code, local_entity_identifier);
        }

        self.notify_transaction_finished(index)
    }

    /// CCSDS 727.0-B-5 - 4.6.6.1 Cancel Response Procedures at the Receiving Entity
    fn cancel_by_sending_entity(&mut self, index: usize, condition_code: ConditionCode, fault_location: Option<u64>) -> Result<(), ProcedureError> {
        if let Err(procedure_error) = self.dispose(index, condition_code) {
            return Err(procedure_error);
        }

        if let Some(state) = self.receiving_state(index) {
            NoticeOfCompletionProcedure.cancel_receiving(state, condition_code, fault_location);
        }

        self.notify_transaction_finished(index)
    }

    /// CCSDS 727.0-B-5 - 4.11.2.7 Notice of Suspension Procedures at the Receiving Entity
    pub(crate) fn suspend_receiving(&mut self, index: usize, condition_code: ConditionCode) -> Result<(), ProcedureError> {
        let now = self.clock.now();

        let transaction_identifier = match self.receiving_state(index) {
            Some(state) if !state.canceled && !state.closing => {
                if !NoticeOfSuspensionProcedure.suspend_receiving(state, now) {
                    return Ok(());
                }

                state.transaction_identifier
            },
            _ => return Ok(()),
        };

        if !self.management_information_base.local_entity_configuration_information().suspended_indication_required_when_acting_as_receiving_entity {
            return Ok(());
        }

        self.push(Notice::Suspended { transaction_identifier, condition_code })
    }

    /// CCSDS 727.0-B-5 - 4.6.7.3 Resume Procedures at the Receiving Entity
    pub(crate) fn resume_receiving(&mut self, index: usize) -> Result<(), ProcedureError> {
        let now = self.clock.now();

        let state = match self.receiving_state(index) {
            Some(state) => state,
            None => return Ok(()),
        };

        if !ResumeProcedure.resume_receiving(state, now) {
            return Ok(());
        }

        state.evaluation_pending |= state.end_of_file.is_some() && state.reception_phase == ReceptionPhase::Receiving;

        let notice = Notice::Resumed {
            transaction_identifier: state.transaction_identifier,
            progress: state.progress,
        };

        if !self.management_information_base.local_entity_configuration_information().resumed_indication_required_when_acting_as_receiving_entity {
            return Ok(());
        }

        self.push(notice)
    }

    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    pub(crate) fn expire_receiving_timers(&mut self, index: usize, now: Duration) -> Result<(), ProcedureError> {
        let source_entity_identifier = match self.entity_state.receiving_transactions[index].state {
            Some(state) if !state.closing => state.transaction_identifier.source_entity_identifier,
            _ => return Ok(()),
        };

        let remote_entity_configuration_information = match self.remote_entity_configuration_information(source_entity_identifier) {
            Ok(remote_entity_configuration_information) => remote_entity_configuration_information,
            Err(procedure_error) => return Err(procedure_error),
        };

        let state = match &mut self.entity_state.receiving_transactions[index].state {
            Some(state) => state,
            None => return Ok(()),
        };

        let is_expired = |timer: Option<Timer>| timer.is_some_and(|timer| timer.is_expired(now));

        if is_expired(state.keep_alive_timer) {
            KeepAliveProcedure.request(state);
            state.keep_alive_timer = remote_entity_configuration_information.keep_alive_interval.map(|keep_alive_interval| Timer::start(now, keep_alive_interval));
        }

        if is_expired(state.check_timer) {
            state.check_timer = None;
            state.check_timer_expirations += 1;
            state.evaluation_pending = true;
        }

        let negative_acknowledgment_timer_expired = is_expired(state.negative_acknowledgment_timer);
        let inactivity_detected = InactivityMonitorProcedure.expire(&mut state.inactivity_timer, now);

        match PositiveAcknowledgmentProcedure.expire(&mut state.positive_acknowledgment, now, remote_entity_configuration_information.positive_acknowledgment_timer_expiration_limit) {
            Some(PositiveAcknowledgmentExpiration::Reissue) => state.finished_pending = true,
            Some(PositiveAcknowledgmentExpiration::LimitReached) => {
                if let Err(procedure_error) = self.declare_receiving_fault(index, ConditionCode::PositiveAcknowledgmentLimitReached) {
                    return Err(procedure_error);
                }

                if let Some(state) = self.receiving_state(index)
                    && !state.closing
                {
                    state.finished_pending = true;
                }
            },
            None => {},
        }

        if negative_acknowledgment_timer_expired
            && let Err(procedure_error) = self.expire_negative_acknowledgment_timer(index, remote_entity_configuration_information.negative_acknowledgment_timer_expiration_limit)
        {
            return Err(procedure_error);
        }

        if inactivity_detected {
            if let Err(procedure_error) = self.declare_receiving_fault(index, ConditionCode::InactivityDetected) {
                return Err(procedure_error);
            }

            return self.monitor_receiving(index);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.6.4.7 NAK Limit
    fn expire_negative_acknowledgment_timer(&mut self, index: usize, negative_acknowledgment_timer_expiration_limit: u64) -> Result<(), ProcedureError> {
        let receiving_transaction = &mut self.entity_state.receiving_transactions[index];

        let state = match &mut receiving_transaction.state {
            Some(state) if !state.is_finished() => state,
            _ => return Ok(()),
        };

        state.negative_acknowledgment_timer = None;

        if !LostSegmentDetectionProcedure.is_missing(state, &receiving_transaction.received_extents) {
            return Ok(());
        }

        state.negative_acknowledgment_expirations += 1;

        if state.negative_acknowledgment_expirations >= negative_acknowledgment_timer_expiration_limit {
            state.negative_acknowledgment_expirations = 0;

            if let Err(procedure_error) = self.declare_receiving_fault(index, ConditionCode::NakLimitReached) {
                return Err(procedure_error);
            }
        }

        if let Some(state) = self.receiving_state(index)
            && !state.is_finished()
        {
            LostSegmentDetectionProcedure.issue(state, true);
        }

        self.start_negative_acknowledgment_timer(index)
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::resume_request::ResumeRequest;
    use crate::service::cfdp_service::suspend_request::SuspendRequest;
    use crate::service::test_support::Event;
    use crate::service::test_support::exchange;
    use crate::service::test_support::file_request;
    use crate::service::test_support::forward;
    use crate::service::test_support::put;
    use crate::service::test_support::request;
    use crate::service::test_support::test_node;

    #[test]
    fn omits_each_indication_unless_required() {
        for required in [true, false] {
            test_node!(sender, 1);
            test_node!(receiver, 2);

            receiver.entity.management_information_base.local.end_of_file_received_indication_required = required;
            receiver.entity.management_information_base.local.file_segment_received_indication_required = required;
            receiver.entity.management_information_base.local.transaction_finished_indication_required_when_acting_as_receiving_entity = required;

            put(&mut sender, file_request(TransmissionMode::Acknowledged));
            exchange(&mut sender, &mut receiver, |_| false);

            assert_eq!(receiver.contains(Event::EndOfFileReceived), required);
            assert_eq!(receiver.events().any(|event| matches!(event, Event::FileSegmentReceived { .. })), required);
            assert_eq!(receiver.finished().is_some(), required);
            assert!(receiver.is_idle());
        }
    }

    #[test]
    fn omits_suspension_indications_unless_required() {
        for required in [true, false] {
            test_node!(sender, 1);
            test_node!(receiver, 2);

            receiver.entity.management_information_base.local.suspended_indication_required_when_acting_as_receiving_entity = required;
            receiver.entity.management_information_base.local.resumed_indication_required_when_acting_as_receiving_entity = required;

            let transaction_identifier: TransactionIdentifier = put(&mut sender, file_request(TransmissionMode::Acknowledged));

            sender.protocol_data_unit_count = 2;

            forward(&mut sender, &mut receiver, |_| false);

            assert_eq!(request!(receiver.suspend_request(SuspendRequest::new(transaction_identifier))), Ok(()));
            assert_eq!(request!(receiver.resume_request(ResumeRequest::new(transaction_identifier))), Ok(()));
            assert_eq!(receiver.events().any(|event| matches!(event, Event::Suspended(_))), required);
            assert_eq!(receiver.events().any(|event| matches!(event, Event::Resumed(_))), required);
        }
    }
}
