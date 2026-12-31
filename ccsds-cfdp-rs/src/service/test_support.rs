use core::time::Duration;

use crate::function::test_support::TestManagementInformationBase;
use crate::function::virtual_filestore::VirtualFilestoreRequest;
use crate::function::virtual_filestore::VirtualFilestoreResult;
use crate::protocol_data_unit::cfdp_protocol_data_unit::ProtocolDataUnitDataField;
use crate::protocol_data_unit::cfdp_protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnit;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::DirectiveCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;
use crate::protocol_data_unit::type_length_value_parameter::filestore_response::StatusCode;
use crate::service::cfdp_service::Indication;
use crate::service::cfdp_service::StatusReport;
use crate::service::cfdp_service::TransactionIdentifier;
use crate::service::cfdp_service::TransactionState;
use crate::service::cfdp_service::put_request::PutRequest;
use crate::service::entity::Clock;
use crate::service::entity::EntityError;
use crate::service::entity::EntityOutput;
use crate::service::entity::entity::Entity;
use crate::service::entity::entity::EntityOutputs;
use crate::service::unitdata_transfer_service::unitdata_indication::UnitdataIndication;

pub(crate) const FILE_CAPACITY: usize = 256;
const QUEUE_CAPACITY: usize = 64;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct TestClock {
    pub(crate) now: Duration,
}

impl Clock for TestClock {
    fn now(&self) -> Duration {
        self.now
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Event {
    Transaction,
    EndOfFileSent,
    TransactionFinished { condition_code: ConditionCode, delivery_code: DeliveryCode, file_status: FileStatus, transaction_state: TransactionState, filestore_responses: usize },
    MetadataReceived { file_size: Option<u64>, messages_to_user: usize },
    FileSegmentReceived { offset: u64, length: u64, record_continuation_state: Option<RecordContinuationState>, segment_metadata_length: Option<usize> },
    Suspended(ConditionCode),
    Resumed(u64),
    Report(StatusReport),
    Fault(ConditionCode),
    Abandoned(ConditionCode),
    EndOfFileReceived,
    FaultLog(ConditionCode, HandlerCode),
    Completed,
    Retained,
    Discarded,
    Executed(ActionCode),
}

#[derive(Debug, Clone, Copy)]
enum Request {
    Open(TransactionIdentifier),
    Read(TransactionIdentifier, u64, usize),
    ReadReceived(TransactionIdentifier, u64, usize),
    Complete(TransactionIdentifier),
    Execute(TransactionIdentifier),
}

/// A virtual filestore holding one source file and one received file.
pub(crate) struct TestFilestore {
    pub(crate) source_file: [u8; FILE_CAPACITY],
    pub(crate) source_file_length: usize,
    pub(crate) unbounded: bool,
    pub(crate) record_structure_observable: bool,
    pub(crate) reject_open: bool,
    pub(crate) reject_complete: bool,
    pub(crate) segment_metadata: &'static [u8],
    pub(crate) received_file: [u8; FILE_CAPACITY],
    pub(crate) octets_written: usize,
    pub(crate) failing_filestore_request: Option<usize>,
    filestore_requests_executed: usize,
    requests: [Option<Request>; QUEUE_CAPACITY],
    request_count: usize,
}

pub(crate) struct TestNode<'s> {
    pub(crate) entity: Entity<'s, TestManagementInformationBase, TestClock>,
    pub(crate) filestore: TestFilestore,
    pub(crate) protocol_data_units: [[u8; 128]; QUEUE_CAPACITY],
    pub(crate) protocol_data_unit_lengths: [usize; QUEUE_CAPACITY],
    pub(crate) protocol_data_unit_count: usize,
    pub(crate) events: [Option<Event>; QUEUE_CAPACITY],
    pub(crate) event_count: usize,
}

impl<'s> TestNode<'s> {
    pub(crate) fn new(entity: Entity<'s, TestManagementInformationBase, TestClock>) -> Self {
        let mut source_file = [0u8; FILE_CAPACITY];

        for (index, octet) in source_file.iter_mut().enumerate() {
            *octet = (index * 7 + 3) as u8;
        }

        Self {
            entity,
            filestore: TestFilestore {
                source_file,
                source_file_length: 60,
                unbounded: false,
                record_structure_observable: true,
                reject_open: false,
                reject_complete: false,
                segment_metadata: &[],
                received_file: [0; FILE_CAPACITY],
                octets_written: 0,
                failing_filestore_request: None,
                filestore_requests_executed: 0,
                requests: [None; QUEUE_CAPACITY],
                request_count: 0,
            },
            protocol_data_units: [[0; 128]; QUEUE_CAPACITY],
            protocol_data_unit_lengths: [0; QUEUE_CAPACITY],
            protocol_data_unit_count: 0,
            events: [None; QUEUE_CAPACITY],
            event_count: 0,
        }
    }

    /// Serves the pending virtual filestore requests until none remains.
    pub(crate) fn serve(&mut self) -> Result<(), EntityError> {
        let mut result = Ok(());

        while self.filestore.request_count > 0 {
            let request = self.filestore.requests[0].take().unwrap();

            self.filestore.requests.rotate_left(1);
            self.filestore.request_count -= 1;

            let source_file = self.filestore.source_file;
            let received_file = self.filestore.received_file;
            let source_file = &source_file[..self.filestore.source_file_length];
            let file_size = if self.filestore.unbounded { None } else { Some(source_file.len() as u64) };

            let virtual_filestore_result = match request {
                Request::Open(transaction_identifier) if self.filestore.reject_open => VirtualFilestoreResult::SourceFileRejected { transaction_identifier },
                Request::Open(transaction_identifier) if !self.filestore.record_structure_observable => VirtualFilestoreResult::NoObservableRecordStructure { transaction_identifier, file_size },
                Request::Open(transaction_identifier) => VirtualFilestoreResult::SourceFileOpened { transaction_identifier, file_size },
                Request::Read(transaction_identifier, offset, maximum_length) => {
                    let start = offset as usize;
                    let end = source_file.len().min(start.saturating_add(maximum_length - self.filestore.segment_metadata.len()));

                    VirtualFilestoreResult::SourceFileRead {
                        transaction_identifier,
                        offset,
                        file_data: &source_file[start..end],
                        record_continuation_state: RecordContinuationState::StartOfRecord,
                        segment_metadata: self.filestore.segment_metadata,
                        end_of_file: end == source_file.len(),
                    }
                },
                Request::ReadReceived(transaction_identifier, offset, maximum_length) => VirtualFilestoreResult::ReceivedFileRead {
                    transaction_identifier,
                    offset,
                    file_data: &received_file[offset as usize..offset as usize + maximum_length.min(32)],
                },
                Request::Complete(transaction_identifier) if self.filestore.reject_complete => VirtualFilestoreResult::ReceivedFileRejected { transaction_identifier },
                Request::Complete(transaction_identifier) => VirtualFilestoreResult::ReceivedFileCompleted { transaction_identifier },
                Request::Execute(transaction_identifier) => {
                    let failed = self.filestore.failing_filestore_request == Some(self.filestore.filestore_requests_executed);

                    self.filestore.filestore_requests_executed += 1;

                    VirtualFilestoreResult::FilestoreRequestExecuted {
                        transaction_identifier,
                        status_code: if failed { StatusCode::CreateNotAllowed } else { StatusCode::Successful },
                        filestore_message: &[],
                    }
                },
            };

            let outcome = request!(self.virtual_filestore_result(virtual_filestore_result));

            result = result.and(outcome);
        }

        result
    }

    pub(crate) fn events(&self) -> impl Iterator<Item = Event> + '_ {
        self.events[..self.event_count].iter().flatten().copied()
    }

    pub(crate) fn contains(&self, event: Event) -> bool {
        self.events().any(|recorded| recorded == event)
    }

    pub(crate) fn finished(&self) -> Option<Event> {
        self.events().filter(|event| matches!(event, Event::TransactionFinished { .. })).last()
    }

    pub(crate) fn is_idle(&self) -> bool {
        self.entity.entity_state.sending_transactions.iter().all(|sending_transaction| sending_transaction.state.is_none()) && self.entity.entity_state.receiving_transactions.iter().all(|receiving_transaction| receiving_transaction.state.is_none())
    }

    pub(crate) fn directive_codes(&self) -> impl Iterator<Item = Option<DirectiveCode>> + '_ {
        (0..self.protocol_data_unit_count).map(|index| directive_code(&self.protocol_data_units[index][..self.protocol_data_unit_lengths[index]]))
    }

    /// Advances the clock to the next expiration and expires the timers.
    pub(crate) fn advance(&mut self) -> Result<(), EntityError> {
        self.entity.clock.now = self.entity.next_expiration().unwrap();

        match request!(self.expire_timers()) {
            Ok(()) => self.serve(),
            Err(entity_error) => Err(entity_error),
        }
    }

    pub(crate) fn set_fault_handler(&mut self, condition_code: ConditionCode, handler_code: HandlerCode) {
        self.entity.management_information_base.local.default_fault_handlers.set_default_fault_handler(condition_code, handler_code).unwrap();
    }
}

/// Returns the directive code of a PDU, or `None` for a File Data PDU.
pub(crate) fn directive_code(protocol_data_unit: &[u8]) -> Option<DirectiveCode> {
    match CfdpProtocolDataUnit::new(protocol_data_unit).unwrap().protocol_data_unit_data_field().unwrap() {
        ProtocolDataUnitDataField::FileDirective(file_directive) => Some(file_directive.directive_code().unwrap()),
        ProtocolDataUnitDataField::FileData(_) => None,
    }
}

pub(crate) fn drain(mut entity_outputs: EntityOutputs<'_, '_, '_, TestManagementInformationBase, TestClock>, filestore: &mut TestFilestore, protocol_data_units: &mut [[u8; 128]], protocol_data_unit_lengths: &mut [usize], protocol_data_unit_count: &mut usize, events: &mut [Option<Event>], event_count: &mut usize) -> Result<(), EntityError> {
    let mut record = |event: Event| {
        events[*event_count] = Some(event);
        *event_count += 1;
    };

    loop {
        let request = match entity_outputs.poll() {
            Ok(None) => return Ok(()),
            Err(entity_error) => return Err(entity_error),
            Ok(Some(EntityOutput::UnitdataRequest(unitdata_request))) => {
                let octets = unitdata_request.unitdata_transfer_service_data_unit;

                assert_eq!(CfdpProtocolDataUnit::new(octets).unwrap().validate(), Ok(()));

                protocol_data_units[*protocol_data_unit_count][..octets.len()].copy_from_slice(octets);
                protocol_data_unit_lengths[*protocol_data_unit_count] = octets.len();
                *protocol_data_unit_count += 1;

                continue;
            },
            Ok(Some(EntityOutput::FaultLogEntry(fault_log_entry))) => {
                record(Event::FaultLog(fault_log_entry.condition_code, fault_log_entry.handler_code));

                continue;
            },
            Ok(Some(EntityOutput::Indication(indication))) => {
                record(match indication {
                    Indication::TransactionIndication(_) => Event::Transaction,
                    Indication::EndOfFileSentIndication(_) => Event::EndOfFileSent,
                    Indication::TransactionFinishedIndication(indication) => Event::TransactionFinished {
                        condition_code: indication.condition_code,
                        delivery_code: indication.delivery_code,
                        file_status: indication.file_status,
                        transaction_state: indication.status_report.unwrap().transaction_state,
                        filestore_responses: indication.filestore_responses.map_or(0, |filestore_responses| filestore_responses.count()),
                    },
                    Indication::MetadataReceivedIndication(indication) => Event::MetadataReceived {
                        file_size: indication.file_size,
                        messages_to_user: indication.messages_to_user.count(),
                    },
                    Indication::FileSegmentReceivedIndication(indication) => Event::FileSegmentReceived {
                        offset: indication.offset,
                        length: indication.length,
                        record_continuation_state: indication.record_continuation_state,
                        segment_metadata_length: indication.segment_metadata.map(|segment_metadata| segment_metadata.len()),
                    },
                    Indication::SuspendedIndication(indication) => Event::Suspended(indication.condition_code),
                    Indication::ResumedIndication(indication) => Event::Resumed(indication.progress),
                    Indication::ReportIndication(indication) => Event::Report(indication.status_report),
                    Indication::FaultIndication(indication) => Event::Fault(indication.condition_code),
                    Indication::AbandonedIndication(indication) => Event::Abandoned(indication.condition_code),
                    Indication::EndOfFileReceivedIndication(_) => Event::EndOfFileReceived,
                });

                continue;
            },
            Ok(Some(EntityOutput::VirtualFilestoreRequest(virtual_filestore_request))) => match virtual_filestore_request {
                VirtualFilestoreRequest::OpenSourceFile { transaction_identifier, source_file_name, .. } => {
                    assert_eq!(source_file_name, b"source");

                    Request::Open(transaction_identifier)
                },
                VirtualFilestoreRequest::ReadSourceFile { transaction_identifier, offset, maximum_length, .. } => Request::Read(transaction_identifier, offset, maximum_length),
                VirtualFilestoreRequest::WriteReceivedFile { offset, file_data, .. } => {
                    let start = offset as usize;

                    filestore.received_file[start..start + file_data.len()].copy_from_slice(file_data);
                    filestore.octets_written += file_data.len();

                    continue;
                },
                VirtualFilestoreRequest::ReadReceivedFile { transaction_identifier, offset, maximum_length } => Request::ReadReceived(transaction_identifier, offset, maximum_length),
                VirtualFilestoreRequest::CompleteReceivedFile { transaction_identifier, destination_file_name, .. } => {
                    assert_eq!(destination_file_name, b"destination");
                    record(Event::Completed);

                    Request::Complete(transaction_identifier)
                },
                VirtualFilestoreRequest::RetainIncompleteReceivedFile { .. } => {
                    record(Event::Retained);

                    continue;
                },
                VirtualFilestoreRequest::DiscardIncompleteReceivedFile { .. } => {
                    record(Event::Discarded);

                    continue;
                },
                VirtualFilestoreRequest::ExecuteFilestoreRequest { transaction_identifier, filestore_request } => {
                    record(Event::Executed(filestore_request.action_code));

                    Request::Execute(transaction_identifier)
                },
            },
        };

        filestore.requests[filestore.request_count] = Some(request);
        filestore.request_count += 1;
    }
}

macro_rules! request {
    ($node:ident . $method:ident ( $($argument:expr),* )) => {
        crate::service::test_support::drain(
            $node.entity.$method($($argument),*),
            &mut $node.filestore,
            &mut $node.protocol_data_units,
            &mut $node.protocol_data_unit_lengths,
            &mut $node.protocol_data_unit_count,
            &mut $node.events,
            &mut $node.event_count,
        )
    };
}

pub(crate) use request;

macro_rules! test_entity {
    ($entity:ident, $local_entity_identifier:expr, $transmission_buffer_length:expr) => {
        let mut metadata_buffers = [[0u8; 128]; 4];
        let mut extents = [[crate::function::transaction::Extent::default(); 16]; 4];
        let mut filestore_responses = [[0u8; 64]; 2];
        let [metadata_buffer_1, metadata_buffer_2, metadata_buffer_3, metadata_buffer_4] = &mut metadata_buffers;
        let [extents_1, extents_2, extents_3, extents_4] = &mut extents;
        let [filestore_responses_1, filestore_responses_2] = &mut filestore_responses;
        let mut sending_transactions = [
            crate::function::transaction::sending_transaction::SendingTransaction::new(metadata_buffer_1, extents_1),
            crate::function::transaction::sending_transaction::SendingTransaction::new(metadata_buffer_2, extents_2),
        ];
        let mut receiving_transactions = [
            crate::function::transaction::receiving_transaction::ReceivingTransaction::new(metadata_buffer_3, extents_3, filestore_responses_1),
            crate::function::transaction::receiving_transaction::ReceivingTransaction::new(metadata_buffer_4, extents_4, filestore_responses_2),
        ];
        let mut remote_entities = [None; 2];
        let mut notices = [None; 8];
        let mut terminated_transactions = [None; 4];
        let mut transmission_buffer = [0u8; $transmission_buffer_length];
        let entity_state = crate::service::entity::EntityState {
            sending_transactions: &mut sending_transactions,
            receiving_transactions: &mut receiving_transactions,
            remote_entities: &mut remote_entities,
            notice_outbox: crate::function::transaction::notice_outbox::NoticeOutbox::new(&mut notices),
            transaction_history: crate::function::transaction::transaction_history::TransactionHistory::new(&mut terminated_transactions),
            transmission_buffer: &mut transmission_buffer,
        };
        let management_information_base = crate::function::test_support::TestManagementInformationBase::new($local_entity_identifier);
        let $entity = crate::service::entity::entity::Entity::new(management_information_base, crate::service::test_support::TestClock::default(), entity_state, 1, 2, 7).unwrap();
    };
}

pub(crate) use test_entity;

macro_rules! test_node {
    ($node:ident, $local_entity_identifier:expr, $transmission_buffer_length:expr) => {
        crate::service::test_support::test_entity!(entity, $local_entity_identifier, $transmission_buffer_length);

        let mut $node = crate::service::test_support::TestNode::new(entity);
    };
    ($node:ident, $local_entity_identifier:expr) => {
        crate::service::test_support::test_node!($node, $local_entity_identifier, 128);
    };
}

pub(crate) use test_node;

/// Forwards every PDU that `from` issued to `to`, except those that `lost` selects, and returns their number.
pub(crate) fn forward(from: &mut TestNode<'_>, to: &mut TestNode<'_>, mut lost: impl FnMut(&[u8]) -> bool) -> usize {
    let protocol_data_units = from.protocol_data_units;
    let protocol_data_unit_lengths = from.protocol_data_unit_lengths;
    let count = from.protocol_data_unit_count;

    from.protocol_data_unit_count = 0;

    for (protocol_data_unit, length) in protocol_data_units.iter().zip(protocol_data_unit_lengths).take(count) {
        let protocol_data_unit = &protocol_data_unit[..length];

        if !lost(protocol_data_unit) {
            assert_eq!(request!(to.unitdata_indication(UnitdataIndication::new(protocol_data_unit, 0))), Ok(()));
            assert_eq!(to.serve(), Ok(()));
        }
    }

    count
}

pub(crate) fn exchange(sender: &mut TestNode<'_>, receiver: &mut TestNode<'_>, mut lost: impl FnMut(&[u8]) -> bool) {
    while forward(sender, receiver, &mut lost) + forward(receiver, sender, &mut lost) > 0 {}
}

fn advance_to(node: &mut TestNode<'_>, now: Duration) {
    node.entity.clock.now = now;

    assert_eq!(request!(node.expire_timers()), Ok(()));
    assert_eq!(node.serve(), Ok(()));
}

/// Advances the clocks of both nodes to the earliest expiration and expires the timers.
pub(crate) fn advance(node_1: &mut TestNode<'_>, node_2: &mut TestNode<'_>) {
    let now = match node_1.entity.next_expiration().into_iter().chain(node_2.entity.next_expiration()).min() {
        Some(now) => now,
        None => return,
    };

    advance_to(node_1, now);
    advance_to(node_2, now);
}

pub(crate) fn file_request(transmission_mode: TransmissionMode) -> PutRequest<'static> {
    PutRequest::new(2, Some(b"source"), Some(b"destination"), None, &[], None, Some(transmission_mode), None, &[], &[]).unwrap()
}

pub(crate) fn put(node: &mut TestNode<'_>, put_request: PutRequest<'_>) -> TransactionIdentifier {
    let transaction_identifier = TransactionIdentifier::new(node.entity.local_entity_identifier(), node.entity.next_transaction_sequence_number());

    assert_eq!(request!(node.put_request(put_request)), Ok(()));
    assert_eq!(node.serve(), Ok(()));

    transaction_identifier
}

pub(crate) const DELIVERED: Event = Event::TransactionFinished {
    condition_code: ConditionCode::NoError,
    delivery_code: DeliveryCode::DataComplete,
    file_status: FileStatus::RetainedInFilestoreSuccessfully,
    transaction_state: TransactionState::Finished,
    filestore_responses: 0,
};

pub(crate) fn canceled(condition_code: ConditionCode, file_status: FileStatus) -> Event {
    Event::TransactionFinished {
        condition_code,
        delivery_code: DeliveryCode::DataIncomplete,
        file_status,
        transaction_state: TransactionState::Canceled,
        filestore_responses: 0,
    }
}

pub(crate) fn assert_delivered(sender: &TestNode<'_>, receiver: &TestNode<'_>) {
    let length = sender.filestore.source_file_length;

    assert_eq!(receiver.filestore.received_file[..length], sender.filestore.source_file[..length]);
    assert_eq!(receiver.filestore.octets_written, length);
    assert_eq!(receiver.finished(), Some(DELIVERED));
}
