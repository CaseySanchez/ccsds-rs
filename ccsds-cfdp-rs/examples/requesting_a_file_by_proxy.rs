//! Requests a file held by a remote CFDP entity through a proxy operation: the originator sends a Proxy Put Request, the respondent sends the file, and the respondent then reports the result in a Proxy Put Response.

use std::collections::VecDeque;

use ccsds_cfdp_rs::function::management_information_base::DefaultFaultHandlers;
use ccsds_cfdp_rs::function::management_information_base::DispositionOfIncompleteReceivedFile;
use ccsds_cfdp_rs::function::management_information_base::LocalEntityConfigurationInformation;
use ccsds_cfdp_rs::function::management_information_base::ManagementInformationBase;
use ccsds_cfdp_rs::function::management_information_base::RemoteEntityConfigurationInformation;
use ccsds_cfdp_rs::function::transaction::Extent;
use ccsds_cfdp_rs::function::transaction::notice_outbox::NoticeOutbox;
use ccsds_cfdp_rs::function::transaction::receiving_transaction::ReceivingTransaction;
use ccsds_cfdp_rs::function::transaction::sending_transaction::SendingTransaction;
use ccsds_cfdp_rs::function::transaction::transaction_history::TransactionHistory;
use ccsds_cfdp_rs::function::user_operation::proxy_operation::ProxyOperation;
use ccsds_cfdp_rs::function::user_operation::proxy_operation::ProxyTransaction;
use ccsds_cfdp_rs::function::user_operation::user_operation_message::UserOperationMessage;
use ccsds_cfdp_rs::function::user_operation::user_operation_message::UserOperationMessages;
use ccsds_cfdp_rs::function::user_operation::user_operation_storage::UserOperationStorage;
use ccsds_cfdp_rs::function::virtual_filestore::VirtualFilestoreRequest;
use ccsds_cfdp_rs::function::virtual_filestore::VirtualFilestoreResult;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::VERSION;
use ccsds_cfdp_rs::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
use ccsds_cfdp_rs::protocol_data_unit::type_length_value_parameter::filestore_response::StatusCode;
use ccsds_cfdp_rs::service::cfdp_service::Indication;
use ccsds_cfdp_rs::service::cfdp_service::TransactionIdentifier;
use ccsds_cfdp_rs::service::cfdp_service::messages_to_user::MessagesToUser;
use ccsds_cfdp_rs::service::cfdp_service::metadata_received_indication::MetadataReceivedIndication;
use ccsds_cfdp_rs::service::cfdp_service::put_request::PutRequest;
use ccsds_cfdp_rs::service::cfdp_service::transaction_finished_indication::TransactionFinishedIndication;
use ccsds_cfdp_rs::service::entity::Clock;
use ccsds_cfdp_rs::service::entity::EntityOutput;
use ccsds_cfdp_rs::service::entity::EntityState;
use ccsds_cfdp_rs::service::entity::entity::Entity;
use ccsds_cfdp_rs::service::entity::entity::EntityOutputs;
use ccsds_cfdp_rs::service::unitdata_transfer_service::unitdata_indication::UnitdataIndication;
use core::time::Duration;

const ORIGINATOR_ENTITY_IDENTIFIER: u64 = 1;
const RESPONDENT_ENTITY_IDENTIFIER: u64 = 2;
const MAXIMUM_FILE_SEGMENT_LENGTH: usize = 16;
const MAXIMUM_PROTOCOL_DATA_UNIT_LENGTH: usize = 256;
const SOURCE_FILE_NAME: &[u8] = b"source";
const DESTINATION_FILE_NAME: &[u8] = b"destination";
const FILE: &[u8] = b"Octets of a file held by the respondent.";

// Each entity knows every other entity with the same configuration and reaches it at its entity ID.
struct Configuration {
    local_entity_identifier: u64,
}

impl ManagementInformationBase for Configuration {
    type Address = u64;

    fn local_entity_configuration_information(&self) -> LocalEntityConfigurationInformation {
        let default_fault_handlers = match DefaultFaultHandlers::new(HandlerCode::IssueNoticeOfCancellation) {
            Ok(default_fault_handlers) => default_fault_handlers,
            Err(_) => unreachable!(),
        };

        LocalEntityConfigurationInformation {
            local_entity_identifier: self.local_entity_identifier,
            end_of_file_sent_indication_required: true,
            end_of_file_received_indication_required: true,
            file_segment_received_indication_required: true,
            transaction_finished_indication_required_when_acting_as_receiving_entity: true,
            suspended_indication_required_when_acting_as_receiving_entity: true,
            resumed_indication_required_when_acting_as_receiving_entity: true,
            default_fault_handlers,
        }
    }

    fn remote_entity_configuration_information(&self, remote_entity_identifier: u64) -> Option<RemoteEntityConfigurationInformation<u64>> {
        Some(RemoteEntityConfigurationInformation {
            remote_entity_identifier,
            protocol_version_number: VERSION,
            unitdata_transfer_address: remote_entity_identifier,
            positive_acknowledgment_timer_interval: Some(Duration::from_secs(10)),
            negative_acknowledgment_timer_interval: Some(Duration::from_secs(10)),
            keep_alive_interval: None,
            immediate_negative_acknowledgment_mode_enabled: false,
            default_transmission_mode: TransmissionMode::Acknowledged,
            transaction_closure_requested: ClosureRequested::NotRequested,
            check_limit: 2,
            default_type_of_checksum: 0,
            disposition_of_incomplete_received_file: DispositionOfIncompleteReceivedFile::Discard,
            cyclic_redundancy_checks_required_on_transmission: true,
            maximum_file_segment_length: MAXIMUM_FILE_SEGMENT_LENGTH,
            keep_alive_discrepancy_limit: None,
            positive_acknowledgment_timer_expiration_limit: 3,
            negative_acknowledgment_timer_expiration_limit: 3,
            transaction_inactivity_limit: Duration::from_secs(60),
        })
    }

    fn check_timer_interval(&self, _remote_entity_identifier: u64) -> Duration {
        Duration::from_secs(10)
    }
}

// Return the time of a monotonic clock here. Call `Entity::expire_timers` at `Entity::next_expiration` to evaluate the timers against it.
struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> Duration {
        Duration::ZERO
    }
}

// A virtual filestore request to answer once the outputs that carried it are polled.
enum PendingRequest {
    Open(TransactionIdentifier, Vec<u8>),
    Read(TransactionIdentifier, Vec<u8>, u64, usize),
    ReadReceived(TransactionIdentifier, u64, usize),
    Complete(TransactionIdentifier, Vec<u8>),
    Execute(TransactionIdentifier),
}

// A virtual filestore in memory: the named files, and the files being received.
#[derive(Default)]
struct Filestore {
    files: Vec<(Vec<u8>, Vec<u8>)>,
    received_files: Vec<(TransactionIdentifier, Vec<u8>)>,
    pending_requests: VecDeque<PendingRequest>,
}

impl Filestore {
    fn file(&self, file_name: &[u8]) -> Option<&[u8]> {
        self.files.iter().find(|(name, _)| name == file_name).map(|(_, octets)| octets.as_slice())
    }

    fn received_file(&mut self, transaction_identifier: TransactionIdentifier) -> &mut Vec<u8> {
        let index = match self.received_files.iter().position(|(identifier, _)| *identifier == transaction_identifier) {
            Some(index) => index,
            None => {
                self.received_files.push((transaction_identifier, Vec::new()));

                self.received_files.len() - 1
            },
        };

        &mut self.received_files[index].1
    }

    fn request(&mut self, virtual_filestore_request: VirtualFilestoreRequest<'_>) {
        let pending_request = match virtual_filestore_request {
            VirtualFilestoreRequest::OpenSourceFile { transaction_identifier, source_file_name, .. } => PendingRequest::Open(transaction_identifier, source_file_name.to_vec()),
            VirtualFilestoreRequest::ReadSourceFile {
                transaction_identifier,
                source_file_name,
                offset,
                maximum_length,
                ..
            } => PendingRequest::Read(transaction_identifier, source_file_name.to_vec(), offset, maximum_length),
            VirtualFilestoreRequest::ReadReceivedFile { transaction_identifier, offset, maximum_length } => PendingRequest::ReadReceived(transaction_identifier, offset, maximum_length),
            VirtualFilestoreRequest::CompleteReceivedFile { transaction_identifier, destination_file_name, .. } => PendingRequest::Complete(transaction_identifier, destination_file_name.to_vec()),
            VirtualFilestoreRequest::ExecuteFilestoreRequest { transaction_identifier, .. } => PendingRequest::Execute(transaction_identifier),
            VirtualFilestoreRequest::WriteReceivedFile { transaction_identifier, offset, file_data } => {
                let file_data_start = offset as usize;
                let file_data_end = file_data_start + file_data.len();
                let received_file = self.received_file(transaction_identifier);

                if received_file.len() < file_data_end {
                    received_file.resize(file_data_end, 0);
                }

                received_file[file_data_start..file_data_end].copy_from_slice(file_data);

                return;
            },
            VirtualFilestoreRequest::RetainIncompleteReceivedFile { transaction_identifier, .. } | VirtualFilestoreRequest::DiscardIncompleteReceivedFile { transaction_identifier } => {
                self.received_files.retain(|(identifier, _)| *identifier != transaction_identifier);

                return;
            },
        };

        self.pending_requests.push_back(pending_request);
    }

    // Answers `pending_request`, copying any file data into `buffer`.
    fn answer<'b>(&mut self, pending_request: PendingRequest, buffer: &'b mut [u8]) -> VirtualFilestoreResult<'b> {
        match pending_request {
            PendingRequest::Open(transaction_identifier, source_file_name) => match self.file(&source_file_name) {
                Some(source_file) => VirtualFilestoreResult::SourceFileOpened {
                    transaction_identifier,
                    file_size: Some(source_file.len() as u64),
                },
                None => VirtualFilestoreResult::SourceFileRejected { transaction_identifier },
            },
            PendingRequest::Read(transaction_identifier, source_file_name, offset, maximum_length) => {
                let source_file = self.file(&source_file_name).unwrap_or_default();
                let (file_data, end_of_file) = read(source_file, offset, maximum_length, buffer);

                VirtualFilestoreResult::SourceFileRead {
                    transaction_identifier,
                    offset,
                    file_data,
                    record_continuation_state: RecordContinuationState::NeitherStartNorEnd,
                    segment_metadata: &[],
                    end_of_file,
                }
            },
            PendingRequest::ReadReceived(transaction_identifier, offset, maximum_length) => {
                let (file_data, _) = read(self.received_file(transaction_identifier), offset, maximum_length, buffer);

                VirtualFilestoreResult::ReceivedFileRead { transaction_identifier, offset, file_data }
            },
            PendingRequest::Complete(transaction_identifier, destination_file_name) => {
                let received_file = core::mem::take(self.received_file(transaction_identifier));

                self.received_files.retain(|(identifier, _)| *identifier != transaction_identifier);
                self.files.push((destination_file_name, received_file));

                VirtualFilestoreResult::ReceivedFileCompleted { transaction_identifier }
            },
            PendingRequest::Execute(transaction_identifier) => VirtualFilestoreResult::FilestoreRequestExecuted {
                transaction_identifier,
                status_code: StatusCode::NotPerformed,
                filestore_message: &[],
            },
        }
    }
}

fn read<'b>(file: &[u8], offset: u64, maximum_length: usize, buffer: &'b mut [u8]) -> (&'b [u8], bool) {
    let file_data_start = file.len().min(offset as usize);
    let file_data_end = file.len().min(file_data_start + maximum_length.min(buffer.len()));
    let file_data = &file[file_data_start..file_data_end];

    buffer[..file_data.len()].copy_from_slice(file_data);

    (&buffer[..file_data.len()], file_data_end == file.len())
}

// One CFDP entity with its virtual filestore, the PDUs it issued, and its user.
struct Node<'s> {
    entity_name: &'static str,
    entity: Entity<'s, Configuration, FixedClock>,
    environment: Environment,
}

#[derive(Default)]
struct Environment {
    filestore: Filestore,
    protocol_data_units: VecDeque<Vec<u8>>,
    transaction_identifier: Option<TransactionIdentifier>,
    messages_to_user: Vec<(TransactionIdentifier, Vec<u8>)>,
    finished: Vec<(TransactionIdentifier, ConditionCode, FileStatus, DeliveryCode)>,
}

impl Environment {
    fn indication(&mut self, indication: Indication<'_>) {
        match indication {
            Indication::TransactionIndication(transaction_indication) => self.transaction_identifier = Some(transaction_indication.transaction_identifier),
            // The messages are copied, since the indication borrows from the entity that the user calls next.
            Indication::MetadataReceivedIndication(metadata_received_indication) => self.messages_to_user.push((metadata_received_indication.transaction_identifier, metadata_received_indication.messages_to_user.buffer().to_vec())),
            Indication::TransactionFinishedIndication(transaction_finished_indication) => self.finished.push((
                transaction_finished_indication.transaction_identifier,
                transaction_finished_indication.condition_code,
                transaction_finished_indication.file_status,
                transaction_finished_indication.delivery_code,
            )),
            _ => (),
        }
    }
}

// Declares a node, and its storage for two transactions in each direction, in the enclosing scope.
macro_rules! node {
    ($node:ident, $entity_name:expr, $local_entity_identifier:expr) => {
        let mut metadata_buffers = [[0u8; 256]; 4];
        let mut extents = [[Extent::default(); 8]; 4];
        let mut filestore_responses = [[0u8; 64]; 2];
        let (sending_metadata_buffers, receiving_metadata_buffers) = metadata_buffers.split_at_mut(2);
        let (sending_extents, receiving_extents) = extents.split_at_mut(2);
        let mut sending_transactions: Vec<_> = sending_metadata_buffers.iter_mut().zip(sending_extents).map(|(metadata_buffer, extents)| SendingTransaction::new(metadata_buffer, extents)).collect();
        let mut receiving_transactions: Vec<_> = receiving_metadata_buffers
            .iter_mut()
            .zip(receiving_extents)
            .zip(&mut filestore_responses)
            .map(|((metadata_buffer, extents), filestore_responses)| ReceivingTransaction::new(metadata_buffer, extents, filestore_responses))
            .collect();
        let mut remote_entities = [None; 1];
        let mut notices = [None; 8];
        let mut terminated_transactions = [None; 4];
        let mut transmission_buffer = [0u8; MAXIMUM_PROTOCOL_DATA_UNIT_LENGTH];
        let entity_state = EntityState {
            sending_transactions: &mut sending_transactions,
            receiving_transactions: &mut receiving_transactions,
            remote_entities: &mut remote_entities,
            notice_outbox: NoticeOutbox::new(&mut notices),
            transaction_history: TransactionHistory::new(&mut terminated_transactions),
            transmission_buffer: &mut transmission_buffer,
        };

        // Entity IDs of one octet, transaction sequence numbers of two octets, and a first transaction sequence number of 1.
        let entity = match Entity::new(Configuration { local_entity_identifier: $local_entity_identifier }, FixedClock, entity_state, 1, 2, 1) {
            Ok(entity) => entity,
            Err(_) => return Err("invalid identifier length"),
        };

        let mut $node = Node {
            entity_name: $entity_name,
            entity,
            environment: Environment::default(),
        };
    };
}

// Polls every output of an input: PDUs are queued, virtual filestore requests are recorded, and indications are delivered to the user.
fn drain(entity_name: &str, mut entity_outputs: EntityOutputs<'_, '_, '_, Configuration, FixedClock>, environment: &mut Environment) -> Result<(), &'static str> {
    loop {
        match entity_outputs.poll() {
            Ok(Some(EntityOutput::UnitdataRequest(unitdata_request))) => {
                println!("requesting_a_file_by_proxy: {entity_name} UNITDATA.request {:02X?}", unitdata_request.unitdata_transfer_service_data_unit);

                environment.protocol_data_units.push_back(unitdata_request.unitdata_transfer_service_data_unit.to_vec());
            },
            Ok(Some(EntityOutput::Indication(indication))) => {
                println!("requesting_a_file_by_proxy: {entity_name} {indication:?}");

                environment.indication(indication);
            },
            Ok(Some(EntityOutput::VirtualFilestoreRequest(virtual_filestore_request))) => environment.filestore.request(virtual_filestore_request),
            Ok(Some(EntityOutput::FaultLogEntry(fault_log_entry))) => println!("requesting_a_file_by_proxy: {entity_name} {fault_log_entry:?}"),
            Ok(None) => return Ok(()),
            Err(_) => return Err("entity rejected its input"),
        }
    }
}

// Answers virtual filestore requests until none is pending.
fn serve(node: &mut Node<'_>) -> Result<(), &'static str> {
    while let Some(pending_request) = node.environment.filestore.pending_requests.pop_front() {
        let mut buffer = [0u8; MAXIMUM_PROTOCOL_DATA_UNIT_LENGTH];

        let virtual_filestore_result = node.environment.filestore.answer(pending_request, &mut buffer);

        if let Err(error) = drain(node.entity_name, node.entity.virtual_filestore_result(virtual_filestore_result), &mut node.environment) {
            return Err(error);
        }
    }

    Ok(())
}

fn put(node: &mut Node<'_>, put_request: PutRequest<'_>) -> Result<(), &'static str> {
    if let Err(error) = drain(node.entity_name, node.entity.put_request(put_request), &mut node.environment) {
        return Err(error);
    }

    serve(node)
}

// Carries the PDUs that `from` issued to `to`.
fn forward(from: &mut Node<'_>, to: &mut Node<'_>) -> Result<(), &'static str> {
    while let Some(protocol_data_unit) = from.environment.protocol_data_units.pop_front() {
        let unitdata_indication = UnitdataIndication::new(protocol_data_unit.as_slice(), to.entity.management_information_base.local_entity_identifier);

        if let Err(error) = drain(to.entity_name, to.entity.unitdata_indication(unitdata_indication), &mut to.environment) {
            return Err(error);
        }

        if let Err(error) = serve(to) {
            return Err(error);
        }
    }

    Ok(())
}

fn exchange(node_1: &mut Node<'_>, node_2: &mut Node<'_>) -> Result<(), &'static str> {
    while !node_1.environment.protocol_data_units.is_empty() || !node_2.environment.protocol_data_units.is_empty() {
        if let Err(error) = forward(node_1, node_2) {
            return Err(error);
        }

        if let Err(error) = forward(node_2, node_1) {
            return Err(error);
        }
    }

    Ok(())
}

// Declares the storage of the parameters of one Put.request in the enclosing scope.
macro_rules! storage {
    ($storage:ident) => {
        let mut buffer = [0u8; 256];
        let mut messages_to_user = [&[][..]; 4];
        let $storage = UserOperationStorage::new(&mut buffer, &mut messages_to_user, &mut [], &mut []);
    };
}

// The originator requests that the respondent send it a file.
fn request(originator: &mut Node<'_>, proxy_operation: &ProxyOperation<'_>) -> Result<(), &'static str> {
    storage!(storage);

    let put_request = match PutRequest::new(ORIGINATOR_ENTITY_IDENTIFIER, Some(SOURCE_FILE_NAME), Some(DESTINATION_FILE_NAME), None, &[], None, Some(TransmissionMode::Acknowledged), None, &[], &[]) {
        Ok(put_request) => put_request,
        Err(_) => return Err("invalid Put.request"),
    };

    match proxy_operation.initiate(RESPONDENT_ENTITY_IDENTIFIER, &put_request, storage) {
        Ok(put_request) => put(originator, put_request),
        Err(_) => Err("cannot initiate the proxy operation"),
    }
}

// The respondent sends the file requested by a Proxy Put Request message.
fn respond(respondent: &mut Node<'_>, proxy_operation: &mut ProxyOperation<'_>) -> Result<(), &'static str> {
    let (originating_transaction_identifier, messages_to_user) = match respondent.environment.messages_to_user.pop() {
        Some(message_to_user) => message_to_user,
        None => return Err("missing Proxy Put Request"),
    };

    let metadata_received_indication = MetadataReceivedIndication::new(originating_transaction_identifier, originating_transaction_identifier.source_entity_identifier, None, None, None, MessagesToUser::new(&messages_to_user));

    storage!(storage);

    let put_request = match proxy_operation.respond(&metadata_received_indication, storage) {
        Ok(Some(put_request)) => put_request,
        _ => return Err("cannot respond to the Proxy Put Request"),
    };

    if let Err(error) = put(respondent, put_request) {
        return Err(error);
    }

    let transaction_identifier = match respondent.environment.transaction_identifier {
        Some(transaction_identifier) => transaction_identifier,
        None => return Err("missing Transaction.indication"),
    };

    match proxy_operation.associate(ProxyTransaction {
        originating_transaction_identifier,
        transaction_identifier,
    }) {
        Ok(()) => Ok(()),
        Err(_) => Err("cannot associate the transactions"),
    }
}

// The respondent reports on the results of the transaction that sent the file.
fn report(respondent: &mut Node<'_>, proxy_operation: &mut ProxyOperation<'_>) -> Result<(), &'static str> {
    let (transaction_identifier, condition_code, file_status, delivery_code) = match respondent.environment.finished.pop() {
        Some(finished) => finished,
        None => return Err("missing Transaction-Finished.indication"),
    };

    storage!(storage);

    match proxy_operation.report(&TransactionFinishedIndication::new(transaction_identifier, None, None, condition_code, file_status, delivery_code), storage) {
        Ok(Some(put_request)) => put(respondent, put_request),
        _ => Err("cannot report on the Proxy Put Request"),
    }
}

fn run() -> Result<(), &'static str> {
    node!(originator, "originator", ORIGINATOR_ENTITY_IDENTIFIER);
    node!(respondent, "respondent", RESPONDENT_ENTITY_IDENTIFIER);

    respondent.environment.filestore.files.push((SOURCE_FILE_NAME.to_vec(), FILE.to_vec()));

    let mut proxy_transactions = [None; 1];
    let mut proxy_operation = ProxyOperation::new(&mut proxy_transactions);

    if let Err(error) = request(&mut originator, &proxy_operation) {
        return Err(error);
    }

    if let Err(error) = exchange(&mut originator, &mut respondent) {
        return Err(error);
    }

    if let Err(error) = respond(&mut respondent, &mut proxy_operation) {
        return Err(error);
    }

    if let Err(error) = exchange(&mut originator, &mut respondent) {
        return Err(error);
    }

    if originator.environment.filestore.file(DESTINATION_FILE_NAME) != Some(FILE) {
        return Err("unexpected received file");
    }

    if let Err(error) = report(&mut respondent, &mut proxy_operation) {
        return Err(error);
    }

    if let Err(error) = exchange(&mut originator, &mut respondent) {
        return Err(error);
    }

    let (_, messages_to_user) = match originator.environment.messages_to_user.pop() {
        Some(message_to_user) => message_to_user,
        None => return Err("missing Proxy Put Response"),
    };

    for user_operation_message in UserOperationMessages::new(MessagesToUser::new(&messages_to_user)) {
        println!("requesting_a_file_by_proxy: originator {user_operation_message:?}");

        if let UserOperationMessage::ProxyPutResponse { condition_code: ConditionCode::NoError, .. } = user_operation_message {
            return Ok(());
        }
    }

    Err("missing Proxy Put Response")
}

fn main() {
    let passed = match run() {
        Ok(()) => {
            println!("requesting_a_file_by_proxy: PASSED");

            true
        },
        Err(error) => {
            println!("requesting_a_file_by_proxy: FAILED: {error}");

            false
        },
    };

    std::process::exit(if passed { 0 } else { 1 });
}
