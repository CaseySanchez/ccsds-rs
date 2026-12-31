use core::cell::Cell;
use core::cell::RefCell;
use core::future::poll_fn;
use core::task::Poll;
use core::time::Duration;

use ccsds_io_rs::alarm::Alarm;
use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;
use ccsds_io_rs::receive::Receive;

use crate::function::test_support::TestManagementInformationBase;
use crate::function::transaction::FaultLogEntry;
use crate::function::virtual_filestore::VirtualFilestoreRequest;
use crate::function::virtual_filestore::VirtualFilestoreResult;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::service::cfdp_service::Indication;
use crate::service::cfdp_service::TransactionIdentifier;
use crate::service::entity::EntityError;
use crate::service::entity::EntityInput;
use crate::service::entity::async_entity::AsyncEntity;
use crate::service::test_support::TestClock;
use crate::service::unitdata_transfer_service::unitdata_indication::UnitdataIndication;
use crate::service::unitdata_transfer_service::unitdata_request::UnitdataRequest;

pub(crate) const FILE_LENGTH: usize = 60;
const POLLS_BEFORE_EXPIRATION: usize = 8;

pub(crate) type TestAsyncEntity<'s, 'l> = AsyncEntity<'s, TestManagementInformationBase, TestClock, TestLower<'l>, TestVirtualFilestore, TestUser<'l>>;

impl Alarm for TestClock {
    type Instant = Duration;

    /// Reaches `instant` after enough polls for the data units in transit to be received first.
    async fn wait_until(&mut self, instant: Self::Instant) {
        let mut polls = 0;

        poll_fn(|_| {
            polls += 1;

            if polls < POLLS_BEFORE_EXPIRATION { Poll::Pending } else { Poll::Ready(()) }
        })
        .await;

        self.now = self.now.max(instant);
    }
}

/// The PDUs in transit in one direction.
#[derive(Debug)]
pub(crate) struct Link {
    protocol_data_units: RefCell<[([u8; 128], usize); 32]>,
    count: Cell<usize>,
    received: Cell<usize>,
}

impl Link {
    pub(crate) fn new() -> Self {
        Self {
            protocol_data_units: RefCell::new([([0; 128], 0); 32]),
            count: Cell::new(0),
            received: Cell::new(0),
        }
    }

    pub(crate) fn count(&self) -> usize {
        self.count.get()
    }

    pub(crate) fn push(&self, protocol_data_unit: &[u8]) {
        let (octets, length) = &mut self.protocol_data_units.borrow_mut()[self.count.get()];

        octets[..protocol_data_unit.len()].copy_from_slice(protocol_data_unit);
        *length = protocol_data_unit.len();

        self.count.set(self.count.get() + 1);
    }
}

pub(crate) struct TestLower<'l> {
    pub(crate) outgoing: &'l Link,
    pub(crate) incoming: &'l Link,
    pub(crate) rejected: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Rejected;

impl ErrorType for TestLower<'_> {
    type Error = Rejected;
}

impl<'a> Deliver<UnitdataRequest<'a, u16>> for TestLower<'_> {
    async fn deliver(&mut self, unitdata_request: UnitdataRequest<'a, u16>) -> Result<(), Self::Error> {
        if self.rejected {
            return Err(Rejected);
        }

        self.outgoing.push(unitdata_request.unitdata_transfer_service_data_unit);

        Ok(())
    }
}

impl Receive for TestLower<'_> {
    type Item<'b> = UnitdataIndication<'b, u16>;

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        if self.rejected {
            return Err(Rejected);
        }

        let index = poll_fn(|_| {
            let index = self.incoming.received.get();

            if index < self.incoming.count.get() { Poll::Ready(index) } else { Poll::Pending }
        })
        .await;

        self.incoming.received.set(index + 1);

        let (octets, length) = &self.incoming.protocol_data_units.borrow()[index];

        buffer[..*length].copy_from_slice(&octets[..*length]);

        Ok(UnitdataIndication::new(&buffer[..*length], 0))
    }
}

#[derive(Debug, Clone, Copy)]
enum Request {
    Open(TransactionIdentifier),
    Read(TransactionIdentifier, u64, usize),
    ReadReceived(TransactionIdentifier, u64, usize),
    Complete(TransactionIdentifier),
}

/// A virtual filestore holding one source file and one received file.
pub(crate) struct TestVirtualFilestore {
    pub(crate) source_file: [u8; FILE_LENGTH],
    pub(crate) received_file: [u8; FILE_LENGTH],
    pub(crate) rejected: bool,
    requests: [Option<Request>; 4],
}

impl TestVirtualFilestore {
    pub(crate) fn new() -> Self {
        let mut source_file = [0u8; FILE_LENGTH];

        for (index, octet) in source_file.iter_mut().enumerate() {
            *octet = index as u8;
        }

        Self {
            source_file,
            received_file: [0; FILE_LENGTH],
            rejected: false,
            requests: [None; 4],
        }
    }
}

impl ErrorType for TestVirtualFilestore {
    type Error = Rejected;
}

impl<'a> Deliver<VirtualFilestoreRequest<'a>> for TestVirtualFilestore {
    async fn deliver(&mut self, virtual_filestore_request: VirtualFilestoreRequest<'a>) -> Result<(), Self::Error> {
        if self.rejected {
            return Err(Rejected);
        }

        let request = match virtual_filestore_request {
            VirtualFilestoreRequest::OpenSourceFile { transaction_identifier, .. } => Request::Open(transaction_identifier),
            VirtualFilestoreRequest::ReadSourceFile { transaction_identifier, offset, maximum_length, .. } => Request::Read(transaction_identifier, offset, maximum_length),
            VirtualFilestoreRequest::ReadReceivedFile { transaction_identifier, offset, maximum_length } => Request::ReadReceived(transaction_identifier, offset, maximum_length),
            VirtualFilestoreRequest::CompleteReceivedFile { transaction_identifier, .. } => Request::Complete(transaction_identifier),
            VirtualFilestoreRequest::WriteReceivedFile { offset, file_data, .. } => {
                let start = offset as usize;

                self.received_file[start..start + file_data.len()].copy_from_slice(file_data);

                return Ok(());
            },
            _ => return Ok(()),
        };

        *self.requests.iter_mut().find(|slot| slot.is_none()).unwrap() = Some(request);

        Ok(())
    }
}

impl Receive for TestVirtualFilestore {
    type Item<'b> = VirtualFilestoreResult<'b>;

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        if self.rejected {
            return Err(Rejected);
        }

        let request = poll_fn(|_| match self.requests[0].take() {
            Some(request) => Poll::Ready(request),
            None => Poll::Pending,
        })
        .await;

        self.requests.rotate_left(1);

        match request {
            Request::Open(transaction_identifier) => Ok(VirtualFilestoreResult::SourceFileOpened { transaction_identifier, file_size: Some(FILE_LENGTH as u64) }),
            Request::Read(transaction_identifier, offset, maximum_length) => {
                let start = offset as usize;
                let end = FILE_LENGTH.min(start + maximum_length);

                buffer[..end - start].copy_from_slice(&self.source_file[start..end]);

                Ok(VirtualFilestoreResult::SourceFileRead {
                    transaction_identifier,
                    offset,
                    file_data: &buffer[..end - start],
                    record_continuation_state: RecordContinuationState::StartOfRecord,
                    segment_metadata: &[],
                    end_of_file: end == FILE_LENGTH,
                })
            },
            Request::ReadReceived(transaction_identifier, offset, maximum_length) => {
                let start = offset as usize;
                let end = FILE_LENGTH.min(start + maximum_length);

                buffer[..end - start].copy_from_slice(&self.received_file[start..end]);

                Ok(VirtualFilestoreResult::ReceivedFileRead { transaction_identifier, offset, file_data: &buffer[..end - start] })
            },
            Request::Complete(transaction_identifier) => Ok(VirtualFilestoreResult::ReceivedFileCompleted { transaction_identifier }),
        }
    }
}

/// Counts the indications delivered, and in `finished` those at every entity that conclude a transaction.
pub(crate) struct TestUser<'l> {
    pub(crate) finished: &'l Cell<usize>,
    pub(crate) indications: usize,
    pub(crate) fault_log_entries: usize,
    pub(crate) entity_errors: usize,
    pub(crate) entity_error: Option<EntityError>,
    pub(crate) condition_code: Option<ConditionCode>,
    pub(crate) rejected: bool,
}

impl<'l> TestUser<'l> {
    pub(crate) fn new(finished: &'l Cell<usize>) -> Self {
        Self {
            finished,
            indications: 0,
            fault_log_entries: 0,
            entity_errors: 0,
            entity_error: None,
            condition_code: None,
            rejected: false,
        }
    }
}

impl ErrorType for TestUser<'_> {
    type Error = Rejected;
}

impl<'a> Deliver<Indication<'a>> for TestUser<'_> {
    async fn deliver(&mut self, indication: Indication<'a>) -> Result<(), Self::Error> {
        if self.rejected {
            return Err(Rejected);
        }

        self.indications += 1;

        if let Indication::TransactionFinishedIndication(transaction_finished_indication) = indication {
            self.condition_code = Some(transaction_finished_indication.condition_code);
            self.finished.set(self.finished.get() + 1);
        }

        Ok(())
    }
}

impl Deliver<FaultLogEntry> for TestUser<'_> {
    async fn deliver(&mut self, _fault_log_entry: FaultLogEntry) -> Result<(), Self::Error> {
        if self.rejected {
            return Err(Rejected);
        }

        self.fault_log_entries += 1;

        Ok(())
    }
}

impl Deliver<EntityError> for TestUser<'_> {
    async fn deliver(&mut self, entity_error: EntityError) -> Result<(), Self::Error> {
        if self.rejected {
            return Err(Rejected);
        }

        self.entity_errors += 1;
        self.entity_error = Some(entity_error);

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Exhausted;

/// Returns each of `entity_inputs`, then `Exhausted` once `finished` reaches `finished_at`.
pub(crate) struct TestInputs<'l> {
    pub(crate) entity_inputs: &'l [EntityInput<'static>],
    pub(crate) index: usize,
    pub(crate) finished: &'l Cell<usize>,
    pub(crate) finished_at: usize,
}

impl ErrorType for TestInputs<'_> {
    type Error = Exhausted;
}

impl Receive for TestInputs<'_> {
    type Item<'b> = EntityInput<'b>;

    async fn receive<'b>(&mut self, _buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        if let Some(entity_input) = self.entity_inputs.get(self.index) {
            self.index += 1;

            return Ok(*entity_input);
        }

        poll_fn(|_| if self.finished.get() >= self.finished_at { Poll::Ready(Err(Exhausted)) } else { Poll::Pending }).await
    }
}

macro_rules! async_entity {
    ($async_entity:ident, $local_entity_identifier:expr, $outgoing:expr, $incoming:expr, $finished:expr) => {
        crate::service::test_support::test_entity!(entity, $local_entity_identifier, 128);

        let mut $async_entity: crate::service::async_test_support::TestAsyncEntity<'_, '_> = crate::service::entity::async_entity::AsyncEntity::new(
            entity,
            crate::service::async_test_support::TestLower {
                outgoing: $outgoing,
                incoming: $incoming,
                rejected: false,
            },
            crate::service::async_test_support::TestVirtualFilestore::new(),
            crate::service::async_test_support::TestUser::new($finished),
        );
    };
}

pub(crate) use async_entity;
