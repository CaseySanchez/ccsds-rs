//! Transfers a file in acknowledged mode between two `ccsds-cfdp-rs` async entities, each driven by `AsyncEntity::run` over a `ccsds-io-rs` `tokio-udp` UDP link on loopback, on a tokio current-thread runtime.

use std::collections::VecDeque;
use std::net::SocketAddr;

use ccsds_cfdp_rs::function::management_information_base::DefaultFaultHandlers;
use ccsds_cfdp_rs::function::management_information_base::DispositionOfIncompleteReceivedFile;
use ccsds_cfdp_rs::function::management_information_base::LocalEntityConfigurationInformation;
use ccsds_cfdp_rs::function::management_information_base::ManagementInformationBase;
use ccsds_cfdp_rs::function::management_information_base::RemoteEntityConfigurationInformation;
use ccsds_cfdp_rs::function::transaction::Extent;
use ccsds_cfdp_rs::function::transaction::FaultLogEntry;
use ccsds_cfdp_rs::function::transaction::notice_outbox::NoticeOutbox;
use ccsds_cfdp_rs::function::transaction::receiving_transaction::ReceivingTransaction;
use ccsds_cfdp_rs::function::transaction::sending_transaction::SendingTransaction;
use ccsds_cfdp_rs::function::transaction::transaction_history::TransactionHistory;
use ccsds_cfdp_rs::function::virtual_filestore::VirtualFilestoreRequest;
use ccsds_cfdp_rs::function::virtual_filestore::VirtualFilestoreResult;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use ccsds_cfdp_rs::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::VERSION;
use ccsds_cfdp_rs::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
use ccsds_cfdp_rs::protocol_data_unit::type_length_value_parameter::filestore_response::StatusCode;
use ccsds_cfdp_rs::service::cfdp_service::Indication;
use ccsds_cfdp_rs::service::cfdp_service::TransactionIdentifier;
use ccsds_cfdp_rs::service::cfdp_service::put_request::PutRequest;
use ccsds_cfdp_rs::service::entity::Clock;
use ccsds_cfdp_rs::service::entity::EntityError;
use ccsds_cfdp_rs::service::entity::EntityInput;
use ccsds_cfdp_rs::service::entity::EntityState;
use ccsds_cfdp_rs::service::entity::async_entity::AsyncEntity;
use ccsds_cfdp_rs::service::entity::entity::Entity;
use ccsds_cfdp_rs::service::unitdata_transfer_service::unitdata_indication::UnitdataIndication;
use ccsds_cfdp_rs::service::unitdata_transfer_service::unitdata_request::UnitdataRequest;
use ccsds_io_rs::alarm::Alarm;
use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;
use ccsds_io_rs::receive::Receive;
use ccsds_io_rs::tokio::udp::UdpLink;
use ccsds_io_rs::tokio::udp::UdpLinkError;
use core::convert::Infallible;
use core::future::pending;
use core::time::Duration;
use tokio::net::UdpSocket;
use tokio::sync::Notify;
use tokio::time::Instant;

const SENDING_ENTITY_IDENTIFIER: u64 = 1;
const RECEIVING_ENTITY_IDENTIFIER: u64 = 2;
const MAXIMUM_FILE_SEGMENT_LENGTH: usize = 16;
const MAXIMUM_PROTOCOL_DATA_UNIT_LENGTH: usize = 128;
const SOURCE_FILE_NAME: &[u8] = b"source";
const DESTINATION_FILE_NAME: &[u8] = b"destination";
const FILE: &[u8] = b"Octets of a file that spans several File Data PDUs.";

// Each entity knows every other entity with the same configuration, and reaches it at its UDP socket address.
struct Configuration {
    local_entity_identifier: u64,
    remote_address: SocketAddr,
}

impl ManagementInformationBase for Configuration {
    type Address = SocketAddr;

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

    fn remote_entity_configuration_information(&self, remote_entity_identifier: u64) -> Option<RemoteEntityConfigurationInformation<SocketAddr>> {
        Some(RemoteEntityConfigurationInformation {
            remote_entity_identifier,
            protocol_version_number: VERSION,
            unitdata_transfer_address: self.remote_address,
            positive_acknowledgment_timer_interval: Some(Duration::from_millis(500)),
            negative_acknowledgment_timer_interval: Some(Duration::from_millis(500)),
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
        Duration::from_millis(500)
    }
}

// The entity reads the time elapsed since `start` and waits on the same clock through `Alarm`.
#[derive(Clone, Copy)]
struct TokioClock {
    start: Instant,
}

impl Clock for TokioClock {
    fn now(&self) -> Duration {
        self.start.elapsed()
    }
}

impl Alarm for TokioClock {
    type Instant = Duration;

    async fn wait_until(&mut self, instant: Self::Instant) {
        tokio::time::sleep_until(self.start + instant).await;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnitdataTransferLayerError {
    UdpLinkError(UdpLinkError),
    UnknownAddress,
}

// The UT layer: one UDP link to the remote entity, whose UT address is that of the link.
struct UnitdataTransferLayer {
    udp_link: UdpLink,
}

impl ErrorType for UnitdataTransferLayer {
    type Error = UnitdataTransferLayerError;
}

impl<'a> Deliver<UnitdataRequest<'a, SocketAddr>> for UnitdataTransferLayer {
    async fn deliver(&mut self, unitdata_request: UnitdataRequest<'a, SocketAddr>) -> Result<(), Self::Error> {
        if unitdata_request.unitdata_transfer_address != self.udp_link.remote_address() {
            return Err(UnitdataTransferLayerError::UnknownAddress);
        }

        match self.udp_link.deliver(&unitdata_request).await {
            Ok(()) => Ok(()),
            Err(udp_link_error) => Err(UnitdataTransferLayerError::UdpLinkError(udp_link_error)),
        }
    }
}

impl Receive for UnitdataTransferLayer {
    type Item<'b> = UnitdataIndication<'b, SocketAddr>;

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        let remote_address = self.udp_link.remote_address();

        match self.udp_link.receive(buffer).await {
            Ok(protocol_data_unit) => Ok(UnitdataIndication::new(protocol_data_unit, remote_address)),
            Err(udp_link_error) => Err(UnitdataTransferLayerError::UdpLinkError(udp_link_error)),
        }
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

impl ErrorType for Filestore {
    type Error = Infallible;
}

impl<'a> Deliver<VirtualFilestoreRequest<'a>> for Filestore {
    async fn deliver(&mut self, virtual_filestore_request: VirtualFilestoreRequest<'a>) -> Result<(), Self::Error> {
        self.request(virtual_filestore_request);

        Ok(())
    }
}

impl Receive for Filestore {
    type Item<'b> = VirtualFilestoreResult<'b>;

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        // Requests are delivered between calls of `receive`, so an empty queue stays empty while this future is awaited.
        match self.pending_requests.pop_front() {
            Some(pending_request) => Ok(self.answer(pending_request, buffer)),
            None => pending().await,
        }
    }
}

// The requests of the CFDP user: submits `put_request` if any, then waits.
struct UserRequests {
    put_request: Option<PutRequest<'static>>,
}

impl ErrorType for UserRequests {
    type Error = Infallible;
}

impl Receive for UserRequests {
    type Item<'b> = EntityInput<'b>;

    async fn receive<'b>(&mut self, _buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        match self.put_request.take() {
            Some(put_request) => Ok(EntityInput::PutRequest(put_request)),
            None => pending().await,
        }
    }
}

// The indications of the CFDP user: records the condition code and notifies `notify` at Transaction-Finished.indication.
struct UserIndications<'n> {
    entity_name: &'static str,
    condition_code: Option<ConditionCode>,
    notify: &'n Notify,
}

impl ErrorType for UserIndications<'_> {
    type Error = Infallible;
}

impl<'a> Deliver<Indication<'a>> for UserIndications<'_> {
    async fn deliver(&mut self, indication: Indication<'a>) -> Result<(), Self::Error> {
        println!("file_udp_tokio: {} {indication:?}", self.entity_name);

        if let Indication::TransactionFinishedIndication(transaction_finished_indication) = indication {
            self.condition_code = Some(transaction_finished_indication.condition_code);
            self.notify.notify_one();
        }

        Ok(())
    }
}

impl Deliver<FaultLogEntry> for UserIndications<'_> {
    async fn deliver(&mut self, fault_log_entry: FaultLogEntry) -> Result<(), Self::Error> {
        println!("file_udp_tokio: {} {fault_log_entry:?}", self.entity_name);

        Ok(())
    }
}

// `AsyncEntity::run` delivers the error of a rejected PDU here and continues.
impl Deliver<EntityError> for UserIndications<'_> {
    async fn deliver(&mut self, entity_error: EntityError) -> Result<(), Self::Error> {
        println!("file_udp_tokio: {} {entity_error:?}", self.entity_name);

        Ok(())
    }
}

// Declares an async entity over `udp_link`, and its storage for one transaction in each direction, in the enclosing scope.
macro_rules! async_entity {
    ($async_entity:ident, $entity_name:expr, $local_entity_identifier:expr, $clock:expr, $udp_link:expr, $filestore:expr, $notify:expr) => {
        let udp_link: UdpLink = $udp_link;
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
        let entity = match Entity::new(Configuration { local_entity_identifier: $local_entity_identifier, remote_address: udp_link.remote_address() }, $clock, entity_state, 1, 2, 1) {
            Ok(entity) => entity,
            Err(_) => return Err("invalid identifier length"),
        };

        let user_indications = UserIndications {
            entity_name: $entity_name,
            condition_code: None,
            notify: $notify,
        };
        let mut $async_entity = AsyncEntity::new(entity, UnitdataTransferLayer { udp_link }, $filestore, user_indications);
    };
}

async fn bind() -> Result<(UdpSocket, SocketAddr), &'static str> {
    let socket = match UdpSocket::bind(SocketAddr::from(([127, 0, 0, 1], 0))).await {
        Ok(socket) => socket,
        Err(_) => return Err("bind failed"),
    };

    match socket.local_addr() {
        Ok(local_address) => Ok((socket, local_address)),
        Err(_) => Err("no local address"),
    }
}

async fn run() -> Result<(), &'static str> {
    let (sending_socket, sending_address) = match bind().await {
        Ok(bound) => bound,
        Err(error) => return Err(error),
    };

    let (receiving_socket, receiving_address) = match bind().await {
        Ok(bound) => bound,
        Err(error) => return Err(error),
    };

    let put_request = match PutRequest::new(RECEIVING_ENTITY_IDENTIFIER, Some(SOURCE_FILE_NAME), Some(DESTINATION_FILE_NAME), None, &[], None, None, None, &[], &[]) {
        Ok(put_request) => put_request,
        Err(_) => return Err("invalid Put.request"),
    };

    let clock = TokioClock { start: Instant::now() };
    let sent = Notify::new();
    let received = Notify::new();
    let mut source_filestore = Filestore::default();

    source_filestore.files.push((SOURCE_FILE_NAME.to_vec(), FILE.to_vec()));

    async_entity!(async_sending_entity, "sending entity", SENDING_ENTITY_IDENTIFIER, clock, UdpLink::new(sending_socket, receiving_address), source_filestore, &sent);
    async_entity!(async_receiving_entity, "receiving entity", RECEIVING_ENTITY_IDENTIFIER, clock, UdpLink::new(receiving_socket, sending_address), Filestore::default(), &received);

    let mut sending_requests = UserRequests { put_request: Some(put_request) };
    let mut receiving_requests = UserRequests { put_request: None };
    let mut sending_unitdata_buffer = [0u8; MAXIMUM_PROTOCOL_DATA_UNIT_LENGTH];
    let mut sending_filestore_buffer = [0u8; MAXIMUM_PROTOCOL_DATA_UNIT_LENGTH];
    let mut receiving_unitdata_buffer = [0u8; MAXIMUM_PROTOCOL_DATA_UNIT_LENGTH];
    let mut receiving_filestore_buffer = [0u8; MAXIMUM_PROTOCOL_DATA_UNIT_LENGTH];

    // Each `run` repeats until an error, so the entities run until the transaction finishes at both.
    let result = tokio::select! {
        ((), ()) = async { tokio::join!(sent.notified(), received.notified()) } => Ok(()),
        _ = async_sending_entity.run(&mut sending_requests, &mut [], &mut sending_unitdata_buffer, &mut sending_filestore_buffer) => Err("sending entity failed"),
        _ = async_receiving_entity.run(&mut receiving_requests, &mut [], &mut receiving_unitdata_buffer, &mut receiving_filestore_buffer) => Err("receiving entity failed"),
    };

    if let Err(error) = result {
        return Err(error);
    }

    if async_receiving_entity.virtual_filestore().file(DESTINATION_FILE_NAME) != Some(FILE) {
        return Err("unexpected received file");
    }

    if async_sending_entity.user().condition_code != Some(ConditionCode::NoError) || async_receiving_entity.user().condition_code != Some(ConditionCode::NoError) {
        return Err("transaction did not complete");
    }

    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let passed = match run().await {
        Ok(()) => {
            println!("file_udp_tokio: PASSED");

            true
        },
        Err(error) => {
            println!("file_udp_tokio: FAILED: {error}");

            false
        },
    };

    std::process::exit(if passed { 0 } else { 1 });
}
