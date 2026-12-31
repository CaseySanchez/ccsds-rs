use core::time::Duration;

use crate::function::ProcedureError;
use crate::function::checksum_procedure::checksum_procedure::CHECKSUM_TYPE_MODULAR;
use crate::function::checksum_procedure::checksum_procedure::ChecksumProcedure;
use crate::function::fault_handling_procedure::fault_handling_procedure::FaultHandlingProcedure;
use crate::function::inactivity_monitor_procedure::inactivity_monitor_procedure::InactivityMonitorProcedure;
use crate::function::keep_alive_procedure::keep_alive_procedure::KeepAliveProcedure;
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
use crate::function::transaction::sending_transaction::SendingTransactionState;
use crate::function::transaction::sending_transaction::SourceFile;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DirectiveCodeOfAcknowledgedProtocolDataUnit;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::acknowledgment::Acknowledgment;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::finished::Finished;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::negative_acknowledgment::NegativeAcknowledgment;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::Direction;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::VERSION;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
use crate::service::cfdp_service::TransactionIdentifier;
use crate::service::cfdp_service::put_request::PutRequest;
use crate::service::entity::Clock;
use crate::service::entity::Step;
use crate::service::entity::entity::Entity;
use crate::service::entity::entity::ReceivedHeader;
use crate::service::entity::entity::Work;
use crate::service::entity::entity::forward;
use crate::service::entity::entity::is_complete;

impl<'s, Mib: ManagementInformationBase, EntityClock: Clock> Entity<'s, Mib, EntityClock> {
    /// CCSDS 727.0-B-5 - 4.3 Put Procedures
    pub(crate) fn initiate(&mut self, put_request: &PutRequest<'_>) -> Result<(), ProcedureError> {
        let local_entity_identifier = self.local_entity_identifier();
        let destination_entity_identifier = put_request.destination_entity_identifier;

        let remote_entity_configuration_information = match self.remote_entity_configuration_information(destination_entity_identifier) {
            Ok(remote_entity_configuration_information) => remote_entity_configuration_information,
            Err(procedure_error) => return Err(procedure_error),
        };

        if remote_entity_configuration_information.protocol_version_number != VERSION {
            return Err(ProcedureError::UnsupportedProtocolVersion);
        }

        let index = match self.entity_state.sending_transactions.iter().position(|sending_transaction| sending_transaction.state.is_none()) {
            Some(index) => index,
            None => return Err(ProcedureError::SendingTransactionPoolFull),
        };

        if let Err(transaction_error) = self.entity_state.sending_transactions[index].transaction_metadata.store_put_request(put_request) {
            return Err(ProcedureError::TransactionError(transaction_error));
        }

        let transmission_mode = put_request.transmission_mode.unwrap_or(remote_entity_configuration_information.default_transmission_mode);
        let segmentation_control = put_request.segmentation_control.unwrap_or(SegmentationControl::RecordBoundariesNotPreserved);

        let header_parameters = self.header_parameters(
            Direction::TowardFileReceiver,
            transmission_mode,
            LargeFileFlag::LargeFile,
            TransactionIdentifier::new(local_entity_identifier, self.next_transaction_sequence_number()),
            destination_entity_identifier,
            &remote_entity_configuration_information,
        );

        if let Err(procedure_error) = self.validate_transmission_buffer(index, &header_parameters, &remote_entity_configuration_information) {
            self.entity_state.sending_transactions[index].close();

            return Err(procedure_error);
        }

        let mut transaction_identifier = self.transaction_start_notification_procedure.issue(local_entity_identifier);

        while self.sending_transaction_index(transaction_identifier).is_some() {
            transaction_identifier = self.transaction_start_notification_procedure.issue(local_entity_identifier);
        }

        let checksum_type = remote_entity_configuration_information.default_type_of_checksum;
        let checksum_type_available = ChecksumProcedure.is_available(checksum_type);
        let file_present = put_request.source_file_name.is_some();

        self.entity_state.sending_transactions[index].state = Some(SendingTransactionState {
            transaction_identifier,
            destination_entity_identifier,
            transmission_mode,
            segmentation_control,
            closure_requested: put_request.closure_requested.unwrap_or(remote_entity_configuration_information.transaction_closure_requested),
            checksum_type: if checksum_type_available { checksum_type } else { CHECKSUM_TYPE_MODULAR },
            source_file: if file_present { SourceFile::Unopened } else { SourceFile::Absent },
            large_file_flag: LargeFileFlag::SmallFile,
            file_size: Some(0),
            metadata_pending: true,
            progress: 0,
            file_data_sent: !file_present,
            outstanding_read: None,
            file_checksum: 0,
            end_of_file_condition_code: Some(ConditionCode::NoError),
            end_of_file_pending: true,
            canceled: false,
            suspended: false,
            frozen: !self.remote_entity_state(destination_entity_identifier).transmission_opportunity,
            positive_acknowledgment: None,
            check_timer: None,
            inactivity_timer: None,
            finished_acknowledgment: None,
            prompt: None,
            closing: false,
        });

        if let Err(procedure_error) = self.push(Notice::Transaction { transaction_identifier }) {
            return Err(procedure_error);
        }

        if checksum_type_available {
            return Ok(());
        }

        self.declare_sending_fault(index, ConditionCode::UnsupportedChecksumType)
    }

    /// CCSDS 727.0-B-5 - 4.6.1.1.3 Copy File Procedures at the Sending Entity
    fn validate_transmission_buffer(&self, index: usize, header_parameters: &ProtocolDataUnitHeaderParameters, remote_entity_configuration_information: &RemoteEntityConfigurationInformation<Mib::Address>) -> Result<(), ProcedureError> {
        let transaction_metadata = &self.entity_state.sending_transactions[index].transaction_metadata;

        let metadata = ProtocolDataUnitContent::Metadata {
            closure_requested: ClosureRequested::NotRequested,
            checksum_type: CHECKSUM_TYPE_MODULAR,
            file_size: 0,
            source_file_name: transaction_metadata.source_file_name().unwrap_or_default(),
            destination_file_name: transaction_metadata.destination_file_name().unwrap_or_default(),
            options: transaction_metadata.options().buffer(),
        };
        let end_of_file = ProtocolDataUnitContent::EndOfFile {
            condition_code: ConditionCode::CancelRequestReceived,
            file_checksum: 0,
            file_size: 0,
            fault_location: Some(0),
        };

        let metadata_length = ProtocolDataUnitGenerationProcedure.protocol_data_unit_length(header_parameters, &metadata);
        let end_of_file_length = ProtocolDataUnitGenerationProcedure.protocol_data_unit_length(header_parameters, &end_of_file);

        if metadata_length.max(end_of_file_length) > self.entity_state.transmission_buffer.len() {
            return Err(ProcedureError::TransmissionBufferTooSmall);
        }

        if transaction_metadata.source_file_name().is_none() {
            return Ok(());
        }

        if remote_entity_configuration_information.maximum_file_segment_length == 0 {
            return Err(ProcedureError::InvalidTransactionParameter);
        }

        if self.maximum_file_data_length(header_parameters) == 0 {
            return Err(ProcedureError::TransmissionBufferTooSmall);
        }

        Ok(())
    }

    /// Returns the largest sum of the lengths of the segment metadata and the file data of a File Data PDU.
    fn maximum_file_data_length(&self, header_parameters: &ProtocolDataUnitHeaderParameters) -> usize {
        let content = ProtocolDataUnitContent::FileData {
            segmentation_control: SegmentationControl::RecordBoundariesPreserved,
            record_continuation_state: RecordContinuationState::NeitherStartNorEnd,
            segment_metadata: &[],
            offset: 0,
            file_data: &[],
        };

        let maximum_protocol_data_unit_length = self.entity_state.transmission_buffer.len().min(header_parameters.header_length() + usize::from(u16::MAX));

        maximum_protocol_data_unit_length.saturating_sub(ProtocolDataUnitGenerationProcedure.protocol_data_unit_length(header_parameters, &content))
    }

    #[allow(clippy::type_complexity)]
    fn sending_header_parameters(&self, state: &SendingTransactionState) -> Result<(ProtocolDataUnitHeaderParameters, RemoteEntityConfigurationInformation<Mib::Address>), ProcedureError> {
        match self.remote_entity_configuration_information(state.destination_entity_identifier) {
            Ok(remote_entity_configuration_information) => Ok((
                self.header_parameters(
                    Direction::TowardFileReceiver,
                    state.transmission_mode,
                    state.large_file_flag,
                    state.transaction_identifier,
                    state.destination_entity_identifier,
                    &remote_entity_configuration_information,
                ),
                remote_entity_configuration_information,
            )),
            Err(procedure_error) => Err(procedure_error),
        }
    }

    /// CCSDS 727.0-B-5 - 4.6.1.1 Copy File Procedures at the Sending Entity
    pub(crate) fn poll_sending(&mut self, index: usize) -> Result<Option<Step<Mib::Address>>, ProcedureError> {
        let mut state = match self.entity_state.sending_transactions[index].state {
            Some(state) => state,
            None => return Ok(None),
        };

        if state.finished_acknowledgment.is_none() && (state.closing || state.is_inhibited()) {
            return Ok(None);
        }

        let (header_parameters, remote_entity_configuration_information) = match self.sending_header_parameters(&state) {
            Ok(parameters) => parameters,
            Err(procedure_error) => return Err(procedure_error),
        };

        let unitdata_transfer_address = remote_entity_configuration_information.unitdata_transfer_address;

        if let Some(condition_code) = state.finished_acknowledgment.take() {
            self.entity_state.sending_transactions[index].state = Some(state);

            let content = ProtocolDataUnitContent::Acknowledgment {
                directive_code_of_acknowledged_protocol_data_unit: DirectiveCodeOfAcknowledgedProtocolDataUnit::Finished,
                condition_code,
                transaction_status: if state.closing { TransactionStatus::Terminated } else { TransactionStatus::Active },
            };

            return forward(self.entity_state.transmission_buffer, &header_parameters, &content, unitdata_transfer_address);
        }

        if !state.canceled {
            match state.source_file {
                SourceFile::Unopened => {
                    state.source_file = SourceFile::Opening;
                    self.entity_state.sending_transactions[index].state = Some(state);

                    return Ok(Some(Step::OpenSourceFile { index }));
                },
                SourceFile::Opening => return Ok(None),
                SourceFile::Absent | SourceFile::Open => {},
            }
        }

        if state.metadata_pending {
            state.metadata_pending = false;
            self.entity_state.sending_transactions[index].state = Some(state);

            let transaction_metadata = &self.entity_state.sending_transactions[index].transaction_metadata;

            let content = ProtocolDataUnitContent::Metadata {
                closure_requested: state.closure_requested,
                checksum_type: state.checksum_type,
                file_size: state.file_size.unwrap_or(0),
                source_file_name: transaction_metadata.source_file_name().unwrap_or_default(),
                destination_file_name: transaction_metadata.destination_file_name().unwrap_or_default(),
                options: transaction_metadata.options().buffer(),
            };

            return forward(self.entity_state.transmission_buffer, &header_parameters, &content, unitdata_transfer_address);
        }

        if state.outstanding_read.is_none() && !state.canceled {
            let retransmission_extent = self.entity_state.sending_transactions[index].retransmission_extents.extents().first().copied();

            let extent = match (retransmission_extent, state.file_data_sent) {
                (Some(retransmission_extent), _) => Some(retransmission_extent),
                (None, false) => Some(Extent::new(state.progress, state.file_size.unwrap_or(u64::MAX))),
                (None, true) => None,
            };

            if let Some(extent) = extent {
                let remaining_length = usize::try_from(extent.end.saturating_sub(extent.start)).unwrap_or(usize::MAX);
                let maximum_length = self.maximum_file_data_length(&header_parameters).min(remote_entity_configuration_information.maximum_file_segment_length).min(remaining_length);

                state.outstanding_read = Some(extent.start);
                self.entity_state.sending_transactions[index].state = Some(state);

                return Ok(Some(Step::ReadSourceFile {
                    index,
                    offset: extent.start,
                    maximum_length,
                }));
            }
        }

        if state.end_of_file_pending && state.file_data_sent {
            return self.transmit_end_of_file(index, state, &header_parameters, &remote_entity_configuration_information);
        }

        if let Some(response_required) = state.prompt.take() {
            self.entity_state.sending_transactions[index].state = Some(state);

            return forward(self.entity_state.transmission_buffer, &header_parameters, &ProtocolDataUnitContent::Prompt { response_required }, unitdata_transfer_address);
        }

        Ok(None)
    }

    /// CCSDS 727.0-B-5 - 4.6.1.1.9 Copy File Procedures at the Sending Entity
    fn transmit_end_of_file(&mut self, index: usize, mut state: SendingTransactionState, header_parameters: &ProtocolDataUnitHeaderParameters, remote_entity_configuration_information: &RemoteEntityConfigurationInformation<Mib::Address>) -> Result<Option<Step<Mib::Address>>, ProcedureError> {
        let now = self.clock.now();
        let local_entity_configuration_information = self.management_information_base.local_entity_configuration_information();
        let condition_code = state.end_of_file_condition_code.unwrap_or(ConditionCode::NoError);
        let initial_transmission = state.positive_acknowledgment.is_none();

        let content = ProtocolDataUnitContent::EndOfFile {
            condition_code,
            file_checksum: state.file_checksum,
            file_size: state.progress,
            fault_location: if condition_code == ConditionCode::NoError { None } else { Some(local_entity_configuration_information.local_entity_identifier) },
        };
        let result = forward(self.entity_state.transmission_buffer, header_parameters, &content, remote_entity_configuration_information.unitdata_transfer_address);

        state.end_of_file_pending = false;

        if state.transmission_mode == TransmissionMode::Acknowledged {
            PositiveAcknowledgmentProcedure.start(&mut state.positive_acknowledgment, condition_code, now, remote_entity_configuration_information.positive_acknowledgment_timer_interval);
        }

        self.entity_state.sending_transactions[index].state = Some(state);

        if !state.canceled
            && initial_transmission
            && local_entity_configuration_information.end_of_file_sent_indication_required
            && let Err(procedure_error) = self.push(Notice::EndOfFileSent {
                transaction_identifier: state.transaction_identifier,
            })
        {
            return Err(procedure_error);
        }

        if state.transmission_mode == TransmissionMode::Acknowledged {
            return result;
        }

        if state.canceled {
            self.close_sending(index);

            return result;
        }

        if state.closure_requested == ClosureRequested::Requested {
            state.check_timer = Some(Timer::start(now, self.management_information_base.check_timer_interval(state.destination_entity_identifier)));
            self.entity_state.sending_transactions[index].state = Some(state);

            return result;
        }

        match self.complete_sending(index, ConditionCode::NoError, FileStatus::Unreported, DeliveryCode::DataIncomplete) {
            Ok(()) => result,
            Err(procedure_error) => Err(procedure_error),
        }
    }

    /// CCSDS 727.0-B-5 - 4.6.1.1.5 Copy File Procedures at the Sending Entity
    pub(crate) fn transmit_file_data(&mut self, work: &Work<'_>) -> Result<Option<Step<Mib::Address>>, ProcedureError> {
        let (transaction_identifier, offset, file_data, record_continuation_state, segment_metadata, end_of_file) = match work {
            Work::SourceFileRead {
                transaction_identifier,
                offset,
                file_data,
                record_continuation_state,
                segment_metadata,
                end_of_file,
            } => (*transaction_identifier, *offset, *file_data, *record_continuation_state, *segment_metadata, *end_of_file),
            _ => return Ok(None),
        };

        let index = match self.sending_transaction_index(transaction_identifier) {
            Some(index) => index,
            None => return Ok(None),
        };

        let mut state = match self.entity_state.sending_transactions[index].state {
            Some(state) if state.outstanding_read == Some(offset) => state,
            _ => return Ok(None),
        };

        state.outstanding_read = None;
        self.entity_state.sending_transactions[index].state = Some(state);

        if state.is_inhibited() {
            return Ok(None);
        }

        let initial_transmission = offset == state.progress && !state.file_data_sent;

        if file_data.is_empty() {
            if initial_transmission {
                state.file_data_sent = end_of_file;
                self.entity_state.sending_transactions[index].state = Some(state);
            } else {
                self.entity_state.sending_transactions[index].retransmission_extents.remove_first(u64::MAX);
            }

            return Ok(None);
        }

        let (header_parameters, remote_entity_configuration_information) = match self.sending_header_parameters(&state) {
            Ok(parameters) => parameters,
            Err(procedure_error) => return Err(procedure_error),
        };

        let content = ProtocolDataUnitContent::FileData {
            segmentation_control: state.segmentation_control,
            record_continuation_state: match state.segmentation_control {
                SegmentationControl::RecordBoundariesNotPreserved => RecordContinuationState::NeitherStartNorEnd,
                SegmentationControl::RecordBoundariesPreserved => record_continuation_state,
            },
            segment_metadata,
            offset,
            file_data,
        };

        let step = match forward(self.entity_state.transmission_buffer, &header_parameters, &content, remote_entity_configuration_information.unitdata_transfer_address) {
            Ok(step) => step,
            Err(procedure_error) => return Err(procedure_error),
        };

        let file_data_length = file_data.len() as u64;

        if initial_transmission {
            state.file_checksum = ChecksumProcedure.compute(state.checksum_type, state.file_checksum, offset, file_data);
            state.progress = offset + file_data_length;
            state.file_data_sent = end_of_file || state.file_size.is_some_and(|file_size| state.progress >= file_size);
        } else {
            let retransmission_extents = &mut self.entity_state.sending_transactions[index].retransmission_extents;

            if retransmission_extents.extents().first().is_some_and(|extent| extent.start == offset) {
                retransmission_extents.remove_first(file_data_length);
            }
        }

        self.entity_state.sending_transactions[index].state = Some(state);

        Ok(step)
    }

    /// CCSDS 727.0-B-5 - 4.6.1.1.8 Copy File Procedures at the Sending Entity
    pub(crate) fn open_source_file(&mut self, transaction_identifier: TransactionIdentifier, file_size: Option<u64>, record_structure_observable: bool) -> Result<(), ProcedureError> {
        let index = match self.sending_transaction_index(transaction_identifier) {
            Some(index) => index,
            None => return Ok(()),
        };

        let state = match &mut self.entity_state.sending_transactions[index].state {
            Some(state) if state.source_file == SourceFile::Opening && !state.canceled && !state.closing => state,
            _ => return Ok(()),
        };

        state.source_file = SourceFile::Open;
        state.file_size = file_size;
        state.file_data_sent = file_size == Some(0);
        state.large_file_flag = match file_size {
            Some(file_size) if file_size <= u64::from(u32::MAX) => LargeFileFlag::SmallFile,
            _ => LargeFileFlag::LargeFile,
        };

        if record_structure_observable {
            return Ok(());
        }

        self.declare_sending_fault(index, ConditionCode::InvalidFileStructure)
    }

    /// CCSDS 727.0-B-5 - 4.8 Fault Handling Procedures
    pub(crate) fn reject_source_file(&mut self, transaction_identifier: TransactionIdentifier) -> Result<(), ProcedureError> {
        let index = match self.sending_transaction_index(transaction_identifier) {
            Some(index) => index,
            None => return Ok(()),
        };

        match &mut self.entity_state.sending_transactions[index].state {
            Some(state) if (state.source_file == SourceFile::Opening || state.outstanding_read.is_some()) && !state.canceled && !state.closing => state.outstanding_read = None,
            _ => return Ok(()),
        }

        if let Err(procedure_error) = self.declare_sending_fault(index, ConditionCode::FilestoreRejection) {
            return Err(procedure_error);
        }

        let sending_transaction = &mut self.entity_state.sending_transactions[index];

        let state = match &mut sending_transaction.state {
            Some(state) if !state.canceled && !state.closing => state,
            _ => return Ok(()),
        };

        if !state.suspended {
            state.source_file = SourceFile::Open;
            state.file_data_sent = true;
            sending_transaction.retransmission_extents.clear();
        } else if state.source_file == SourceFile::Opening {
            state.source_file = SourceFile::Unopened;
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.8 Fault Handling Procedures
    pub(crate) fn declare_sending_fault(&mut self, index: usize, condition_code: ConditionCode) -> Result<(), ProcedureError> {
        let sending_transaction = &self.entity_state.sending_transactions[index];

        let state = match sending_transaction.state {
            Some(state) if !state.closing => state,
            _ => return Ok(()),
        };

        let default_fault_handlers = self.management_information_base.local_entity_configuration_information().default_fault_handlers;

        let handler_code = if state.canceled {
            HandlerCode::AbandonTransaction
        } else {
            FaultHandlingProcedure.select(&default_fault_handlers, &sending_transaction.transaction_metadata, condition_code)
        };

        if let Err(procedure_error) = self.push(Notice::FaultLog(FaultLogEntry {
            transaction_identifier: state.transaction_identifier,
            condition_code,
            handler_code,
        })) {
            return Err(procedure_error);
        }

        match handler_code {
            HandlerCode::IssueNoticeOfCancellation | HandlerCode::Reserved(_) => self.cancel_sending(index, condition_code),
            HandlerCode::IssueNoticeOfSuspension => self.suspend_sending(index, condition_code),
            HandlerCode::IgnoreError => self.push(Notice::Fault {
                transaction_identifier: state.transaction_identifier,
                condition_code,
                progress: state.progress,
            }),
            HandlerCode::AbandonTransaction => self.abandon_sending(index, condition_code),
        }
    }

    /// CCSDS 727.0-B-5 - 4.8 Fault Handling Procedures
    pub(crate) fn abandon_sending(&mut self, index: usize, condition_code: ConditionCode) -> Result<(), ProcedureError> {
        let state = match self.entity_state.sending_transactions[index].state {
            Some(state) if !state.closing => state,
            _ => return Ok(()),
        };

        self.close_sending(index);

        self.push(Notice::Abandoned {
            transaction_identifier: state.transaction_identifier,
            condition_code,
            progress: state.progress,
        })
    }

    /// CCSDS 727.0-B-5 - 4.11.1.1 Notice of Completion Procedures at the Sending Entity
    fn close_sending(&mut self, index: usize) {
        let sending_transaction = &mut self.entity_state.sending_transactions[index];

        if let Some(state) = &mut sending_transaction.state {
            NoticeOfCompletionProcedure.complete_sending(state, &mut sending_transaction.retransmission_extents);
        }
    }

    /// CCSDS 727.0-B-5 - 4.11.1.1 Notice of Completion Procedures at the Sending Entity
    fn complete_sending(&mut self, index: usize, condition_code: ConditionCode, file_status: FileStatus, delivery_code: DeliveryCode) -> Result<(), ProcedureError> {
        self.close_sending(index);

        let state = match &mut self.entity_state.sending_transactions[index].state {
            Some(state) => state,
            None => return Ok(()),
        };

        state.canceled |= !is_complete(condition_code);

        let notice = Notice::TransactionFinishedAtSendingEntity {
            transaction_identifier: state.transaction_identifier,
            status_report: ReportProcedure.report_sending(state),
            condition_code,
            file_status,
            delivery_code,
        };

        self.push(notice)
    }

    /// CCSDS 727.0-B-5 - 4.11.2.2 Notice of Cancellation Procedures at the Sending Entity
    pub(crate) fn cancel_sending(&mut self, index: usize, condition_code: ConditionCode) -> Result<(), ProcedureError> {
        let sending_transaction = &mut self.entity_state.sending_transactions[index];

        let state = match &mut sending_transaction.state {
            Some(state) if !state.canceled && !state.closing => state,
            _ => return Ok(()),
        };

        NoticeOfCancellationProcedure.cancel_sending(state, condition_code);
        sending_transaction.retransmission_extents.clear();

        let notice = Notice::TransactionFinishedAtSendingEntity {
            transaction_identifier: state.transaction_identifier,
            status_report: ReportProcedure.report_sending(state),
            condition_code,
            file_status: FileStatus::Unreported,
            delivery_code: DeliveryCode::DataIncomplete,
        };

        self.push(notice)
    }

    /// CCSDS 727.0-B-5 - 4.11.2.6 Notice of Suspension Procedures at the Sending Entity
    pub(crate) fn suspend_sending(&mut self, index: usize, condition_code: ConditionCode) -> Result<(), ProcedureError> {
        let now = self.clock.now();

        let transaction_identifier = match &mut self.entity_state.sending_transactions[index].state {
            Some(state) if !state.canceled && !state.closing => {
                if !NoticeOfSuspensionProcedure.suspend_sending(state, now) {
                    return Ok(());
                }

                state.transaction_identifier
            },
            _ => return Ok(()),
        };

        self.push(Notice::Suspended { transaction_identifier, condition_code })
    }

    /// CCSDS 727.0-B-5 - 4.6.7.2 Resume Procedures at the Sending Entity
    pub(crate) fn resume_sending(&mut self, index: usize) -> Result<(), ProcedureError> {
        let now = self.clock.now();

        let state = match &mut self.entity_state.sending_transactions[index].state {
            Some(state) => state,
            None => return Ok(()),
        };

        if !ResumeProcedure.resume_sending(state, now) {
            return Ok(());
        }

        let notice = Notice::Resumed {
            transaction_identifier: state.transaction_identifier,
            progress: state.progress,
        };

        self.push(notice)
    }

    /// CCSDS 727.0-B-5 - 4.10 Inactivity Monitor Procedures
    fn monitor_sending(&mut self, index: usize, start: bool) -> Result<(), ProcedureError> {
        let now = self.clock.now();

        let destination_entity_identifier = match self.entity_state.sending_transactions[index].state {
            Some(state) if (start || state.inactivity_timer.is_some()) && !state.canceled && !state.closing => state.destination_entity_identifier,
            _ => return Ok(()),
        };

        let transaction_inactivity_limit = match self.remote_entity_configuration_information(destination_entity_identifier) {
            Ok(remote_entity_configuration_information) => remote_entity_configuration_information.transaction_inactivity_limit,
            Err(procedure_error) => return Err(procedure_error),
        };

        if let Some(state) = &mut self.entity_state.sending_transactions[index].state {
            let inhibited = state.is_inhibited();

            InactivityMonitorProcedure.monitor(&mut state.inactivity_timer, now, transaction_inactivity_limit, inhibited);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.6.4.2.3 Acknowledged Mode Procedures at the Sending Entity
    pub(crate) fn receive_finished(&mut self, received_header: &ReceivedHeader, finished: &Finished<'_>) -> Result<(), ProcedureError> {
        let condition_code = finished.condition_code();

        let index = match self.sending_transaction_index(received_header.transaction_identifier) {
            Some(index) => index,
            None => {
                self.acknowledge_unassociated(received_header, DirectiveCodeOfAcknowledgedProtocolDataUnit::Finished, condition_code);

                return Ok(());
            },
        };

        let state = match &mut self.entity_state.sending_transactions[index].state {
            Some(state) => state,
            None => return Ok(()),
        };

        if state.transmission_mode == TransmissionMode::Acknowledged {
            state.finished_acknowledgment = Some(condition_code);
        }

        if state.canceled || state.closing || condition_code == ConditionCode::SuspendRequestReceived {
            return Ok(());
        }

        self.complete_sending(index, condition_code, finished.file_status(), finished.delivery_code())
    }

    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    pub(crate) fn receive_acknowledgment_of_end_of_file(&mut self, received_header: &ReceivedHeader, acknowledgment: &Acknowledgment<'_>) -> Result<(), ProcedureError> {
        if acknowledgment.directive_code_of_acknowledged_protocol_data_unit() != Ok(DirectiveCodeOfAcknowledgedProtocolDataUnit::EndOfFile) {
            return Ok(());
        }

        let index = match self.sending_transaction_index(received_header.transaction_identifier) {
            Some(index) => index,
            None => return Ok(()),
        };

        let state = match &mut self.entity_state.sending_transactions[index].state {
            Some(state) => state,
            None => return Ok(()),
        };

        if !PositiveAcknowledgmentProcedure.receive_expected_response(&mut state.positive_acknowledgment, acknowledgment.condition_code()) {
            return self.monitor_sending(index, false);
        }

        state.end_of_file_pending = false;

        if state.canceled {
            self.close_sending(index);

            return Ok(());
        }

        self.monitor_sending(index, true)
    }

    /// CCSDS 727.0-B-5 - 4.6.4.2.1 Acknowledged Mode Procedures at the Sending Entity
    pub(crate) fn receive_negative_acknowledgment(&mut self, received_header: &ReceivedHeader, negative_acknowledgment: &NegativeAcknowledgment<'_>) -> Result<(), ProcedureError> {
        let index = match self.sending_transaction_index(received_header.transaction_identifier) {
            Some(index) => index,
            None => return Ok(()),
        };

        if let Err(procedure_error) = self.monitor_sending(index, false) {
            return Err(procedure_error);
        }

        let sending_transaction = &mut self.entity_state.sending_transactions[index];

        let state = match &mut sending_transaction.state {
            Some(state) if !state.canceled && !state.closing && state.transmission_mode == TransmissionMode::Acknowledged => state,
            _ => return Ok(()),
        };

        for segment_request_index in 0..negative_acknowledgment.number_of_segment_requests() {
            let segment_request = match negative_acknowledgment.segment_request(segment_request_index) {
                Some(segment_request) => segment_request,
                None => break,
            };

            let extent = Extent::new(segment_request.start_offset().value(), segment_request.end_offset().value());

            if extent == Extent::new(0, 0) {
                state.metadata_pending = true;

                continue;
            }

            if let Err(transaction_error) = sending_transaction.retransmission_extents.add(Extent::new(extent.start, extent.end.min(state.progress))) {
                return Err(ProcedureError::TransactionError(transaction_error));
            }
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.6.5.3.1 Keep Alive Procedures at the Sending Entity
    pub(crate) fn receive_keep_alive(&mut self, received_header: &ReceivedHeader, progress: u64) -> Result<(), ProcedureError> {
        let index = match self.sending_transaction_index(received_header.transaction_identifier) {
            Some(index) => index,
            None => return Ok(()),
        };

        if let Err(procedure_error) = self.monitor_sending(index, false) {
            return Err(procedure_error);
        }

        let state = match self.entity_state.sending_transactions[index].state {
            Some(state) if !state.canceled && !state.closing => state,
            _ => return Ok(()),
        };

        let keep_alive_discrepancy_limit = match self.remote_entity_configuration_information(state.destination_entity_identifier) {
            Ok(remote_entity_configuration_information) => remote_entity_configuration_information.keep_alive_discrepancy_limit,
            Err(procedure_error) => return Err(procedure_error),
        };

        if KeepAliveProcedure.is_limit_reached(&state, progress, keep_alive_discrepancy_limit) {
            return self.declare_sending_fault(index, ConditionCode::KeepAliveLimitReached);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    pub(crate) fn expire_sending_timers(&mut self, index: usize, now: Duration) -> Result<(), ProcedureError> {
        let destination_entity_identifier = match self.entity_state.sending_transactions[index].state {
            Some(state) if !state.closing => state.destination_entity_identifier,
            _ => return Ok(()),
        };

        let positive_acknowledgment_timer_expiration_limit = match self.remote_entity_configuration_information(destination_entity_identifier) {
            Ok(remote_entity_configuration_information) => remote_entity_configuration_information.positive_acknowledgment_timer_expiration_limit,
            Err(procedure_error) => return Err(procedure_error),
        };

        let state = match &mut self.entity_state.sending_transactions[index].state {
            Some(state) => state,
            None => return Ok(()),
        };

        let inactivity_detected = InactivityMonitorProcedure.expire(&mut state.inactivity_timer, now);
        let check_limit_reached = state.check_timer.is_some_and(|check_timer| check_timer.is_expired(now));

        if check_limit_reached {
            state.check_timer = None;
        }

        match PositiveAcknowledgmentProcedure.expire(&mut state.positive_acknowledgment, now, positive_acknowledgment_timer_expiration_limit) {
            Some(PositiveAcknowledgmentExpiration::Reissue) => state.end_of_file_pending = true,
            Some(PositiveAcknowledgmentExpiration::LimitReached) => {
                if let Err(procedure_error) = self.declare_sending_fault(index, ConditionCode::PositiveAcknowledgmentLimitReached) {
                    return Err(procedure_error);
                }

                if let Some(state) = &mut self.entity_state.sending_transactions[index].state
                    && !state.closing
                {
                    state.end_of_file_pending = true;
                }
            },
            None => {},
        }

        if check_limit_reached {
            if let Err(procedure_error) = self.declare_sending_fault(index, ConditionCode::CheckLimitReached) {
                return Err(procedure_error);
            }

            let check_timer_interval = self.management_information_base.check_timer_interval(destination_entity_identifier);

            if let Some(state) = &mut self.entity_state.sending_transactions[index].state
                && !state.canceled
                && !state.closing
            {
                state.check_timer = Some(Timer::start(now, check_timer_interval));
            }
        }

        if inactivity_detected {
            if let Err(procedure_error) = self.declare_sending_fault(index, ConditionCode::InactivityDetected) {
                return Err(procedure_error);
            }

            return self.monitor_sending(index, true);
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::service::cfdp_service::suspend_request::SuspendRequest;
    use crate::service::test_support::DELIVERED;
    use crate::service::test_support::Event;
    use crate::service::test_support::exchange;
    use crate::service::test_support::file_request;
    use crate::service::test_support::put;
    use crate::service::test_support::request;
    use crate::service::test_support::test_node;

    #[test]
    fn omits_the_end_of_file_sent_indication_unless_required() {
        for required in [true, false] {
            test_node!(sender, 1);
            test_node!(receiver, 2);

            sender.entity.management_information_base.local.end_of_file_sent_indication_required = required;

            put(&mut sender, file_request(TransmissionMode::Acknowledged));
            exchange(&mut sender, &mut receiver, |_| false);

            assert_eq!(sender.contains(Event::EndOfFileSent), required);
            assert_eq!(sender.finished(), Some(DELIVERED));
        }
    }

    #[test]
    fn issues_nothing_while_suspended() {
        test_node!(sender, 1);

        let transaction_identifier = put(&mut sender, file_request(TransmissionMode::Acknowledged));

        sender.protocol_data_unit_count = 0;

        assert_eq!(request!(sender.suspend_request(SuspendRequest::new(transaction_identifier))), Ok(()));
        assert_eq!(sender.entity.next_expiration(), None);
        assert_eq!(sender.protocol_data_unit_count, 0);
    }
}
