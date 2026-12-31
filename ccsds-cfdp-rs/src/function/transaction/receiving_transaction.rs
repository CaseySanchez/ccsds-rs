use core::time::Duration;

use crate::function::transaction::Extent;
use crate::function::transaction::PositiveAcknowledgment;
use crate::function::transaction::Timer;
use crate::function::transaction::extent_list::ExtentList;
use crate::function::transaction::transaction_metadata::TransactionMetadata;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 4.6.1.2.9 Copy File Procedures at the Receiving Entity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceivedEndOfFile {
    pub file_size: u64,
    pub file_checksum: u32,
}

/// CCSDS 727.0-B-5 - 4.6.4.3.3 Acknowledged Mode Procedures at the Receiving Entity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NegativeAcknowledgmentSequence {
    pub scope: Extent,
    pub metadata_requested: bool,
}

/// CCSDS 727.0-B-5 - 4.6.1.2.8 Copy File Procedures at the Receiving Entity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceptionPhase {
    Receiving,
    ComputingChecksum { offset: u64, file_checksum: u32 },
    CompletingFile,
    ExecutingFilestoreRequests { index: usize },
    Finished,
}

/// CCSDS 727.0-B-5 - 4.6.1.2 Copy File Procedures at the Receiving Entity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceivingTransactionState {
    pub transaction_identifier: TransactionIdentifier,
    pub transmission_mode: TransmissionMode,
    pub large_file_flag: LargeFileFlag,
    pub closure_requested: ClosureRequested,
    pub checksum_type: u8,
    pub metadata_received: bool,
    pub end_of_file: Option<ReceivedEndOfFile>,
    pub progress: u64,
    pub reception_phase: ReceptionPhase,
    pub evaluation_pending: bool,
    pub request_outstanding: bool,
    pub faulted: bool,
    pub filestore_request_failed: bool,
    pub condition_code: ConditionCode,
    pub delivery_code: DeliveryCode,
    pub file_status: FileStatus,
    pub fault_location: Option<u64>,
    pub disposition_pending: bool,
    pub end_of_file_acknowledgment: Option<ConditionCode>,
    pub end_of_scope: u64,
    pub metadata_requested: bool,
    pub negative_acknowledgment_sequence: Option<NegativeAcknowledgmentSequence>,
    pub negative_acknowledgment_timer: Option<Timer>,
    pub negative_acknowledgment_expirations: u64,
    pub keep_alive_pending: bool,
    pub keep_alive_timer: Option<Timer>,
    pub finished_pending: bool,
    pub positive_acknowledgment: Option<PositiveAcknowledgment>,
    pub check_timer: Option<Timer>,
    pub check_timer_expirations: u64,
    pub inactivity_timer: Option<Timer>,
    pub canceled: bool,
    pub suspended: bool,
    pub frozen: bool,
    pub closing: bool,
}

impl ReceivingTransactionState {
    pub fn new(transaction_identifier: TransactionIdentifier, transmission_mode: TransmissionMode, large_file_flag: LargeFileFlag, frozen: bool) -> Self {
        Self {
            transaction_identifier,
            transmission_mode,
            large_file_flag,
            closure_requested: ClosureRequested::NotRequested,
            checksum_type: 0,
            metadata_received: false,
            end_of_file: None,
            progress: 0,
            reception_phase: ReceptionPhase::Receiving,
            evaluation_pending: false,
            request_outstanding: false,
            faulted: false,
            filestore_request_failed: false,
            condition_code: ConditionCode::NoError,
            delivery_code: DeliveryCode::DataIncomplete,
            file_status: FileStatus::Unreported,
            fault_location: None,
            disposition_pending: false,
            end_of_file_acknowledgment: None,
            end_of_scope: 0,
            metadata_requested: false,
            negative_acknowledgment_sequence: None,
            negative_acknowledgment_timer: None,
            negative_acknowledgment_expirations: 0,
            keep_alive_pending: false,
            keep_alive_timer: None,
            finished_pending: false,
            positive_acknowledgment: None,
            check_timer: None,
            check_timer_expirations: 0,
            inactivity_timer: None,
            canceled: false,
            suspended: false,
            frozen,
            closing: false,
        }
    }

    /// CCSDS 727.0-B-5 - 4.12.2.7 Reception Opportunity Procedures
    pub fn is_inhibited(&self) -> bool {
        self.suspended || self.frozen
    }

    pub fn is_finished(&self) -> bool {
        self.reception_phase == ReceptionPhase::Finished
    }

    fn timers_mut(&mut self) -> impl Iterator<Item = &mut Timer> {
        let positive_acknowledgment_timer = match &mut self.positive_acknowledgment {
            Some(positive_acknowledgment) => positive_acknowledgment.timer.as_mut(),
            None => None,
        };

        [positive_acknowledgment_timer, self.negative_acknowledgment_timer.as_mut(), self.keep_alive_timer.as_mut(), self.inactivity_timer.as_mut()].into_iter().flatten()
    }

    /// CCSDS 727.0-B-5 - 4.11.2.7 Notice of Suspension Procedures at the Receiving Entity
    pub fn suspend_timers(&mut self, now: Duration) {
        self.timers_mut().for_each(|timer| timer.suspend(now));
    }

    /// CCSDS 727.0-B-5 - 4.6.7.3 Resume Procedures at the Receiving Entity
    pub fn resume_timers(&mut self, now: Duration) {
        self.timers_mut().for_each(|timer| timer.resume(now));
    }

    /// CCSDS 727.0-B-5 - 4.11.1.2.1 Notice of Completion Procedures at the Receiving Entity
    pub fn terminate(&mut self) {
        self.reception_phase = ReceptionPhase::Finished;
        self.evaluation_pending = false;
        self.request_outstanding = false;
        self.negative_acknowledgment_sequence = None;
        self.negative_acknowledgment_timer = None;
        self.keep_alive_pending = false;
        self.keep_alive_timer = None;
        self.positive_acknowledgment = None;
        self.check_timer = None;
        self.inactivity_timer = None;
    }

    pub fn next_expiration(&self) -> Option<Duration> {
        if self.closing {
            return None;
        }

        let positive_acknowledgment_timer = self.positive_acknowledgment.and_then(|positive_acknowledgment| positive_acknowledgment.timer);

        [positive_acknowledgment_timer, self.negative_acknowledgment_timer, self.keep_alive_timer, self.check_timer, self.inactivity_timer]
            .into_iter()
            .flatten()
            .filter_map(|timer| timer.expiration())
            .min()
    }
}

/// CCSDS 727.0-B-5 - 4.6.1.2 Copy File Procedures at the Receiving Entity
#[derive(Debug)]
pub struct ReceivingTransaction<'s> {
    pub transaction_metadata: TransactionMetadata<'s>,
    pub received_extents: ExtentList<'s>,
    pub filestore_responses: &'s mut [u8],
    pub filestore_responses_length: usize,
    pub state: Option<ReceivingTransactionState>,
}

impl<'s> ReceivingTransaction<'s> {
    pub fn new(metadata_buffer: &'s mut [u8], received_extents: &'s mut [Extent], filestore_responses: &'s mut [u8]) -> Self {
        Self {
            transaction_metadata: TransactionMetadata::new(metadata_buffer),
            received_extents: ExtentList::new(received_extents),
            filestore_responses,
            filestore_responses_length: 0,
            state: None,
        }
    }

    pub fn close(&mut self) {
        self.transaction_metadata.clear();
        self.received_extents.clear();
        self.filestore_responses_length = 0;
        self.state = None;
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::test_support::receiving_transaction_state;
    use crate::function::transaction::Extent;
    use crate::function::transaction::Timer;
    use crate::function::transaction::receiving_transaction::ReceivingTransaction;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;

    #[test]
    fn expires_at_the_earliest_running_timer() {
        let mut state = receiving_transaction_state(TransmissionMode::Acknowledged);

        assert_eq!(state.next_expiration(), None);

        state.inactivity_timer = Some(Timer::start(Duration::ZERO, Duration::from_secs(9)));
        state.check_timer = Some(Timer::start(Duration::ZERO, Duration::from_secs(5)));

        assert_eq!(state.next_expiration(), Some(Duration::from_secs(5)));

        state.closing = true;

        assert_eq!(state.next_expiration(), None);

        state.closing = false;
        state.terminate();

        assert_eq!(state.next_expiration(), None);
    }

    #[test]
    fn stops_the_inactivity_timer_while_suspended() {
        let mut state = receiving_transaction_state(TransmissionMode::Acknowledged);

        state.inactivity_timer = Some(Timer::start(Duration::ZERO, Duration::from_secs(9)));
        state.suspend_timers(Duration::from_secs(1));

        assert_eq!(state.next_expiration(), None);

        state.resume_timers(Duration::from_secs(4));

        assert_eq!(state.next_expiration(), Some(Duration::from_secs(12)));
    }

    #[test]
    fn is_inhibited_while_suspended_or_frozen() {
        for (suspended, frozen) in [(false, false), (false, true), (true, false), (true, true)] {
            let mut state = receiving_transaction_state(TransmissionMode::Acknowledged);

            state.suspended = suspended;
            state.frozen = frozen;

            assert_eq!(state.is_inhibited(), suspended || frozen);
        }
    }

    #[test]
    fn clears_its_storage_when_closed() {
        let mut metadata_buffer = [0u8; 32];
        let mut extents = [Extent::default(); 2];
        let mut filestore_responses = [0u8; 8];
        let mut receiving_transaction = ReceivingTransaction::new(&mut metadata_buffer, &mut extents, &mut filestore_responses);

        assert!(receiving_transaction.transaction_metadata.store(b"a", b"b", &[]).is_ok());

        receiving_transaction.state = Some(receiving_transaction_state(TransmissionMode::Acknowledged));
        receiving_transaction.close();

        assert!(receiving_transaction.state.is_none());
        assert!(receiving_transaction.transaction_metadata.metadata().is_none());
    }
}
