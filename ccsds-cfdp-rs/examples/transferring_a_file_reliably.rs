//! Transfers a file between two sync CFDP entities in acknowledged mode (class 2), losing one File Data PDU: the receiving entity requests its retransmission with a NAK PDU, then completes the transaction.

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
use ccsds_cfdp_rs::function::virtual_filestore::VirtualFilestoreRequest;
use ccsds_cfdp_rs::function::virtual_filestore::VirtualFilestoreResult;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::VERSION;
use ccsds_cfdp_rs::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
use ccsds_cfdp_rs::protocol_data_unit::type_length_value_parameter::filestore_response::StatusCode;
use ccsds_cfdp_rs::service::cfdp_service::Indication;
use ccsds_cfdp_rs::service::cfdp_service::TransactionIdentifier;
use ccsds_cfdp_rs::service::cfdp_service::put_request::PutRequest;
use ccsds_cfdp_rs::service::entity::Clock;
use ccsds_cfdp_rs::service::entity::EntityOutput;
use ccsds_cfdp_rs::service::entity::EntityState;
use ccsds_cfdp_rs::service::entity::entity::Entity;
use ccsds_cfdp_rs::service::entity::entity::EntityOutputs;
use ccsds_cfdp_rs::service::unitdata_transfer_service::unitdata_indication::UnitdataIndication;
use core::time::Duration;

const SENDING_ENTITY_IDENTIFIER: u64 = 1;
const RECEIVING_ENTITY_IDENTIFIER: u64 = 2;
const MAXIMUM_FILE_SEGMENT_LENGTH: usize = 16;
const MAXIMUM_PROTOCOL_DATA_UNIT_LENGTH: usize = 128;
const SOURCE_FILE_NAME: &[u8] = b"source";
const DESTINATION_FILE_NAME: &[u8] = b"destination";
const FILE: &[u8] = b"Octets of a file that spans several File Data PDUs.";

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
    finished: Option<(ConditionCode, DeliveryCode)>,
}

impl Environment {
    fn indication(&mut self, indication: Indication<'_>) {
        if let Indication::TransactionFinishedIndication(transaction_finished_indication) = indication {
            self.finished = Some((transaction_finished_indication.condition_code, transaction_finished_indication.delivery_code));
        }
    }
}

// Declares a node, and its storage for one transaction in each direction, in the enclosing scope.
macro_rules! node {
    ($node:ident, $entity_name:expr, $local_entity_identifier:expr) => {
        let mut metadata_buffers = [[0u8; 256]; 2];
        let mut extents = [[Extent::default(); 8]; 2];
        let mut filestore_responses = [[0u8; 64]; 1];
        let (sending_metadata_buffers, receiving_metadata_buffers) = metadata_buffers.split_at_mut(1);
        let (sending_extents, receiving_extents) = extents.split_at_mut(1);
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
                println!("transferring_a_file_reliably: {entity_name} UNITDATA.request {:02X?}", unitdata_request.unitdata_transfer_service_data_unit);

                environment.protocol_data_units.push_back(unitdata_request.unitdata_transfer_service_data_unit.to_vec());
            },
            Ok(Some(EntityOutput::Indication(indication))) => {
                println!("transferring_a_file_reliably: {entity_name} {indication:?}");

                environment.indication(indication);
            },
            Ok(Some(EntityOutput::VirtualFilestoreRequest(virtual_filestore_request))) => environment.filestore.request(virtual_filestore_request),
            Ok(Some(EntityOutput::FaultLogEntry(fault_log_entry))) => println!("transferring_a_file_reliably: {entity_name} {fault_log_entry:?}"),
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

fn run() -> Result<(), &'static str> {
    node!(sender, "sending entity", SENDING_ENTITY_IDENTIFIER);
    node!(receiver, "receiving entity", RECEIVING_ENTITY_IDENTIFIER);

    sender.environment.filestore.files.push((SOURCE_FILE_NAME.to_vec(), FILE.to_vec()));

    // Put.request: acknowledged mode overrides the default transmission mode of the management information base.
    let put_request = match PutRequest::new(RECEIVING_ENTITY_IDENTIFIER, Some(SOURCE_FILE_NAME), Some(DESTINATION_FILE_NAME), None, &[], None, Some(TransmissionMode::Acknowledged), None, &[], &[]) {
        Ok(put_request) => put_request,
        Err(_) => return Err("invalid Put.request"),
    };

    if let Err(error) = put(&mut sender, put_request) {
        return Err(error);
    }

    // The PDUs are Metadata, File Data, and EOF. The second File Data PDU is lost.
    if sender.environment.protocol_data_units.remove(2).is_none() {
        return Err("missing File Data PDU");
    }

    if let Err(error) = exchange(&mut sender, &mut receiver) {
        return Err(error);
    }

    if receiver.environment.filestore.file(DESTINATION_FILE_NAME) != Some(FILE) {
        return Err("unexpected received file");
    }

    for node in [&sender, &receiver] {
        if node.environment.finished != Some((ConditionCode::NoError, DeliveryCode::DataComplete)) {
            return Err("transaction did not complete");
        }
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => {
            println!("transferring_a_file_reliably: PASSED");

            true
        },
        Err(error) => {
            println!("transferring_a_file_reliably: FAILED: {error}");

            false
        },
    };

    std::process::exit(if passed { 0 } else { 1 });
}
