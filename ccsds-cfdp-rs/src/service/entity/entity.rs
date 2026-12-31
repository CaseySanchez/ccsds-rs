use core::time::Duration;

use crate::function::ProcedureError;
use crate::function::cyclic_redundancy_check_procedure::cyclic_redundancy_check_procedure::CyclicRedundancyCheckProcedure;
use crate::function::link_state_change_procedure::link_state_change_procedure::LinkStateChangeProcedure;
use crate::function::lost_segment_detection_procedure::lost_segment_detection_procedure::LostSegmentDetectionProcedure;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::management_information_base::RemoteEntityConfigurationInformation;
use crate::function::protocol_data_unit_forwarding_procedure::protocol_data_unit_forwarding_procedure::ProtocolDataUnitForwardingProcedure;
use crate::function::protocol_data_unit_generation_procedure::minimum_length;
use crate::function::protocol_data_unit_generation_procedure::protocol_data_unit_generation_procedure::ProtocolDataUnitContent;
use crate::function::protocol_data_unit_generation_procedure::protocol_data_unit_generation_procedure::ProtocolDataUnitGenerationProcedure;
use crate::function::protocol_data_unit_generation_procedure::protocol_data_unit_generation_procedure::ProtocolDataUnitHeaderParameters;
use crate::function::report_procedure::report_procedure::ReportProcedure;
use crate::function::transaction::Notice;
use crate::function::transaction::transaction_history::TerminatedTransaction;
use crate::function::transaction_start_notification_procedure::transaction_start_notification_procedure::TransactionStartNotificationProcedure;
use crate::function::virtual_filestore::VirtualFilestoreRequest;
use crate::function::virtual_filestore::VirtualFilestoreResult;
use crate::protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnitError;
use crate::protocol_data_unit::cfdp_protocol_data_unit::ProtocolDataUnitDataField;
use crate::protocol_data_unit::cfdp_protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnit;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveParameterField;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DirectiveCodeOfAcknowledgedProtocolDataUnit;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::ResponseRequired;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::CyclicRedundancyCheckFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::Direction;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::service::cfdp_service::Indication;
use crate::service::cfdp_service::TransactionIdentifier;
use crate::service::cfdp_service::abandoned_indication::AbandonedIndication;
use crate::service::cfdp_service::cancel_request::CancelRequest;
use crate::service::cfdp_service::end_of_file_received_indication::EndOfFileReceivedIndication;
use crate::service::cfdp_service::end_of_file_sent_indication::EndOfFileSentIndication;
use crate::service::cfdp_service::fault_indication::FaultIndication;
use crate::service::cfdp_service::file_segment_received_indication::FileSegmentReceivedIndication;
use crate::service::cfdp_service::filestore_responses::FilestoreResponses;
use crate::service::cfdp_service::messages_to_user::MessagesToUser;
use crate::service::cfdp_service::metadata_received_indication::MetadataReceivedIndication;
use crate::service::cfdp_service::put_request::PutRequest;
use crate::service::cfdp_service::report_indication::ReportIndication;
use crate::service::cfdp_service::report_request::ReportRequest;
use crate::service::cfdp_service::resume_request::ResumeRequest;
use crate::service::cfdp_service::resumed_indication::ResumedIndication;
use crate::service::cfdp_service::suspend_request::SuspendRequest;
use crate::service::cfdp_service::suspended_indication::SuspendedIndication;
use crate::service::cfdp_service::transaction_finished_indication::TransactionFinishedIndication;
use crate::service::cfdp_service::transaction_indication::TransactionIndication;
use crate::service::entity::Clock;
use crate::service::entity::EntityError;
use crate::service::entity::EntityOutput;
use crate::service::entity::EntityState;
use crate::service::entity::RemoteEntityState;
use crate::service::entity::Step;
use crate::service::unitdata_transfer_service::unitdata_indication::UnitdataIndication;
use crate::service::unitdata_transfer_service::unitdata_request::UnitdataRequest;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct UnassociatedAcknowledgment {
    transaction_identifier: TransactionIdentifier,
    destination_entity_identifier: u64,
    large_file_flag: LargeFileFlag,
    directive_code_of_acknowledged_protocol_data_unit: DirectiveCodeOfAcknowledgedProtocolDataUnit,
    condition_code: ConditionCode,
}

/// The fields of the header of a received PDU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ReceivedHeader {
    pub(crate) transaction_identifier: TransactionIdentifier,
    pub(crate) destination_entity_identifier: u64,
    pub(crate) transmission_mode: TransmissionMode,
    pub(crate) large_file_flag: LargeFileFlag,
}

/// The input that remains to be processed while the outputs are polled.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Work<'a> {
    Idle,
    SourceFileRead {
        transaction_identifier: TransactionIdentifier,
        offset: u64,
        file_data: &'a [u8],
        record_continuation_state: RecordContinuationState,
        segment_metadata: &'a [u8],
        end_of_file: bool,
    },
    ReceivedFileData {
        index: usize,
        transaction_identifier: TransactionIdentifier,
        offset: u64,
        file_data: &'a [u8],
        record_continuation_state: Option<RecordContinuationState>,
    },
    ExpireTimers {
        index: usize,
        now: Duration,
    },
}

/// CCSDS 727.0-B-5 - 4.6 Copy File Procedures
pub struct Entity<'s, Mib, EntityClock> {
    pub management_information_base: Mib,
    pub clock: EntityClock,
    pub(crate) entity_state: EntityState<'s>,
    length_of_entity_identifiers: u8,
    length_of_transaction_sequence_number: u8,
    pub(crate) transaction_start_notification_procedure: TransactionStartNotificationProcedure,
    unassociated_acknowledgment: Option<UnassociatedAcknowledgment>,
}

impl<'s, Mib, EntityClock> Entity<'s, Mib, EntityClock> {
    /// CCSDS 727.0-B-5 - 4.6 Copy File Procedures
    pub fn new(management_information_base: Mib, clock: EntityClock, entity_state: EntityState<'s>, length_of_entity_identifiers: u8, length_of_transaction_sequence_number: u8, next_transaction_sequence_number: u64) -> Result<Self, ProcedureError> {
        if !(1..=8).contains(&length_of_entity_identifiers) || !(1..=8).contains(&length_of_transaction_sequence_number) || minimum_length(next_transaction_sequence_number) > length_of_transaction_sequence_number {
            return Err(ProcedureError::InvalidIdentifierLength);
        }

        let transaction_sequence_number_maximum = u64::MAX >> (64 - 8 * u32::from(length_of_transaction_sequence_number));

        Ok(Self {
            management_information_base,
            clock,
            entity_state,
            length_of_entity_identifiers,
            length_of_transaction_sequence_number,
            transaction_start_notification_procedure: TransactionStartNotificationProcedure::new(next_transaction_sequence_number, transaction_sequence_number_maximum),
            unassociated_acknowledgment: None,
        })
    }

    /// CCSDS 727.0-B-5 - 4.4.1 Transaction Start Notification Procedure
    pub fn next_transaction_sequence_number(&self) -> u64 {
        self.transaction_start_notification_procedure.next_transaction_sequence_number()
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn next_expiration(&self) -> Option<Duration> {
        let sending_transactions = self.entity_state.sending_transactions.iter().filter_map(|sending_transaction| sending_transaction.state).filter_map(|state| state.next_expiration());
        let receiving_transactions = self.entity_state.receiving_transactions.iter().filter_map(|receiving_transaction| receiving_transaction.state).filter_map(|state| state.next_expiration());

        sending_transactions.chain(receiving_transactions).min()
    }

    pub fn transaction_status(&self, transaction_identifier: TransactionIdentifier) -> TransactionStatus {
        let sending_transactions = self.entity_state.sending_transactions.iter().flat_map(|sending_transaction| sending_transaction.state.map(|state| (state.transaction_identifier, state.closing)));
        let receiving_transactions = self.entity_state.receiving_transactions.iter().flat_map(|receiving_transaction| receiving_transaction.state.map(|state| (state.transaction_identifier, state.closing)));

        let mut transaction_status = self.entity_state.transaction_history.transaction_status(TerminatedTransaction {
            transaction_identifier,
            direction: Direction::TowardFileSender,
        });

        if transaction_status != TransactionStatus::Terminated {
            transaction_status = self.entity_state.transaction_history.transaction_status(TerminatedTransaction {
                transaction_identifier,
                direction: Direction::TowardFileReceiver,
            });
        }

        for (associated_transaction_identifier, closing) in sending_transactions.chain(receiving_transactions) {
            if associated_transaction_identifier == transaction_identifier {
                transaction_status = if closing { TransactionStatus::Terminated } else { TransactionStatus::Active };
            }
        }

        transaction_status
    }

    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    pub(crate) fn sending_transaction_index(&self, transaction_identifier: TransactionIdentifier) -> Option<usize> {
        self.entity_state
            .sending_transactions
            .iter()
            .position(|sending_transaction| sending_transaction.state.is_some_and(|state| state.transaction_identifier == transaction_identifier))
    }

    pub(crate) fn receiving_transaction_index(&self, transaction_identifier: TransactionIdentifier) -> Option<usize> {
        self.entity_state
            .receiving_transactions
            .iter()
            .position(|receiving_transaction| receiving_transaction.state.is_some_and(|state| state.transaction_identifier == transaction_identifier))
    }

    pub(crate) fn push(&mut self, notice: Notice) -> Result<(), ProcedureError> {
        match self.entity_state.notice_outbox.push(notice) {
            Ok(()) => Ok(()),
            Err(transaction_error) => Err(ProcedureError::TransactionError(transaction_error)),
        }
    }

    /// CCSDS 727.0-B-5 - 4.12.1 General
    pub(crate) fn remote_entity_state(&self, remote_entity_identifier: u64) -> RemoteEntityState {
        match self.entity_state.remote_entities.iter().flatten().find(|remote_entity_state| remote_entity_state.remote_entity_identifier == remote_entity_identifier) {
            Some(remote_entity_state) => *remote_entity_state,
            None => RemoteEntityState {
                remote_entity_identifier,
                transmission_opportunity: true,
                reception_opportunity: true,
            },
        }
    }

    /// CCSDS 727.0-B-5 - 4.12.1 General
    fn set_remote_entity_state(&mut self, remote_entity_state: RemoteEntityState) -> Result<(), ProcedureError> {
        let is_remote_entity = |entry: &Option<RemoteEntityState>| entry.is_some_and(|entry| entry.remote_entity_identifier == remote_entity_state.remote_entity_identifier);
        let is_default = remote_entity_state.transmission_opportunity && remote_entity_state.reception_opportunity;

        let index = match self.entity_state.remote_entities.iter().position(is_remote_entity) {
            Some(index) => index,
            None if is_default => return Ok(()),
            None => match self.entity_state.remote_entities.iter().position(|entry| entry.is_none()) {
                Some(index) => index,
                None => return Err(ProcedureError::RemoteEntityPoolFull),
            },
        };

        self.entity_state.remote_entities[index] = if is_default { None } else { Some(remote_entity_state) };

        Ok(())
    }
}

impl<'s, Mib: ManagementInformationBase, EntityClock: Clock> Entity<'s, Mib, EntityClock> {
    /// CCSDS 727.0-B-5 - 4.3 Put Procedures
    pub fn put_request(&mut self, put_request: PutRequest<'_>) -> EntityOutputs<'_, 's, 'static, Mib, EntityClock> {
        let result = self.initiate(&put_request);

        self.outputs(result, Work::Idle)
    }

    /// CCSDS 727.0-B-5 - 3.4.2 Cancel.request
    pub fn cancel_request(&mut self, cancel_request: CancelRequest) -> EntityOutputs<'_, 's, 'static, Mib, EntityClock> {
        let result = if let Some(index) = self.sending_transaction_index(cancel_request.transaction_identifier) {
            self.cancel_sending(index, ConditionCode::CancelRequestReceived)
        } else if let Some(index) = self.receiving_transaction_index(cancel_request.transaction_identifier) {
            self.cancel_receiving(index, ConditionCode::CancelRequestReceived)
        } else {
            Err(ProcedureError::UnknownTransaction)
        };

        self.outputs(result, Work::Idle)
    }

    /// Abandons a transaction at the request of the user, without issuing any PDU for it, including one that is pending.
    ///
    /// The Abandoned.indication carries the condition code 'Cancel.request received'.
    pub fn abandon(&mut self, transaction_identifier: TransactionIdentifier) -> EntityOutputs<'_, 's, 'static, Mib, EntityClock> {
        let result = if let Some(index) = self.sending_transaction_index(transaction_identifier) {
            if let Some(state) = &mut self.entity_state.sending_transactions[index].state {
                state.finished_acknowledgment = None;
            }

            self.abandon_sending(index, ConditionCode::CancelRequestReceived)
        } else if let Some(index) = self.receiving_transaction_index(transaction_identifier) {
            if let Some(state) = &mut self.entity_state.receiving_transactions[index].state {
                state.end_of_file_acknowledgment = None;
            }

            self.abandon_receiving(index, ConditionCode::CancelRequestReceived)
        } else {
            Err(ProcedureError::UnknownTransaction)
        };

        self.outputs(result, Work::Idle)
    }

    /// CCSDS 727.0-B-5 - 3.4.3 Suspend.request
    pub fn suspend_request(&mut self, suspend_request: SuspendRequest) -> EntityOutputs<'_, 's, 'static, Mib, EntityClock> {
        let result = if let Some(index) = self.sending_transaction_index(suspend_request.transaction_identifier) {
            self.suspend_sending(index, ConditionCode::SuspendRequestReceived)
        } else if let Some(index) = self.receiving_transaction_index(suspend_request.transaction_identifier) {
            self.suspend_receiving(index, ConditionCode::SuspendRequestReceived)
        } else {
            Err(ProcedureError::UnknownTransaction)
        };

        self.outputs(result, Work::Idle)
    }

    /// CCSDS 727.0-B-5 - 4.6.7 Resume Procedures
    pub fn resume_request(&mut self, resume_request: ResumeRequest) -> EntityOutputs<'_, 's, 'static, Mib, EntityClock> {
        let result = if let Some(index) = self.sending_transaction_index(resume_request.transaction_identifier) {
            self.resume_sending(index)
        } else if let Some(index) = self.receiving_transaction_index(resume_request.transaction_identifier) {
            self.resume_receiving(index)
        } else {
            Err(ProcedureError::UnknownTransaction)
        };

        self.outputs(result, Work::Idle)
    }

    /// CCSDS 727.0-B-5 - 4.6.8 Report Procedures
    pub fn report_request(&mut self, report_request: ReportRequest) -> EntityOutputs<'_, 's, 'static, Mib, EntityClock> {
        let transaction_identifier = report_request.transaction_identifier;
        let sending_state = self.sending_transaction_index(transaction_identifier).and_then(|index| self.entity_state.sending_transactions[index].state);
        let receiving_state = self.receiving_transaction_index(transaction_identifier).and_then(|index| self.entity_state.receiving_transactions[index].state);

        let status_report = match (sending_state, receiving_state) {
            (Some(state), _) => Some(ReportProcedure.report_sending(&state)),
            (None, Some(state)) => Some(ReportProcedure.report_receiving(&state)),
            (None, None) => None,
        };

        let result = match status_report {
            Some(status_report) => self.push(Notice::Report { transaction_identifier, status_report }),
            None => Err(ProcedureError::UnknownTransaction),
        };

        self.outputs(result, Work::Idle)
    }

    /// CCSDS 727.0-B-5 - 4.6.4.5 Incremental Lost Segment Detection Procedures at the Sending Entity
    pub fn prompt(&mut self, transaction_identifier: TransactionIdentifier, response_required: ResponseRequired) -> EntityOutputs<'_, 's, 'static, Mib, EntityClock> {
        let state = match self.sending_transaction_index(transaction_identifier) {
            Some(index) => self.entity_state.sending_transactions[index].state.as_mut(),
            None => None,
        };

        let result = match state {
            Some(state) if state.transmission_mode == TransmissionMode::Unacknowledged => Err(ProcedureError::InvalidTransactionParameter),
            Some(state) => {
                if !state.canceled && !state.closing {
                    state.prompt = Some(response_required);
                }

                Ok(())
            },
            None => Err(ProcedureError::UnknownTransaction),
        };

        self.outputs(result, Work::Idle)
    }

    /// CCSDS 727.0-B-5 - 4.6.4.4.4 Asynchronous
    pub fn issue_negative_acknowledgment(&mut self, transaction_identifier: TransactionIdentifier) -> EntityOutputs<'_, 's, 'static, Mib, EntityClock> {
        let state = match self.receiving_transaction_index(transaction_identifier) {
            Some(index) => self.entity_state.receiving_transactions[index].state.as_mut(),
            None => None,
        };

        let result = match state {
            Some(state) if state.transmission_mode == TransmissionMode::Unacknowledged => Err(ProcedureError::InvalidTransactionParameter),
            Some(state) => {
                if state.end_of_file.is_none() && !state.is_finished() {
                    LostSegmentDetectionProcedure.issue(state, false);
                }

                Ok(())
            },
            None => Err(ProcedureError::UnknownTransaction),
        };

        self.outputs(result, Work::Idle)
    }

    /// CCSDS 727.0-B-5 - 4.12.2.3 Transmission Opportunity Procedures
    pub fn start_transmission(&mut self, remote_entity_identifier: u64) -> EntityOutputs<'_, 's, 'static, Mib, EntityClock> {
        let result = self.change_transmission_opportunity(remote_entity_identifier, true);

        self.outputs(result, Work::Idle)
    }

    /// CCSDS 727.0-B-5 - 4.12.2.1 Transmission Opportunity Procedures
    pub fn stop_transmission(&mut self, remote_entity_identifier: u64) -> EntityOutputs<'_, 's, 'static, Mib, EntityClock> {
        let result = self.change_transmission_opportunity(remote_entity_identifier, false);

        self.outputs(result, Work::Idle)
    }

    /// CCSDS 727.0-B-5 - 4.12.2.8 Reception Opportunity Procedures
    pub fn start_reception(&mut self, remote_entity_identifier: u64) -> EntityOutputs<'_, 's, 'static, Mib, EntityClock> {
        let result = self.change_reception_opportunity(remote_entity_identifier, true);

        self.outputs(result, Work::Idle)
    }

    /// CCSDS 727.0-B-5 - 4.12.2.6 Reception Opportunity Procedures
    pub fn stop_reception(&mut self, remote_entity_identifier: u64) -> EntityOutputs<'_, 's, 'static, Mib, EntityClock> {
        let result = self.change_reception_opportunity(remote_entity_identifier, false);

        self.outputs(result, Work::Idle)
    }

    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    pub fn expire_timers(&mut self) -> EntityOutputs<'_, 's, 'static, Mib, EntityClock> {
        let now = self.clock.now();

        self.outputs(Ok(()), Work::ExpireTimers { index: 0, now })
    }

    /// CCSDS 727.0-B-5 - 2.2.4 Filestore
    pub fn virtual_filestore_result<'a>(&mut self, virtual_filestore_result: VirtualFilestoreResult<'a>) -> EntityOutputs<'_, 's, 'a, Mib, EntityClock> {
        let mut work = Work::Idle;

        let result = match virtual_filestore_result {
            VirtualFilestoreResult::SourceFileOpened { transaction_identifier, file_size } => self.open_source_file(transaction_identifier, file_size, true),
            VirtualFilestoreResult::NoObservableRecordStructure { transaction_identifier, file_size } => self.open_source_file(transaction_identifier, file_size, false),
            VirtualFilestoreResult::SourceFileRejected { transaction_identifier } => self.reject_source_file(transaction_identifier),
            VirtualFilestoreResult::SourceFileRead {
                transaction_identifier,
                offset,
                file_data,
                record_continuation_state,
                segment_metadata,
                end_of_file,
            } => {
                work = Work::SourceFileRead {
                    transaction_identifier,
                    offset,
                    file_data,
                    record_continuation_state,
                    segment_metadata,
                    end_of_file,
                };

                Ok(())
            },
            VirtualFilestoreResult::ReceivedFileRejected { transaction_identifier } => self.reject_received_file(transaction_identifier),
            VirtualFilestoreResult::ReceivedFileRead { transaction_identifier, offset, file_data } => self.read_received_file(transaction_identifier, offset, file_data),
            VirtualFilestoreResult::ReceivedFileCompleted { transaction_identifier } => self.complete_received_file(transaction_identifier),
            VirtualFilestoreResult::FilestoreRequestExecuted {
                transaction_identifier,
                status_code,
                filestore_message,
            } => self.execute_filestore_request(transaction_identifier, status_code, filestore_message),
        };

        self.outputs(result, work)
    }

    /// CCSDS 727.0-B-5 - 4.5.4 PDU Forwarding Procedures
    pub fn unitdata_indication<'a>(&mut self, unitdata_indication: UnitdataIndication<'a, Mib::Address>) -> EntityOutputs<'_, 's, 'a, Mib, EntityClock> {
        let cfdp_protocol_data_unit = match CfdpProtocolDataUnit::new(unitdata_indication.unitdata_transfer_service_data_unit) {
            Ok(cfdp_protocol_data_unit) => cfdp_protocol_data_unit,
            Err(cfdp_protocol_data_unit_error) => return self.reject(cfdp_protocol_data_unit_error),
        };

        if let Err(cfdp_protocol_data_unit_error) = cfdp_protocol_data_unit.validate() {
            return self.reject(cfdp_protocol_data_unit_error);
        }

        if !CyclicRedundancyCheckProcedure.validate(&cfdp_protocol_data_unit) {
            return self.outputs(Ok(()), Work::Idle);
        }

        let protocol_data_unit_header = match cfdp_protocol_data_unit.protocol_data_unit_header() {
            Ok(protocol_data_unit_header) => protocol_data_unit_header,
            Err(cfdp_protocol_data_unit_error) => return self.reject(cfdp_protocol_data_unit_error),
        };

        let received_header = match (protocol_data_unit_header.source_entity_identifier(), protocol_data_unit_header.transaction_sequence_number(), protocol_data_unit_header.destination_entity_identifier()) {
            (Ok(source_entity_identifier), Ok(transaction_sequence_number), Ok(destination_entity_identifier)) => ReceivedHeader {
                transaction_identifier: TransactionIdentifier::new(source_entity_identifier.value(), transaction_sequence_number.value()),
                destination_entity_identifier: destination_entity_identifier.value(),
                transmission_mode: protocol_data_unit_header.transmission_mode(),
                large_file_flag: protocol_data_unit_header.large_file_flag(),
            },
            _ => return self.reject(CfdpProtocolDataUnitError::InvalidLength),
        };

        let direction = protocol_data_unit_header.direction();
        let local_entity_identifier = self.local_entity_identifier();

        if !ProtocolDataUnitForwardingProcedure.is_accepted(local_entity_identifier, direction, received_header.transaction_identifier.source_entity_identifier, received_header.destination_entity_identifier) {
            return self.outputs(Ok(()), Work::Idle);
        }

        let protocol_data_unit_data_field = match cfdp_protocol_data_unit.protocol_data_unit_data_field() {
            Ok(protocol_data_unit_data_field) => protocol_data_unit_data_field,
            Err(cfdp_protocol_data_unit_error) => return self.reject(cfdp_protocol_data_unit_error),
        };

        match (direction, protocol_data_unit_data_field) {
            (Direction::TowardFileReceiver, ProtocolDataUnitDataField::FileData(file_data)) => match self.receive_file_data(&received_header, &file_data) {
                Ok(work) => {
                    let mut entity_outputs = self.outputs(Ok(()), work);

                    entity_outputs.segment_metadata = file_data.segment_metadata().unwrap_or_default();

                    entity_outputs
                },
                Err(procedure_error) => self.outputs(Err(procedure_error), Work::Idle),
            },
            (Direction::TowardFileReceiver, ProtocolDataUnitDataField::FileDirective(file_directive)) => {
                let result = match file_directive.directive_parameter_field() {
                    Ok(DirectiveParameterField::Metadata(metadata)) => self.receive_metadata(&received_header, &metadata),
                    Ok(DirectiveParameterField::EndOfFile(end_of_file)) => self.receive_end_of_file(&received_header, &end_of_file),
                    Ok(DirectiveParameterField::Prompt(prompt)) => self.receive_prompt(&received_header, prompt.response_required()),
                    Ok(DirectiveParameterField::Acknowledgment(acknowledgment)) => self.receive_acknowledgment_of_finished(&received_header, &acknowledgment),
                    _ => Ok(()),
                };

                self.outputs(result, Work::Idle)
            },
            (Direction::TowardFileSender, ProtocolDataUnitDataField::FileDirective(file_directive)) => {
                let mut filestore_responses = None;

                let result = match file_directive.directive_parameter_field() {
                    Ok(DirectiveParameterField::Finished(finished)) => {
                        if received_header.transmission_mode == TransmissionMode::Acknowledged && is_complete(finished.condition_code()) {
                            let received_filestore_responses = FilestoreResponses::new(finished.type_length_value_objects().buffer());
                            let mut remaining_filestore_responses = received_filestore_responses;

                            filestore_responses = remaining_filestore_responses.next().map(|_| received_filestore_responses);
                        }

                        self.receive_finished(&received_header, &finished)
                    },
                    Ok(DirectiveParameterField::Acknowledgment(acknowledgment)) => self.receive_acknowledgment_of_end_of_file(&received_header, &acknowledgment),
                    Ok(DirectiveParameterField::NegativeAcknowledgment(negative_acknowledgment)) => self.receive_negative_acknowledgment(&received_header, &negative_acknowledgment),
                    Ok(DirectiveParameterField::KeepAlive(keep_alive)) => self.receive_keep_alive(&received_header, keep_alive.progress().value()),
                    _ => Ok(()),
                };

                let mut entity_outputs = self.outputs(result, Work::Idle);

                entity_outputs.filestore_responses = filestore_responses;

                entity_outputs
            },
            (Direction::TowardFileSender, ProtocolDataUnitDataField::FileData(_)) => self.outputs(Ok(()), Work::Idle),
        }
    }

    fn reject<'a>(&mut self, cfdp_protocol_data_unit_error: CfdpProtocolDataUnitError) -> EntityOutputs<'_, 's, 'a, Mib, EntityClock> {
        let mut entity_outputs = self.outputs(Ok(()), Work::Idle);

        entity_outputs.entity_error = Some(EntityError::CfdpProtocolDataUnitError(cfdp_protocol_data_unit_error));

        entity_outputs
    }

    fn outputs<'a>(&mut self, result: Result<(), ProcedureError>, work: Work<'a>) -> EntityOutputs<'_, 's, 'a, Mib, EntityClock> {
        EntityOutputs {
            entity: self,
            work,
            segment_metadata: None,
            filestore_responses: None,
            entity_error: result.err().map(EntityError::ProcedureError),
        }
    }

    pub(crate) fn local_entity_identifier(&self) -> u64 {
        self.management_information_base.local_entity_configuration_information().local_entity_identifier
    }

    pub(crate) fn remote_entity_configuration_information(&self, remote_entity_identifier: u64) -> Result<RemoteEntityConfigurationInformation<Mib::Address>, ProcedureError> {
        match self.management_information_base.remote_entity_configuration_information(remote_entity_identifier) {
            Some(remote_entity_configuration_information) => Ok(remote_entity_configuration_information),
            None => Err(ProcedureError::UnknownRemoteEntity),
        }
    }

    /// CCSDS 727.0-B-5 - 4.12.2 Transmission Opportunity Procedures
    fn change_transmission_opportunity(&mut self, remote_entity_identifier: u64, transmission_opportunity: bool) -> Result<(), ProcedureError> {
        let now = self.clock.now();
        let mut remote_entity_state = self.remote_entity_state(remote_entity_identifier);

        if remote_entity_state.transmission_opportunity == transmission_opportunity {
            return Ok(());
        }

        remote_entity_state.transmission_opportunity = transmission_opportunity;

        if let Err(procedure_error) = self.set_remote_entity_state(remote_entity_state) {
            return Err(procedure_error);
        }

        for state in self.entity_state.sending_transactions.iter_mut().filter_map(|sending_transaction| sending_transaction.state.as_mut()) {
            if state.destination_entity_identifier != remote_entity_identifier {
                continue;
            }

            if transmission_opportunity {
                LinkStateChangeProcedure.thaw_transmission(state, now);
            } else {
                LinkStateChangeProcedure.freeze_transmission(state, now);
            }
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.12.2.5 Reception Opportunity Procedures
    fn change_reception_opportunity(&mut self, remote_entity_identifier: u64, reception_opportunity: bool) -> Result<(), ProcedureError> {
        let now = self.clock.now();
        let mut remote_entity_state = self.remote_entity_state(remote_entity_identifier);

        if remote_entity_state.reception_opportunity == reception_opportunity {
            return Ok(());
        }

        remote_entity_state.reception_opportunity = reception_opportunity;

        if let Err(procedure_error) = self.set_remote_entity_state(remote_entity_state) {
            return Err(procedure_error);
        }

        for state in self.entity_state.receiving_transactions.iter_mut().filter_map(|receiving_transaction| receiving_transaction.state.as_mut()) {
            if state.transaction_identifier.source_entity_identifier != remote_entity_identifier {
                continue;
            }

            if reception_opportunity {
                LinkStateChangeProcedure.thaw_reception(state, now);
            } else {
                LinkStateChangeProcedure.freeze_reception(state, now);
            }
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 4.7.2 Positive Acknowledgement Procedures at PDU Receiving End
    pub(crate) fn acknowledge_unassociated(&mut self, received_header: &ReceivedHeader, directive_code_of_acknowledged_protocol_data_unit: DirectiveCodeOfAcknowledgedProtocolDataUnit, condition_code: ConditionCode) {
        if received_header.transmission_mode == TransmissionMode::Unacknowledged {
            return;
        }

        self.unassociated_acknowledgment = Some(UnassociatedAcknowledgment {
            transaction_identifier: received_header.transaction_identifier,
            destination_entity_identifier: received_header.destination_entity_identifier,
            large_file_flag: received_header.large_file_flag,
            directive_code_of_acknowledged_protocol_data_unit,
            condition_code,
        });
    }

    /// CCSDS 727.0-B-5 - 5.1.3 Fixed PDU Header Fields
    pub(crate) fn header_parameters(
        &self,
        direction: Direction,
        transmission_mode: TransmissionMode,
        large_file_flag: LargeFileFlag,
        transaction_identifier: TransactionIdentifier,
        destination_entity_identifier: u64,
        remote_entity_configuration_information: &RemoteEntityConfigurationInformation<Mib::Address>,
    ) -> ProtocolDataUnitHeaderParameters {
        ProtocolDataUnitHeaderParameters {
            direction,
            transmission_mode,
            cyclic_redundancy_check_flag: if remote_entity_configuration_information.cyclic_redundancy_checks_required_on_transmission {
                CyclicRedundancyCheckFlag::Present
            } else {
                CyclicRedundancyCheckFlag::NotPresent
            },
            large_file_flag,
            length_of_entity_identifiers: self
                .length_of_entity_identifiers
                .max(minimum_length(transaction_identifier.source_entity_identifier))
                .max(minimum_length(destination_entity_identifier)),
            length_of_transaction_sequence_number: self.length_of_transaction_sequence_number.max(minimum_length(transaction_identifier.transaction_sequence_number)),
            transaction_identifier,
            destination_entity_identifier,
        }
    }

    /// CCSDS 727.0-B-5 - 4.7.2 Positive Acknowledgement Procedures at PDU Receiving End
    fn poll_unassociated_acknowledgment(&mut self) -> Result<Option<Step<Mib::Address>>, ProcedureError> {
        let unassociated_acknowledgment = match self.unassociated_acknowledgment.take() {
            Some(unassociated_acknowledgment) => unassociated_acknowledgment,
            None => return Ok(None),
        };

        let transaction_identifier = unassociated_acknowledgment.transaction_identifier;

        let (received_direction, direction, remote_entity_identifier) = match unassociated_acknowledgment.directive_code_of_acknowledged_protocol_data_unit {
            DirectiveCodeOfAcknowledgedProtocolDataUnit::EndOfFile => (Direction::TowardFileReceiver, Direction::TowardFileSender, transaction_identifier.source_entity_identifier),
            DirectiveCodeOfAcknowledgedProtocolDataUnit::Finished => (Direction::TowardFileSender, Direction::TowardFileReceiver, unassociated_acknowledgment.destination_entity_identifier),
        };

        let remote_entity_configuration_information = match self.remote_entity_configuration_information(remote_entity_identifier) {
            Ok(remote_entity_configuration_information) => remote_entity_configuration_information,
            Err(procedure_error) => return Err(procedure_error),
        };

        let header_parameters = self.header_parameters(
            direction,
            TransmissionMode::Acknowledged,
            unassociated_acknowledgment.large_file_flag,
            transaction_identifier,
            unassociated_acknowledgment.destination_entity_identifier,
            &remote_entity_configuration_information,
        );
        let content = ProtocolDataUnitContent::Acknowledgment {
            directive_code_of_acknowledged_protocol_data_unit: unassociated_acknowledgment.directive_code_of_acknowledged_protocol_data_unit,
            condition_code: unassociated_acknowledgment.condition_code,
            transaction_status: self.entity_state.transaction_history.transaction_status(TerminatedTransaction {
                transaction_identifier,
                direction: received_direction,
            }),
        };

        forward(self.entity_state.transmission_buffer, &header_parameters, &content, remote_entity_configuration_information.unitdata_transfer_address)
    }

    /// CCSDS 727.0-B-5 - 4.11.1 Notice of Completion Procedures
    fn release_closed_transactions(&mut self) {
        for sending_transaction in self.entity_state.sending_transactions.iter_mut() {
            if let Some(state) = sending_transaction.state
                && state.closing
                && state.finished_acknowledgment.is_none()
            {
                self.entity_state.transaction_history.retain(TerminatedTransaction {
                    transaction_identifier: state.transaction_identifier,
                    direction: Direction::TowardFileSender,
                });
                sending_transaction.close();
            }
        }

        for receiving_transaction in self.entity_state.receiving_transactions.iter_mut() {
            if let Some(state) = receiving_transaction.state
                && state.closing
                && state.end_of_file_acknowledgment.is_none()
                && !state.disposition_pending
            {
                self.entity_state.transaction_history.retain(TerminatedTransaction {
                    transaction_identifier: state.transaction_identifier,
                    direction: Direction::TowardFileReceiver,
                });
                receiving_transaction.close();
            }
        }
    }
}

/// CCSDS 727.0-B-5 - 4.6 Copy File Procedures
pub(crate) fn is_complete(condition_code: ConditionCode) -> bool {
    matches!(condition_code, ConditionCode::NoError | ConditionCode::UnsupportedChecksumType)
}

/// CCSDS 727.0-B-5 - 4.5.1 PDU Forwarding Procedures
pub(crate) fn forward<Address>(transmission_buffer: &mut [u8], header_parameters: &ProtocolDataUnitHeaderParameters, content: &ProtocolDataUnitContent<'_>, unitdata_transfer_address: Address) -> Result<Option<Step<Address>>, ProcedureError> {
    let protocol_data_unit_length = match ProtocolDataUnitGenerationProcedure.generate(transmission_buffer, header_parameters, content) {
        Ok(protocol_data_unit_length) => protocol_data_unit_length,
        Err(procedure_error) => return Err(procedure_error),
    };

    if header_parameters.cyclic_redundancy_check_flag == CyclicRedundancyCheckFlag::Present
        && let Err(cfdp_protocol_data_unit_error) = CyclicRedundancyCheckProcedure.insert(&mut transmission_buffer[..protocol_data_unit_length])
    {
        return Err(ProcedureError::CfdpProtocolDataUnitError(cfdp_protocol_data_unit_error));
    }

    Ok(Some(Step::ProtocolDataUnit {
        protocol_data_unit_length,
        unitdata_transfer_address,
    }))
}

/// CCSDS 727.0-B-5 - 3.2.2 Summary of Primitives
#[must_use]
pub struct EntityOutputs<'e, 's, 'a, Mib: ManagementInformationBase, EntityClock: Clock> {
    entity: &'e mut Entity<'s, Mib, EntityClock>,
    work: Work<'a>,
    segment_metadata: Option<&'a [u8]>,
    filestore_responses: Option<FilestoreResponses<'a>>,
    entity_error: Option<EntityError>,
}

impl<'e, 's, 'a, Mib: ManagementInformationBase, EntityClock: Clock> EntityOutputs<'e, 's, 'a, Mib, EntityClock> {
    /// CCSDS 727.0-B-5 - 3.2.2 Summary of Primitives
    pub fn poll(&mut self) -> Result<Option<EntityOutput<'_, Mib::Address>>, EntityError> {
        loop {
            if let Some(notice) = self.entity.entity_state.notice_outbox.pop() {
                return Ok(Some(self.notice(notice)));
            }

            match self.next_step() {
                Ok(Some(step)) => return Ok(Some(self.output(step))),
                Ok(None) => {},
                Err(procedure_error) => return Err(EntityError::ProcedureError(procedure_error)),
            }

            if self.entity.entity_state.notice_outbox.is_empty() && matches!(self.work, Work::Idle) {
                break;
            }
        }

        match self.entity_error.take() {
            Some(entity_error) => Err(entity_error),
            None => Ok(None),
        }
    }

    fn next_step(&mut self) -> Result<Option<Step<Mib::Address>>, ProcedureError> {
        match self.next_work_step() {
            Ok(None) => {},
            result => return result,
        }

        if !self.entity.entity_state.notice_outbox.is_empty() || !matches!(self.work, Work::Idle) {
            return Ok(None);
        }

        match self.entity.poll_unassociated_acknowledgment() {
            Ok(None) => {},
            result => return result,
        }

        for index in 0..self.entity.entity_state.sending_transactions.len() {
            match self.entity.poll_sending(index) {
                Ok(None) => {},
                result => return result,
            }

            if !self.entity.entity_state.notice_outbox.is_empty() {
                return Ok(None);
            }
        }

        for index in 0..self.entity.entity_state.receiving_transactions.len() {
            match self.entity.poll_receiving(index) {
                Ok(None) => {},
                result => return result,
            }

            if !self.entity.entity_state.notice_outbox.is_empty() {
                return Ok(None);
            }
        }

        Ok(None)
    }

    fn next_work_step(&mut self) -> Result<Option<Step<Mib::Address>>, ProcedureError> {
        match self.work {
            Work::Idle => Ok(None),
            Work::SourceFileRead { .. } => {
                let work = self.work;

                self.work = Work::Idle;

                self.entity.transmit_file_data(&work)
            },
            Work::ReceivedFileData { .. } => self.entity.store_file_data(&mut self.work),
            Work::ExpireTimers { index, now } => self.expire_timers(index, now),
        }
    }

    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    fn expire_timers(&mut self, index: usize, now: Duration) -> Result<Option<Step<Mib::Address>>, ProcedureError> {
        let number_of_sending_transactions = self.entity.entity_state.sending_transactions.len();
        let number_of_transactions = number_of_sending_transactions + self.entity.entity_state.receiving_transactions.len();

        if index >= number_of_transactions {
            self.work = Work::Idle;

            return Ok(None);
        }

        self.work = Work::ExpireTimers { index: index + 1, now };

        let result = if index < number_of_sending_transactions {
            self.entity.expire_sending_timers(index, now)
        } else {
            self.entity.expire_receiving_timers(index - number_of_sending_transactions, now)
        };

        match result {
            Ok(()) => Ok(None),
            Err(procedure_error) => Err(procedure_error),
        }
    }

    /// CCSDS 727.0-B-5 - 2.2.4 Filestore
    fn output(&self, step: Step<Mib::Address>) -> EntityOutput<'_, Mib::Address> {
        let entity_state = &self.entity.entity_state;

        let sending_transaction = |index: usize| {
            let sending_transaction = &entity_state.sending_transactions[index];

            match sending_transaction.state {
                Some(state) => (state.transaction_identifier, sending_transaction.transaction_metadata.source_file_name().unwrap_or_default(), state.segmentation_control),
                None => unreachable!(),
            }
        };

        let receiving_transaction = |index: usize| {
            let receiving_transaction = &entity_state.receiving_transactions[index];

            match receiving_transaction.state {
                Some(state) => (state.transaction_identifier, &receiving_transaction.transaction_metadata),
                None => unreachable!(),
            }
        };

        let virtual_filestore_request = match step {
            Step::ProtocolDataUnit {
                protocol_data_unit_length,
                unitdata_transfer_address,
            } => return EntityOutput::UnitdataRequest(UnitdataRequest::new(&entity_state.transmission_buffer[..protocol_data_unit_length], unitdata_transfer_address)),
            Step::OpenSourceFile { index } => {
                let (transaction_identifier, source_file_name, segmentation_control) = sending_transaction(index);

                VirtualFilestoreRequest::OpenSourceFile {
                    transaction_identifier,
                    source_file_name,
                    segmentation_control,
                }
            },
            Step::ReadSourceFile { index, offset, maximum_length } => {
                let (transaction_identifier, source_file_name, segmentation_control) = sending_transaction(index);

                VirtualFilestoreRequest::ReadSourceFile {
                    transaction_identifier,
                    source_file_name,
                    segmentation_control,
                    offset,
                    maximum_length,
                }
            },
            Step::WriteReceivedFile {
                transaction_identifier,
                offset,
                file_data_start,
                file_data_end,
            } => VirtualFilestoreRequest::WriteReceivedFile {
                transaction_identifier,
                offset,
                file_data: match self.work {
                    Work::ReceivedFileData { file_data, .. } => &file_data[file_data_start..file_data_end],
                    _ => unreachable!(),
                },
            },
            Step::ReadReceivedFile { index, offset, maximum_length } => VirtualFilestoreRequest::ReadReceivedFile {
                transaction_identifier: receiving_transaction(index).0,
                offset,
                maximum_length,
            },
            Step::CompleteReceivedFile { index, file_size } => {
                let (transaction_identifier, transaction_metadata) = receiving_transaction(index);

                VirtualFilestoreRequest::CompleteReceivedFile {
                    transaction_identifier,
                    destination_file_name: transaction_metadata.destination_file_name().unwrap_or_default(),
                    file_size,
                }
            },
            Step::RetainIncompleteReceivedFile { index } => {
                let (transaction_identifier, transaction_metadata) = receiving_transaction(index);

                VirtualFilestoreRequest::RetainIncompleteReceivedFile {
                    transaction_identifier,
                    destination_file_name: transaction_metadata.destination_file_name(),
                }
            },
            Step::DiscardIncompleteReceivedFile { index } => VirtualFilestoreRequest::DiscardIncompleteReceivedFile {
                transaction_identifier: receiving_transaction(index).0,
            },
            Step::ExecuteFilestoreRequest { index, filestore_request_index } => {
                let (transaction_identifier, transaction_metadata) = receiving_transaction(index);

                VirtualFilestoreRequest::ExecuteFilestoreRequest {
                    transaction_identifier,
                    filestore_request: match transaction_metadata.filestore_request(filestore_request_index) {
                        Some(filestore_request) => filestore_request,
                        None => unreachable!(),
                    },
                }
            },
        };

        EntityOutput::VirtualFilestoreRequest(virtual_filestore_request)
    }

    /// CCSDS 727.0-B-5 - 3.2.2 Summary of Primitives
    fn notice(&self, notice: Notice) -> EntityOutput<'_, Mib::Address> {
        let indication = match notice {
            Notice::Transaction { transaction_identifier } => Indication::TransactionIndication(TransactionIndication::new(transaction_identifier)),
            Notice::EndOfFileSent { transaction_identifier } => Indication::EndOfFileSentIndication(EndOfFileSentIndication::new(transaction_identifier)),
            Notice::TransactionFinishedAtSendingEntity {
                transaction_identifier,
                status_report,
                condition_code,
                file_status,
                delivery_code,
            } => Indication::TransactionFinishedIndication(TransactionFinishedIndication::new(transaction_identifier, self.filestore_responses, Some(status_report), condition_code, file_status, delivery_code)),
            Notice::TransactionFinishedAtReceivingEntity {
                receiving_transaction_index,
                transaction_identifier,
                status_report,
                condition_code,
                file_status,
                delivery_code,
            } => {
                let receiving_transaction = &self.entity.entity_state.receiving_transactions[receiving_transaction_index];
                let filestore_responses = &receiving_transaction.filestore_responses[..receiving_transaction.filestore_responses_length];

                let filestore_responses = if filestore_responses.is_empty() { None } else { Some(FilestoreResponses::new(filestore_responses)) };

                Indication::TransactionFinishedIndication(TransactionFinishedIndication::new(transaction_identifier, filestore_responses, Some(status_report), condition_code, file_status, delivery_code))
            },
            Notice::MetadataReceived {
                receiving_transaction_index,
                transaction_identifier,
                file_size,
            } => {
                let transaction_metadata = &self.entity.entity_state.receiving_transactions[receiving_transaction_index].transaction_metadata;

                Indication::MetadataReceivedIndication(MetadataReceivedIndication::new(
                    transaction_identifier,
                    transaction_identifier.source_entity_identifier,
                    file_size,
                    transaction_metadata.source_file_name(),
                    transaction_metadata.destination_file_name(),
                    MessagesToUser::new(transaction_metadata.options().buffer()),
                ))
            },
            Notice::FileSegmentReceived {
                transaction_identifier,
                offset,
                length,
                record_continuation_state,
            } => Indication::FileSegmentReceivedIndication(FileSegmentReceivedIndication::new(transaction_identifier, offset, length, record_continuation_state, self.segment_metadata)),
            Notice::Suspended { transaction_identifier, condition_code } => Indication::SuspendedIndication(SuspendedIndication::new(transaction_identifier, condition_code)),
            Notice::Resumed { transaction_identifier, progress } => Indication::ResumedIndication(ResumedIndication::new(transaction_identifier, progress)),
            Notice::Report { transaction_identifier, status_report } => Indication::ReportIndication(ReportIndication::new(transaction_identifier, status_report)),
            Notice::Fault {
                transaction_identifier,
                condition_code,
                progress,
            } => Indication::FaultIndication(FaultIndication::new(transaction_identifier, condition_code, progress)),
            Notice::Abandoned {
                transaction_identifier,
                condition_code,
                progress,
            } => Indication::AbandonedIndication(AbandonedIndication::new(transaction_identifier, condition_code, progress)),
            Notice::EndOfFileReceived { transaction_identifier } => Indication::EndOfFileReceivedIndication(EndOfFileReceivedIndication::new(transaction_identifier)),
            Notice::FaultLog(fault_log_entry) => return EntityOutput::FaultLogEntry(fault_log_entry),
        };

        EntityOutput::Indication(indication)
    }
}

impl<Mib: ManagementInformationBase, EntityClock: Clock> Drop for EntityOutputs<'_, '_, '_, Mib, EntityClock> {
    /// CCSDS 727.0-B-5 - 4.11.1 Notice of Completion Procedures
    fn drop(&mut self) {
        self.entity.entity_state.notice_outbox.clear();
        self.entity.release_closed_transactions();
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::ProcedureError;
    use crate::function::cyclic_redundancy_check_procedure::cyclic_redundancy_check_procedure::CyclicRedundancyCheckProcedure;
    use crate::function::management_information_base::DispositionOfIncompleteReceivedFile;
    use crate::function::test_support::TestManagementInformationBase;
    use crate::function::transaction::notice_outbox::NoticeOutbox;
    use crate::function::transaction::transaction_history::TransactionHistory;
    use crate::function::virtual_filestore::VirtualFilestoreResult;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::ProtocolDataUnitDataField;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnit;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveParameterField;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::ResponseRequired;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
    use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;
    use crate::service::cfdp_service::FilestoreRequestParameter;
    use crate::service::cfdp_service::StatusReport;
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::TransactionState;
    use crate::service::cfdp_service::cancel_request::CancelRequest;
    use crate::service::cfdp_service::put_request::PutRequest;
    use crate::service::cfdp_service::report_request::ReportRequest;
    use crate::service::cfdp_service::resume_request::ResumeRequest;
    use crate::service::cfdp_service::suspend_request::SuspendRequest;
    use crate::service::entity::EntityError;
    use crate::service::entity::EntityState;
    use crate::service::entity::entity::Entity;
    use crate::service::entity::entity::EntityOutputs;
    use crate::service::test_support::DELIVERED;
    use crate::service::test_support::Event;
    use crate::service::test_support::TestClock;
    use crate::service::test_support::TestNode;
    use crate::service::test_support::advance;
    use crate::service::test_support::assert_delivered;
    use crate::service::test_support::canceled;
    use crate::service::test_support::directive_code;
    use crate::service::test_support::exchange;
    use crate::service::test_support::file_request;
    use crate::service::test_support::forward;
    use crate::service::test_support::put;
    use crate::service::test_support::request;
    use crate::service::test_support::test_node;
    use crate::service::unitdata_transfer_service::unitdata_indication::UnitdataIndication;

    #[test]
    fn transfers_a_file_in_unacknowledged_mode() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        put(&mut sender, file_request(TransmissionMode::Unacknowledged));

        assert!(sender.is_idle());
        assert!(sender.events().eq([
            Event::Transaction,
            Event::EndOfFileSent,
            Event::TransactionFinished {
                condition_code: ConditionCode::NoError,
                delivery_code: DeliveryCode::DataIncomplete,
                file_status: FileStatus::Unreported,
                transaction_state: TransactionState::Finished,
                filestore_responses: 0,
            },
        ]));

        exchange(&mut sender, &mut receiver, |_| false);

        assert_delivered(&sender, &receiver);
        assert!(receiver.is_idle());
        assert_eq!(receiver.events().next(), Some(Event::MetadataReceived { file_size: Some(60), messages_to_user: 0 }));
        assert_eq!(receiver.entity.next_expiration(), None);
    }

    #[test]
    fn closes_an_unacknowledged_transaction_when_requested() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let mut put_request = file_request(TransmissionMode::Unacknowledged);

        put_request.closure_requested = Some(ClosureRequested::Requested);
        put(&mut sender, put_request);

        assert_eq!(sender.finished(), None);
        assert_eq!(sender.entity.next_expiration(), Some(Duration::from_secs(10)));

        exchange(&mut sender, &mut receiver, |_| false);

        assert_delivered(&sender, &receiver);
        assert_eq!(sender.finished(), Some(DELIVERED));
        assert!(sender.is_idle() && receiver.is_idle());
    }

    #[test]
    fn declares_check_limit_reached_at_the_sending_entity() {
        test_node!(sender, 1);

        let mut put_request = file_request(TransmissionMode::Unacknowledged);

        put_request.closure_requested = Some(ClosureRequested::Requested);
        put(&mut sender, put_request);

        assert_eq!(sender.advance(), Ok(()));
        assert_eq!(sender.finished(), Some(canceled(ConditionCode::CheckLimitReached, FileStatus::Unreported)));
        assert_eq!(sender.directive_codes().last(), Some(Some(DirectiveCode::EndOfFile)));
        assert!(sender.is_idle());
    }

    #[test]
    fn declares_check_limit_reached_at_the_receiving_entity() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let mut lost = true;

        put(&mut sender, file_request(TransmissionMode::Unacknowledged));
        exchange(&mut sender, &mut receiver, |protocol_data_unit| directive_code(protocol_data_unit).is_none() && core::mem::take(&mut lost));

        assert_eq!(receiver.finished(), None);
        assert_eq!(receiver.advance(), Ok(()));
        assert_eq!(receiver.finished(), None);
        assert_eq!(receiver.advance(), Ok(()));
        assert_eq!(receiver.finished(), Some(canceled(ConditionCode::CheckLimitReached, FileStatus::DiscardedDeliberately)));
        assert!(receiver.contains(Event::Discarded));
        assert!(receiver.is_idle());
    }

    #[test]
    fn completes_reordered_unacknowledged_reception_when_the_check_timer_expires() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        put(&mut sender, file_request(TransmissionMode::Unacknowledged));

        let last = sender.protocol_data_unit_count - 1;

        sender.protocol_data_units.swap(1, last);
        sender.protocol_data_unit_lengths.swap(1, last);
        exchange(&mut sender, &mut receiver, |_| false);

        assert_eq!(receiver.finished(), None);
        assert_eq!(receiver.advance(), Ok(()));
        assert_delivered(&sender, &receiver);
    }

    #[test]
    fn transfers_a_file_in_acknowledged_mode() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        put(&mut sender, file_request(TransmissionMode::Acknowledged));

        assert_eq!(sender.directive_codes().filter(|directive_code| directive_code.is_none()).count(), 8);

        exchange(&mut sender, &mut receiver, |_| false);

        assert_delivered(&sender, &receiver);
        assert_eq!(sender.finished(), Some(DELIVERED));
        assert!(sender.is_idle() && receiver.is_idle());
        assert_eq!(sender.entity.next_expiration(), None);
        assert_eq!(receiver.entity.next_expiration(), None);
    }

    #[test]
    fn recovers_from_the_loss_of_any_one_protocol_data_unit() {
        for lost_index in 0..14 {
            for immediate_negative_acknowledgment_mode_enabled in [false, true] {
                test_node!(sender, 1);
                test_node!(receiver, 2);

                receiver.entity.management_information_base.remote.immediate_negative_acknowledgment_mode_enabled = immediate_negative_acknowledgment_mode_enabled;

                let mut index = 0;

                put(&mut sender, file_request(TransmissionMode::Acknowledged));

                let mut lost = |_: &[u8]| {
                    index += 1;

                    index == lost_index + 1
                };

                for _ in 0..8 {
                    exchange(&mut sender, &mut receiver, &mut lost);

                    advance(&mut sender, &mut receiver);
                }

                assert_delivered(&sender, &receiver);
                assert_eq!(sender.finished(), Some(DELIVERED));
                assert!(sender.is_idle() && receiver.is_idle());
            }
        }
    }

    #[test]
    fn recovers_from_random_loss() {
        for seed in 1..200u32 {
            test_node!(sender, 1);
            test_node!(receiver, 2);

            for node in [&mut sender, &mut receiver] {
                node.entity.management_information_base.remote.positive_acknowledgment_timer_expiration_limit = u64::MAX;
                node.entity.management_information_base.remote.negative_acknowledgment_timer_expiration_limit = u64::MAX;
                node.entity.management_information_base.remote.transaction_inactivity_limit = Duration::from_secs(1_000_000);
            }

            let mut random = seed.wrapping_mul(0x9E37_79B9) | 1;

            let mut lost = |_: &[u8]| {
                random ^= random << 13;
                random ^= random >> 17;
                random ^= random << 5;

                random % 100 < 40
            };

            put(&mut sender, file_request(TransmissionMode::Acknowledged));

            for _ in 0..400 {
                exchange(&mut sender, &mut receiver, &mut lost);

                for node in [&mut sender, &mut receiver] {
                    node.event_count = node.event_count.min(40);
                }

                advance(&mut sender, &mut receiver);

                if sender.is_idle() && receiver.is_idle() {
                    break;
                }
            }

            assert!(sender.is_idle() && receiver.is_idle(), "{seed}");
            assert_eq!(receiver.filestore.received_file[..60], sender.filestore.source_file[..60]);
            assert_eq!(receiver.filestore.octets_written, 60);
        }
    }

    #[test]
    fn transfers_an_unbounded_file_with_segment_metadata() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let mut put_request = file_request(TransmissionMode::Acknowledged);

        put_request.segmentation_control = Some(SegmentationControl::RecordBoundariesPreserved);
        sender.filestore.unbounded = true;
        sender.filestore.segment_metadata = &[1, 2];
        put(&mut sender, put_request);

        let header = CfdpProtocolDataUnit::new(&sender.protocol_data_units[1][..sender.protocol_data_unit_lengths[1]]).unwrap().protocol_data_unit_header().unwrap();

        assert_eq!(header.large_file_flag(), LargeFileFlag::LargeFile);
        assert_eq!(header.segmentation_control(), SegmentationControl::RecordBoundariesPreserved);

        exchange(&mut sender, &mut receiver, |_| false);

        assert_delivered(&sender, &receiver);
        assert!(receiver.contains(Event::MetadataReceived { file_size: Some(0), messages_to_user: 0 }));
        assert!(receiver.contains(Event::FileSegmentReceived {
            offset: 0,
            length: 6,
            record_continuation_state: Some(RecordContinuationState::StartOfRecord),
            segment_metadata_length: Some(2),
        }));
    }

    #[test]
    fn transfers_an_empty_file() {
        for transmission_mode in [TransmissionMode::Unacknowledged, TransmissionMode::Acknowledged] {
            test_node!(sender, 1);
            test_node!(receiver, 2);

            sender.filestore.source_file_length = 0;
            put(&mut sender, file_request(transmission_mode));
            exchange(&mut sender, &mut receiver, |_| false);

            assert_delivered(&sender, &receiver);
            assert!(receiver.contains(Event::Completed));
        }
    }

    #[test]
    fn executes_filestore_requests_until_one_fails() {
        let filestore_requests = [
            FilestoreRequestParameter {
                action_code: ActionCode::CreateFile,
                first_file_name: b"a",
                second_file_name: None,
            },
            FilestoreRequestParameter {
                action_code: ActionCode::CreateFile,
                first_file_name: b"b",
                second_file_name: None,
            },
            FilestoreRequestParameter {
                action_code: ActionCode::RenameFile,
                first_file_name: b"a",
                second_file_name: Some(b"c"),
            },
        ];
        let messages_to_user: [&[u8]; 2] = [b"x", b"y"];
        let put_request = PutRequest::new(2, None, None, None, &[], None, Some(TransmissionMode::Acknowledged), None, &messages_to_user, &filestore_requests).unwrap();

        for (failing_filestore_request, executed) in [(None, 3), (Some(1), 2)] {
            test_node!(sender, 1);
            test_node!(receiver, 2);

            receiver.filestore.failing_filestore_request = failing_filestore_request;
            put(&mut sender, put_request);
            exchange(&mut sender, &mut receiver, |_| false);

            let finished = Event::TransactionFinished {
                condition_code: ConditionCode::NoError,
                delivery_code: DeliveryCode::DataComplete,
                file_status: FileStatus::Unreported,
                transaction_state: TransactionState::Finished,
                filestore_responses: 3,
            };

            assert!(receiver.contains(Event::MetadataReceived { file_size: None, messages_to_user: 2 }));
            assert!(!receiver.contains(Event::Completed));
            assert_eq!(receiver.events().filter(|event| matches!(event, Event::Executed(_))).count(), executed);
            assert_eq!(receiver.finished(), Some(finished));
            assert_eq!(sender.finished(), Some(finished));
            assert!(sender.is_idle() && receiver.is_idle());
        }
    }

    #[test]
    fn cancels_from_the_sending_entity() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let transaction_identifier = put(&mut sender, file_request(TransmissionMode::Acknowledged));

        forward(&mut sender, &mut receiver, |protocol_data_unit| directive_code(protocol_data_unit) == Some(DirectiveCode::EndOfFile));

        assert_eq!(request!(sender.cancel_request(CancelRequest::new(transaction_identifier))), Ok(()));

        exchange(&mut sender, &mut receiver, |_| false);

        assert_eq!(sender.finished(), Some(canceled(ConditionCode::CancelRequestReceived, FileStatus::Unreported)));
        assert_eq!(receiver.finished(), Some(canceled(ConditionCode::CancelRequestReceived, FileStatus::DiscardedDeliberately)));
        assert!(receiver.contains(Event::Discarded));
        assert!(sender.is_idle() && receiver.is_idle());
    }

    #[test]
    fn cancels_from_the_receiving_entity() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let transaction_identifier = put(&mut sender, file_request(TransmissionMode::Acknowledged));

        receiver.entity.management_information_base.remote.disposition_of_incomplete_received_file = DispositionOfIncompleteReceivedFile::Retain;
        forward(&mut sender, &mut receiver, |protocol_data_unit| directive_code(protocol_data_unit) == Some(DirectiveCode::EndOfFile));

        assert_eq!(request!(receiver.cancel_request(CancelRequest::new(transaction_identifier))), Ok(()));

        exchange(&mut sender, &mut receiver, |_| false);

        assert_eq!(receiver.finished(), Some(canceled(ConditionCode::CancelRequestReceived, FileStatus::RetainedInFilestoreSuccessfully)));
        assert!(receiver.contains(Event::Retained));
        assert_eq!(sender.finished(), Some(canceled(ConditionCode::CancelRequestReceived, FileStatus::RetainedInFilestoreSuccessfully)));
        assert!(sender.is_idle() && receiver.is_idle());
    }

    #[test]
    fn suspends_and_resumes_the_sending_entity() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let transaction_identifier = TransactionIdentifier::new(1, 7);

        assert_eq!(request!(sender.put_request(file_request(TransmissionMode::Acknowledged))), Ok(()));
        assert_eq!(request!(sender.suspend_request(SuspendRequest::new(transaction_identifier))), Ok(()));
        assert_eq!(request!(sender.suspend_request(SuspendRequest::new(transaction_identifier))), Ok(()));
        assert_eq!(sender.serve(), Ok(()));
        assert_eq!(sender.protocol_data_unit_count, 0);
        assert_eq!(request!(sender.report_request(ReportRequest::new(transaction_identifier))), Ok(()));
        assert!(sender.contains(Event::Report(StatusReport::new(TransactionState::Suspended, 0))));
        assert_eq!(sender.events().filter(|event| *event == Event::Suspended(ConditionCode::SuspendRequestReceived)).count(), 1);
        assert_eq!(request!(sender.resume_request(ResumeRequest::new(transaction_identifier))), Ok(()));
        assert_eq!(request!(sender.resume_request(ResumeRequest::new(transaction_identifier))), Ok(()));
        assert_eq!(sender.serve(), Ok(()));
        assert_eq!(sender.events().filter(|event| *event == Event::Resumed(0)).count(), 1);

        exchange(&mut sender, &mut receiver, |_| false);

        assert_delivered(&sender, &receiver);
    }

    #[test]
    fn delivers_the_file_while_the_receiving_entity_is_suspended() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let transaction_identifier = put(&mut sender, file_request(TransmissionMode::Acknowledged));

        sender.protocol_data_unit_count -= 1;

        let end_of_file = (sender.protocol_data_units[sender.protocol_data_unit_count], sender.protocol_data_unit_lengths[sender.protocol_data_unit_count]);

        forward(&mut sender, &mut receiver, |_| false);

        assert_eq!(request!(receiver.suspend_request(SuspendRequest::new(transaction_identifier))), Ok(()));
        assert_eq!(receiver.entity.next_expiration(), None);

        (sender.protocol_data_units[0], sender.protocol_data_unit_lengths[0]) = end_of_file;
        sender.protocol_data_unit_count = 1;
        forward(&mut sender, &mut receiver, |_| false);

        assert_delivered(&sender, &receiver);
        assert!(receiver.directive_codes().eq([Some(DirectiveCode::Acknowledgment)]));
        assert_eq!(request!(receiver.resume_request(ResumeRequest::new(transaction_identifier))), Ok(()));
        assert!(receiver.directive_codes().eq([Some(DirectiveCode::Acknowledgment), Some(DirectiveCode::Finished)]));
    }

    #[test]
    fn freezes_and_thaws_with_the_link_state() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        assert_eq!(request!(sender.stop_transmission(2)), Ok(()));

        put(&mut sender, file_request(TransmissionMode::Acknowledged));

        assert_eq!(sender.protocol_data_unit_count, 0);
        assert_eq!(request!(sender.start_transmission(2)), Ok(()));
        assert_eq!(sender.serve(), Ok(()));
        assert_eq!(request!(receiver.stop_reception(1)), Ok(()));

        forward(&mut sender, &mut receiver, |protocol_data_unit| directive_code(protocol_data_unit) == Some(DirectiveCode::Metadata));

        assert!(receiver.directive_codes().eq([Some(DirectiveCode::Acknowledgment)]));
        assert_eq!(receiver.entity.next_expiration(), None);
        assert_eq!(request!(receiver.start_reception(1)), Ok(()));
        assert!(receiver.directive_codes().eq([Some(DirectiveCode::Acknowledgment), Some(DirectiveCode::NegativeAcknowledgment)]));

        exchange(&mut sender, &mut receiver, |_| false);

        assert_delivered(&sender, &receiver);
        assert!(!sender.events().chain(receiver.events()).any(|event| matches!(event, Event::Suspended(_) | Event::Resumed(_))));
    }

    #[test]
    fn rejects_more_remote_entities_than_the_pool_holds() {
        test_node!(sender, 1);

        assert_eq!(request!(sender.stop_transmission(2)), Ok(()));
        assert_eq!(request!(sender.stop_reception(3)), Ok(()));
        assert_eq!(request!(sender.stop_transmission(4)), Err(EntityError::ProcedureError(ProcedureError::RemoteEntityPoolFull)));
        assert_eq!(request!(sender.start_transmission(2)), Ok(()));
        assert_eq!(request!(sender.stop_transmission(4)), Ok(()));
    }

    fn abandon_silently(node: &mut TestNode<'_>, transaction_identifier: TransactionIdentifier) {
        node.protocol_data_unit_count = 0;

        assert_eq!(request!(node.abandon(transaction_identifier)), Ok(()));
        assert!(node.contains(Event::Abandoned(ConditionCode::CancelRequestReceived)));
        assert_eq!(node.serve(), Ok(()));
        assert_eq!(node.entity.next_expiration(), None);
        assert_eq!(request!(node.expire_timers()), Ok(()));
        assert_eq!(node.protocol_data_unit_count, 0);
        assert_eq!(node.entity.transaction_status(transaction_identifier), TransactionStatus::Terminated);
        assert_eq!(request!(node.abandon(transaction_identifier)), Err(EntityError::ProcedureError(ProcedureError::UnknownTransaction)));
    }

    #[test]
    fn abandons_a_transaction_that_never_issued_a_protocol_data_unit() {
        for transmission_mode in [TransmissionMode::Unacknowledged, TransmissionMode::Acknowledged] {
            test_node!(sender, 1);

            let transaction_identifier = TransactionIdentifier::new(1, 7);

            drop(sender.entity.put_request(file_request(transmission_mode)));

            assert_eq!(request!(sender.suspend_request(SuspendRequest::new(transaction_identifier))), Ok(()));
            assert_eq!(sender.protocol_data_unit_count, 0);

            abandon_silently(&mut sender, transaction_identifier);

            assert!(sender.is_idle());
        }
    }

    #[test]
    fn abandons_a_sending_transaction() {
        for transmission_mode in [TransmissionMode::Unacknowledged, TransmissionMode::Acknowledged] {
            for (suspended, frozen, canceled) in [(false, false, false), (true, false, false), (false, true, false), (false, false, true)] {
                test_node!(sender, 1);

                let transaction_identifier = TransactionIdentifier::new(1, 7);

                // The result of opening the source file is outstanding.
                assert_eq!(request!(sender.put_request(file_request(transmission_mode))), Ok(()));

                if suspended {
                    assert_eq!(request!(sender.suspend_request(SuspendRequest::new(transaction_identifier))), Ok(()));
                }

                if frozen {
                    assert_eq!(request!(sender.stop_transmission(2)), Ok(()));
                }

                if canceled {
                    assert_eq!(request!(sender.cancel_request(CancelRequest::new(transaction_identifier))), Ok(()));
                }

                if canceled && transmission_mode == TransmissionMode::Unacknowledged {
                    assert_eq!(request!(sender.abandon(transaction_identifier)), Err(EntityError::ProcedureError(ProcedureError::UnknownTransaction)));

                    continue;
                }

                abandon_silently(&mut sender, transaction_identifier);

                assert!(sender.is_idle());
            }
        }
    }

    #[test]
    fn abandons_a_sending_transaction_that_awaits_an_acknowledgment() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let transaction_identifier = put(&mut sender, file_request(TransmissionMode::Acknowledged));

        assert!(sender.entity.next_expiration().is_some());

        forward(&mut sender, &mut receiver, |_| false);
        abandon_silently(&mut sender, transaction_identifier);
        exchange(&mut sender, &mut receiver, |_| false);

        assert_delivered(&sender, &receiver);
        assert_eq!(sender.finished(), None);
        assert!(sender.is_idle() && receiver.is_idle());
    }

    #[test]
    fn abandons_a_receiving_transaction() {
        for transmission_mode in [TransmissionMode::Unacknowledged, TransmissionMode::Acknowledged] {
            for (suspended, frozen) in [(false, false), (true, false), (false, true)] {
                for (disposition_of_incomplete_received_file, event) in [(DispositionOfIncompleteReceivedFile::Discard, Event::Discarded), (DispositionOfIncompleteReceivedFile::Retain, Event::Retained)] {
                    test_node!(sender, 1);
                    test_node!(receiver, 2);

                    receiver.entity.management_information_base.remote.disposition_of_incomplete_received_file = disposition_of_incomplete_received_file;

                    let transaction_identifier = put(&mut sender, file_request(transmission_mode));

                    forward(&mut sender, &mut receiver, |protocol_data_unit| directive_code(protocol_data_unit) == Some(DirectiveCode::EndOfFile));

                    if suspended {
                        assert_eq!(request!(receiver.suspend_request(SuspendRequest::new(transaction_identifier))), Ok(()));
                    }

                    if frozen {
                        assert_eq!(request!(receiver.stop_reception(1)), Ok(()));
                    }

                    abandon_silently(&mut receiver, transaction_identifier);

                    assert!(receiver.contains(event));
                    assert_eq!(receiver.finished(), None);
                    assert!(receiver.is_idle());
                }
            }
        }
    }

    #[test]
    fn keeps_the_complete_file_of_an_abandoned_receiving_transaction() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let transaction_identifier = put(&mut sender, file_request(TransmissionMode::Acknowledged));

        forward(&mut sender, &mut receiver, |_| false);

        assert_delivered(&sender, &receiver);
        assert!(!receiver.is_idle());

        abandon_silently(&mut receiver, transaction_identifier);

        assert!(receiver.contains(Event::Completed));
        assert!(!receiver.contains(Event::Discarded));
        assert!(receiver.is_idle());
    }

    #[test]
    fn issues_no_pending_acknowledgment_of_an_abandoned_transaction() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let transaction_identifier = put(&mut sender, file_request(TransmissionMode::Acknowledged));

        let end_of_file_index = sender.protocol_data_unit_count - 1;
        let end_of_file = sender.protocol_data_units[end_of_file_index];
        let end_of_file_length = sender.protocol_data_unit_lengths[end_of_file_index];

        forward(&mut sender, &mut receiver, |protocol_data_unit| directive_code(protocol_data_unit) != Some(DirectiveCode::Metadata));
        drop(receiver.entity.unitdata_indication(UnitdataIndication::new(&end_of_file[..end_of_file_length], 0)));
        abandon_silently(&mut receiver, transaction_identifier);

        test_node!(receiver, 2);
        test_node!(sender, 1);

        let transaction_identifier = put(&mut sender, file_request(TransmissionMode::Acknowledged));

        forward(&mut sender, &mut receiver, |_| false);

        let finished_index = receiver.protocol_data_unit_count - 1;

        assert_eq!(directive_code(&receiver.protocol_data_units[finished_index][..receiver.protocol_data_unit_lengths[finished_index]]), Some(DirectiveCode::Finished));

        drop(sender.entity.unitdata_indication(UnitdataIndication::new(&receiver.protocol_data_units[finished_index][..receiver.protocol_data_unit_lengths[finished_index]], 0)));

        sender.protocol_data_unit_count = 0;

        // The Finished PDU already completed the transaction, so there is nothing left to abandon.
        assert_eq!(request!(sender.abandon(transaction_identifier)), Ok(()));
        assert_eq!(sender.protocol_data_unit_count, 0);
        assert!(sender.is_idle());
    }

    #[test]
    fn abandons_one_of_two_transactions() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let transaction_identifier = put(&mut sender, file_request(TransmissionMode::Acknowledged));

        sender.protocol_data_unit_count = 0;

        put(&mut sender, file_request(TransmissionMode::Acknowledged));

        assert_eq!(request!(sender.abandon(transaction_identifier)), Ok(()));

        exchange(&mut sender, &mut receiver, |_| false);

        assert_delivered(&sender, &receiver);
        assert_eq!(sender.finished(), Some(DELIVERED));
        assert!(sender.is_idle() && receiver.is_idle());
    }

    #[test]
    fn abandons_a_transaction_whose_cancellation_is_not_acknowledged() {
        test_node!(sender, 1);

        put(&mut sender, file_request(TransmissionMode::Acknowledged));

        for _ in 0..3 {
            assert_eq!(sender.advance(), Ok(()));
        }

        assert_eq!(sender.finished(), Some(canceled(ConditionCode::PositiveAcknowledgmentLimitReached, FileStatus::Unreported)));

        for _ in 0..3 {
            assert_eq!(sender.advance(), Ok(()));
        }

        assert!(sender.contains(Event::FaultLog(ConditionCode::PositiveAcknowledgmentLimitReached, HandlerCode::AbandonTransaction)));
        assert_eq!(sender.events().last(), Some(Event::Abandoned(ConditionCode::PositiveAcknowledgmentLimitReached)));
        assert_eq!(sender.directive_codes().filter(|directive_code| *directive_code == Some(DirectiveCode::EndOfFile)).count(), 6);
        assert!(sender.is_idle());
    }

    #[test]
    fn declares_nak_limit_reached() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        put(&mut sender, file_request(TransmissionMode::Acknowledged));
        forward(&mut sender, &mut receiver, |protocol_data_unit| directive_code(protocol_data_unit) == Some(DirectiveCode::Metadata));

        assert_eq!(receiver.advance(), Ok(()));
        assert_eq!(receiver.finished(), None);
        assert_eq!(receiver.advance(), Ok(()));
        assert_eq!(receiver.finished(), Some(canceled(ConditionCode::NakLimitReached, FileStatus::DiscardedDeliberately)));
        assert!(receiver.directive_codes().eq([
            Some(DirectiveCode::Acknowledgment),
            Some(DirectiveCode::NegativeAcknowledgment),
            Some(DirectiveCode::NegativeAcknowledgment),
            Some(DirectiveCode::Finished)
        ]));
    }

    #[test]
    fn detects_inactivity_at_both_ends() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        put(&mut sender, file_request(TransmissionMode::Acknowledged));
        sender.protocol_data_unit_count = 1;
        forward(&mut sender, &mut receiver, |_| false);

        assert_eq!(receiver.entity.next_expiration(), Some(Duration::from_secs(1000)));
        assert_eq!(receiver.advance(), Ok(()));
        assert_eq!(receiver.finished(), Some(canceled(ConditionCode::InactivityDetected, FileStatus::Unreported)));

        test_node!(sender, 1);
        test_node!(receiver, 2);

        put(&mut sender, file_request(TransmissionMode::Acknowledged));
        forward(&mut sender, &mut receiver, |_| false);
        forward(&mut receiver, &mut sender, |protocol_data_unit| directive_code(protocol_data_unit) == Some(DirectiveCode::Finished));

        assert_eq!(sender.entity.next_expiration(), Some(Duration::from_secs(1000)));
        assert_eq!(sender.advance(), Ok(()));
        assert_eq!(sender.finished(), Some(canceled(ConditionCode::InactivityDetected, FileStatus::Unreported)));
    }

    #[test]
    fn responds_to_prompts_and_monitors_progress() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let transaction_identifier = put(&mut sender, file_request(TransmissionMode::Acknowledged));

        sender.entity.management_information_base.remote.keep_alive_discrepancy_limit = Some(20);
        sender.set_fault_handler(ConditionCode::KeepAliveLimitReached, HandlerCode::IgnoreError);
        sender.protocol_data_unit_count = 3;

        assert_eq!(request!(sender.prompt(transaction_identifier, ResponseRequired::KeepAlive)), Ok(()));
        assert_eq!(request!(sender.prompt(transaction_identifier, ResponseRequired::NegativeAcknowledgment)), Ok(()));

        let mut file_data_count = 0;

        forward(&mut sender, &mut receiver, |protocol_data_unit| {
            file_data_count += usize::from(directive_code(protocol_data_unit).is_none());

            directive_code(protocol_data_unit).is_none() && file_data_count == 1
        });

        assert!(receiver.directive_codes().eq([Some(DirectiveCode::KeepAlive), Some(DirectiveCode::NegativeAcknowledgment)]));

        forward(&mut receiver, &mut sender, |_| false);

        assert!(sender.contains(Event::Fault(ConditionCode::KeepAliveLimitReached)));
        assert_eq!(sender.serve(), Ok(()));
        assert!(sender.directive_codes().eq([None]));
        assert_eq!(request!(receiver.issue_negative_acknowledgment(transaction_identifier)), Ok(()));
        assert!(receiver.directive_codes().eq([Some(DirectiveCode::NegativeAcknowledgment)]));
    }

    #[test]
    fn issues_keep_alive_periodically_until_the_end_of_file() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        receiver.entity.management_information_base.remote.keep_alive_interval = Some(Duration::from_secs(3));
        put(&mut sender, file_request(TransmissionMode::Acknowledged));

        let count = sender.protocol_data_unit_count;

        sender.protocol_data_unit_count = 1;
        forward(&mut sender, &mut receiver, |_| false);

        for expiration in [3, 6] {
            assert_eq!(receiver.advance(), Ok(()));
            assert_eq!(receiver.entity.clock.now, Duration::from_secs(expiration));
        }

        assert!(receiver.directive_codes().eq([Some(DirectiveCode::KeepAlive); 2]));

        sender.protocol_data_unit_count = count;
        exchange(&mut sender, &mut receiver, |_| false);

        assert_delivered(&sender, &receiver);
    }

    fn corrupt_checksum(sender: &mut TestNode<'_>) {
        for state in sender.entity.entity_state.sending_transactions.iter_mut().filter_map(|sending_transaction| sending_transaction.state.as_mut()) {
            state.file_checksum = 1;
        }
    }

    #[test]
    fn completes_with_an_ignored_checksum_failure() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        receiver.set_fault_handler(ConditionCode::FileChecksumFailure, HandlerCode::IgnoreError);

        assert_eq!(request!(sender.put_request(file_request(TransmissionMode::Acknowledged))), Ok(()));

        corrupt_checksum(&mut sender);

        assert_eq!(sender.serve(), Ok(()));

        exchange(&mut sender, &mut receiver, |_| false);

        assert!(receiver.contains(Event::Fault(ConditionCode::FileChecksumFailure)));
        assert_eq!(
            receiver.finished(),
            Some(Event::TransactionFinished {
                condition_code: ConditionCode::FileChecksumFailure,
                delivery_code: DeliveryCode::DataIncomplete,
                file_status: FileStatus::RetainedInFilestoreSuccessfully,
                transaction_state: TransactionState::Finished,
                filestore_responses: 0,
            })
        );
        assert_eq!(sender.finished(), Some(canceled(ConditionCode::FileChecksumFailure, FileStatus::RetainedInFilestoreSuccessfully)));
    }

    #[test]
    fn handles_a_checksum_failure_with_each_handler() {
        for (transmission_mode, handler_code, expected) in [
            (TransmissionMode::Acknowledged, HandlerCode::IssueNoticeOfCancellation, canceled(ConditionCode::FileChecksumFailure, FileStatus::DiscardedDeliberately)),
            (TransmissionMode::Acknowledged, HandlerCode::IssueNoticeOfSuspension, Event::Suspended(ConditionCode::FileChecksumFailure)),
            (TransmissionMode::Acknowledged, HandlerCode::AbandonTransaction, Event::Abandoned(ConditionCode::FileChecksumFailure)),
            (TransmissionMode::Unacknowledged, HandlerCode::IssueNoticeOfSuspension, Event::FaultLog(ConditionCode::FileChecksumFailure, HandlerCode::IssueNoticeOfSuspension)),
        ] {
            test_node!(sender, 1);
            test_node!(receiver, 2);

            receiver.set_fault_handler(ConditionCode::FileChecksumFailure, handler_code);

            assert_eq!(request!(sender.put_request(file_request(transmission_mode))), Ok(()));

            corrupt_checksum(&mut sender);

            assert_eq!(sender.serve(), Ok(()));

            exchange(&mut sender, &mut receiver, |_| false);

            assert!(receiver.contains(expected), "{handler_code:?}");
            assert!(!receiver.contains(Event::Completed));
            assert_eq!(receiver.contains(Event::Suspended(ConditionCode::FileChecksumFailure)), expected == Event::Suspended(ConditionCode::FileChecksumFailure));

            if transmission_mode == TransmissionMode::Unacknowledged {
                assert_eq!(receiver.entity.next_expiration(), Some(Duration::from_secs(10)));
            }
        }
    }

    #[test]
    fn substitutes_unsupported_checksum_types() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        sender.entity.management_information_base.remote.default_type_of_checksum = 3;
        sender.set_fault_handler(ConditionCode::UnsupportedChecksumType, HandlerCode::IgnoreError);
        put(&mut sender, file_request(TransmissionMode::Acknowledged));

        assert!(sender.contains(Event::Fault(ConditionCode::UnsupportedChecksumType)));

        exchange(&mut sender, &mut receiver, |_| false);

        assert_delivered(&sender, &receiver);

        test_node!(sender, 1);
        test_node!(receiver, 2);

        receiver.set_fault_handler(ConditionCode::UnsupportedChecksumType, HandlerCode::IgnoreError);

        assert_eq!(request!(sender.put_request(file_request(TransmissionMode::Acknowledged))), Ok(()));

        sender.entity.entity_state.sending_transactions[0].state.as_mut().unwrap().checksum_type = 2;

        assert_eq!(sender.serve(), Ok(()));

        exchange(&mut sender, &mut receiver, |_| false);

        let finished = Some(Event::TransactionFinished {
            condition_code: ConditionCode::UnsupportedChecksumType,
            delivery_code: DeliveryCode::DataComplete,
            file_status: FileStatus::RetainedInFilestoreSuccessfully,
            transaction_state: TransactionState::Finished,
            filestore_responses: 0,
        });

        assert!(receiver.contains(Event::Fault(ConditionCode::UnsupportedChecksumType)));
        assert_eq!(receiver.finished(), finished);
        assert_eq!(sender.finished(), finished);
    }

    #[test]
    fn declares_file_size_error() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        assert_eq!(request!(sender.put_request(file_request(TransmissionMode::Acknowledged))), Ok(()));
        assert_eq!(sender.serve(), Ok(()));

        let end_of_file = sender.protocol_data_unit_count - 1;
        let length = sender.protocol_data_unit_lengths[end_of_file];
        let protocol_data_unit = &mut sender.protocol_data_units[end_of_file][..length];

        protocol_data_unit[length - 3] = 30;

        assert_eq!(CyclicRedundancyCheckProcedure.insert(protocol_data_unit), Ok(()));

        exchange(&mut sender, &mut receiver, |_| false);

        assert_eq!(receiver.finished(), Some(canceled(ConditionCode::FileSizeError, FileStatus::DiscardedDeliberately)));
    }

    #[test]
    fn declares_filestore_rejection() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        receiver.filestore.reject_complete = true;
        put(&mut sender, file_request(TransmissionMode::Acknowledged));
        exchange(&mut sender, &mut receiver, |_| false);

        assert_eq!(receiver.finished(), Some(canceled(ConditionCode::FilestoreRejection, FileStatus::DiscardedDueToFilestoreRejection)));
        assert_eq!(sender.finished(), Some(canceled(ConditionCode::FilestoreRejection, FileStatus::DiscardedDueToFilestoreRejection)));

        test_node!(sender, 1);

        sender.filestore.reject_open = true;
        put(&mut sender, file_request(TransmissionMode::Unacknowledged));

        assert_eq!(sender.finished(), Some(canceled(ConditionCode::FilestoreRejection, FileStatus::Unreported)));
        assert!(sender.is_idle());
    }

    #[test]
    fn retries_a_rejected_source_file_on_resume() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        sender.set_fault_handler(ConditionCode::FilestoreRejection, HandlerCode::IssueNoticeOfSuspension);
        sender.filestore.reject_open = true;

        let transaction_identifier = put(&mut sender, file_request(TransmissionMode::Acknowledged));

        assert!(sender.contains(Event::Suspended(ConditionCode::FilestoreRejection)));

        sender.filestore.reject_open = false;

        assert_eq!(request!(sender.resume_request(ResumeRequest::new(transaction_identifier))), Ok(()));
        assert_eq!(sender.serve(), Ok(()));

        exchange(&mut sender, &mut receiver, |_| false);

        assert_delivered(&sender, &receiver);
    }

    #[test]
    fn declares_invalid_file_structure() {
        test_node!(sender, 1);

        sender.filestore.record_structure_observable = false;
        put(&mut sender, file_request(TransmissionMode::Unacknowledged));

        assert_eq!(sender.finished(), Some(canceled(ConditionCode::InvalidFileStructure, FileStatus::Unreported)));
    }

    fn transaction_status(node: &TestNode<'_>) -> TransactionStatus {
        let cfdp_protocol_data_unit = CfdpProtocolDataUnit::new(&node.protocol_data_units[0][..node.protocol_data_unit_lengths[0]]).unwrap();

        let file_directive = match cfdp_protocol_data_unit.protocol_data_unit_data_field().unwrap() {
            ProtocolDataUnitDataField::FileDirective(file_directive) => file_directive,
            ProtocolDataUnitDataField::FileData(_) => panic!(),
        };

        match file_directive.directive_parameter_field().unwrap() {
            DirectiveParameterField::Acknowledgment(acknowledgment) => acknowledgment.transaction_status(),
            _ => panic!(),
        }
    }

    #[test]
    fn reports_the_status_of_a_transaction() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let transaction_identifier = TransactionIdentifier::new(1, 7);

        assert_eq!(sender.entity.transaction_status(transaction_identifier), TransactionStatus::Unrecognized);

        put(&mut sender, file_request(TransmissionMode::Acknowledged));

        assert_eq!(sender.entity.transaction_status(transaction_identifier), TransactionStatus::Active);

        exchange(&mut sender, &mut receiver, |_| false);

        assert_eq!(sender.entity.transaction_status(transaction_identifier), TransactionStatus::Terminated);
        assert_eq!(receiver.entity.transaction_status(transaction_identifier), TransactionStatus::Terminated);
    }

    #[test]
    fn acknowledges_protocol_data_units_of_terminated_transactions() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        put(&mut sender, file_request(TransmissionMode::Acknowledged));

        let last = sender.protocol_data_unit_count - 1;
        let end_of_file = sender.protocol_data_units[last];
        let end_of_file = &end_of_file[..sender.protocol_data_unit_lengths[last]];

        exchange(&mut sender, &mut receiver, |_| false);

        assert_eq!(request!(receiver.unitdata_indication(UnitdataIndication::new(end_of_file, 0))), Ok(()));
        assert!(receiver.is_idle());
        assert_eq!(receiver.protocol_data_unit_count, 1);
        assert_eq!(transaction_status(&receiver), TransactionStatus::Terminated);
    }

    #[test]
    fn acknowledges_the_cancellation_of_an_unrecognized_transaction() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let transaction_identifier = put(&mut sender, file_request(TransmissionMode::Acknowledged));

        sender.protocol_data_unit_count = 0;

        assert_eq!(request!(sender.cancel_request(CancelRequest::new(transaction_identifier))), Ok(()));

        forward(&mut sender, &mut receiver, |_| false);

        assert!(receiver.is_idle());
        assert_eq!(receiver.event_count, 0);
        assert_eq!(transaction_status(&receiver), TransactionStatus::Unrecognized);

        forward(&mut receiver, &mut sender, |_| false);

        assert!(sender.is_idle());
    }

    #[test]
    fn divides_a_negative_acknowledgment_among_protocol_data_units() {
        test_node!(sender, 1);
        test_node!(receiver, 2, 32);

        let mut index = 0;

        put(&mut sender, file_request(TransmissionMode::Acknowledged));
        forward(&mut sender, &mut receiver, |protocol_data_unit| {
            index += 1;

            directive_code(protocol_data_unit).is_none() && index % 2 == 0
        });

        assert!(receiver.directive_codes().filter(|directive_code| *directive_code == Some(DirectiveCode::NegativeAcknowledgment)).count() > 1);

        exchange(&mut sender, &mut receiver, |_| false);

        assert_delivered(&sender, &receiver);
    }

    #[test]
    fn rejects_invalid_requests() {
        test_node!(sender, 1);

        let transaction_identifier = TransactionIdentifier::new(1, 1);
        let unknown_transaction = Err(EntityError::ProcedureError(ProcedureError::UnknownTransaction));

        assert_eq!(request!(sender.cancel_request(CancelRequest::new(transaction_identifier))), unknown_transaction);
        assert_eq!(request!(sender.abandon(transaction_identifier)), unknown_transaction);
        assert_eq!(request!(sender.suspend_request(SuspendRequest::new(transaction_identifier))), unknown_transaction);
        assert_eq!(request!(sender.resume_request(ResumeRequest::new(transaction_identifier))), unknown_transaction);
        assert_eq!(request!(sender.report_request(ReportRequest::new(transaction_identifier))), unknown_transaction);
        assert_eq!(request!(sender.prompt(transaction_identifier, ResponseRequired::KeepAlive)), unknown_transaction);
        assert_eq!(request!(sender.issue_negative_acknowledgment(transaction_identifier)), unknown_transaction);

        let mut put_request = file_request(TransmissionMode::Acknowledged);

        put_request.destination_entity_identifier = 9;

        assert_eq!(request!(sender.put_request(put_request)), Err(EntityError::ProcedureError(ProcedureError::UnknownRemoteEntity)));

        put(&mut sender, file_request(TransmissionMode::Acknowledged));
        put(&mut sender, file_request(TransmissionMode::Acknowledged));

        assert_eq!(request!(sender.put_request(file_request(TransmissionMode::Acknowledged))), Err(EntityError::ProcedureError(ProcedureError::SendingTransactionPoolFull)));
    }

    #[test]
    fn rejects_a_transmission_buffer_that_cannot_hold_the_metadata() {
        test_node!(sender, 1, 38);

        assert_eq!(request!(sender.put_request(file_request(TransmissionMode::Acknowledged))), Err(EntityError::ProcedureError(ProcedureError::TransmissionBufferTooSmall)));
        assert!(sender.is_idle());
        assert_eq!(sender.entity.next_transaction_sequence_number(), 7);
    }

    #[test]
    fn rejects_an_unsupported_protocol_version() {
        test_node!(sender, 1);

        sender.entity.management_information_base.remote.protocol_version_number = 0;

        assert_eq!(request!(sender.put_request(file_request(TransmissionMode::Acknowledged))), Err(EntityError::ProcedureError(ProcedureError::UnsupportedProtocolVersion)));
    }

    #[test]
    fn discards_nonconforming_protocol_data_units() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        put(&mut sender, file_request(TransmissionMode::Acknowledged));

        let metadata = sender.protocol_data_units[0];
        let metadata = &metadata[..sender.protocol_data_unit_lengths[0]];
        let mut corrupted = [0u8; 128];
        let corrupted = &mut corrupted[..metadata.len()];

        corrupted.copy_from_slice(metadata);
        corrupted[metadata.len() - 1] ^= 1;

        assert_eq!(request!(receiver.unitdata_indication(UnitdataIndication::new(corrupted, 0))), Ok(()));
        assert_eq!(request!(sender.unitdata_indication(UnitdataIndication::new(metadata, 0))), Ok(()));
        assert!(matches!(request!(receiver.unitdata_indication(UnitdataIndication::new(&metadata[..metadata.len() - 1], 0))), Err(EntityError::CfdpProtocolDataUnitError(_))));
        assert!(matches!(request!(receiver.unitdata_indication(UnitdataIndication::new(&[], 0))), Err(EntityError::CfdpProtocolDataUnitError(_))));
        assert!(receiver.is_idle());
    }

    #[test]
    fn rejects_receptions_beyond_the_pool() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        for transaction_sequence_number in 7..10 {
            put(&mut sender, file_request(TransmissionMode::Unacknowledged));

            let metadata = sender.protocol_data_units[0];
            let metadata = &metadata[..sender.protocol_data_unit_lengths[0]];
            let result = request!(receiver.unitdata_indication(UnitdataIndication::new(metadata, 0)));

            sender.protocol_data_unit_count = 0;

            assert_eq!(result, if transaction_sequence_number < 9 { Ok(()) } else { Err(EntityError::ProcedureError(ProcedureError::ReceivingTransactionPoolFull)) });
        }
    }

    #[test]
    fn rejects_invalid_identifier_lengths() {
        for (length_of_entity_identifiers, length_of_transaction_sequence_number, next_transaction_sequence_number) in [(0, 1, 0), (9, 1, 0), (1, 0, 0), (1, 9, 0), (1, 1, 256)] {
            let entity_state = EntityState {
                sending_transactions: &mut [],
                receiving_transactions: &mut [],
                remote_entities: &mut [],
                notice_outbox: NoticeOutbox::new(&mut []),
                transaction_history: TransactionHistory::new(&mut []),
                transmission_buffer: &mut [],
            };

            assert!(matches!(
                Entity::new(TestManagementInformationBase::new(1), TestClock::default(), entity_state, length_of_entity_identifiers, length_of_transaction_sequence_number, next_transaction_sequence_number),
                Err(ProcedureError::InvalidIdentifierLength)
            ));
        }
    }

    fn poll_all(mut entity_outputs: EntityOutputs<'_, '_, '_, TestManagementInformationBase, TestClock>) {
        for _ in 0..10_000 {
            match entity_outputs.poll() {
                Ok(Some(_)) => {},
                _ => return,
            }
        }

        panic!("outputs never end");
    }

    #[test]
    fn withstands_corrupt_protocol_data_units() {
        let mut random = 0x2545_F491_4F6C_DD1Du64;
        let mut next = || {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            random as usize
        };

        for transmission_mode in [TransmissionMode::Acknowledged, TransmissionMode::Unacknowledged] {
            test_node!(sender, 1);
            test_node!(receiver, 2);

            sender.entity.management_information_base.remote.cyclic_redundancy_checks_required_on_transmission = false;
            receiver.entity.management_information_base.remote.cyclic_redundancy_checks_required_on_transmission = false;

            put(&mut sender, file_request(transmission_mode));

            sender.protocol_data_units[1] = [0; 128];
            sender.protocol_data_unit_lengths[1] = 0;

            let mut corpus = [([0u8; 128], 0usize); 64];
            let mut corpus_length = 0;

            for index in (0..sender.protocol_data_unit_count).filter(|index| *index != 1) {
                corpus[corpus_length] = (sender.protocol_data_units[index], sender.protocol_data_unit_lengths[index]);
                corpus_length += 1;
            }

            forward(&mut sender, &mut receiver, |protocol_data_unit| protocol_data_unit.is_empty());

            for index in 0..receiver.protocol_data_unit_count {
                corpus[corpus_length] = (receiver.protocol_data_units[index], receiver.protocol_data_unit_lengths[index]);
                corpus_length += 1;
            }

            for iteration in 0..20_000 {
                let (mut protocol_data_unit, length) = corpus[next() % corpus_length];

                for _ in 0..next() % 4 {
                    protocol_data_unit[next() % length] = next() as u8;
                }

                let length = if next() % 8 == 0 { next() % (length + 1) } else { length };

                for node in [&mut sender, &mut receiver] {
                    poll_all(node.entity.unitdata_indication(UnitdataIndication::new(&protocol_data_unit[..length], 0)));

                    let transaction_identifier = TransactionIdentifier::new(1, 7);

                    match next() % 64 {
                        0 => poll_all(node.entity.virtual_filestore_result(VirtualFilestoreResult::ReceivedFileCompleted { transaction_identifier })),
                        1 => poll_all(node.entity.virtual_filestore_result(VirtualFilestoreResult::ReceivedFileRead {
                            transaction_identifier,
                            offset: next() as u64 % 64,
                            file_data: &[0; 9],
                        })),
                        2 => poll_all(node.entity.suspend_request(SuspendRequest::new(transaction_identifier))),
                        3 => poll_all(node.entity.resume_request(ResumeRequest::new(transaction_identifier))),
                        4 => poll_all(node.entity.cancel_request(CancelRequest::new(transaction_identifier))),
                        5 => {
                            if let Some(now) = node.entity.next_expiration() {
                                node.entity.clock.now = now;
                            }

                            poll_all(node.entity.expire_timers());
                        },
                        6 => poll_all(node.entity.abandon(transaction_identifier)),
                        _ => {},
                    }
                }

                if iteration % 512 == 0 && sender.entity.sending_transaction_index(TransactionIdentifier::new(1, 7)).is_none() {
                    poll_all(sender.entity.put_request(file_request(transmission_mode)));
                }
            }
        }
    }
}
