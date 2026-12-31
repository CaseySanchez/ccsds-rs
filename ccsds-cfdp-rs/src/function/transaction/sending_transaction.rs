use core::time::Duration;

use crate::function::transaction::Extent;
use crate::function::transaction::PositiveAcknowledgment;
use crate::function::transaction::Timer;
use crate::function::transaction::extent_list::ExtentList;
use crate::function::transaction::transaction_metadata::TransactionMetadata;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::ResponseRequired;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 4.6.1.1.4 Copy File Procedures at the Sending Entity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceFile {
    Absent,
    Unopened,
    Opening,
    Open,
}

/// CCSDS 727.0-B-5 - 4.6.1.1 Copy File Procedures at the Sending Entity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendingTransactionState {
    pub transaction_identifier: TransactionIdentifier,
    pub destination_entity_identifier: u64,
    pub transmission_mode: TransmissionMode,
    pub segmentation_control: SegmentationControl,
    pub closure_requested: ClosureRequested,
    pub checksum_type: u8,
    pub source_file: SourceFile,
    pub large_file_flag: LargeFileFlag,
    pub file_size: Option<u64>,
    pub metadata_pending: bool,
    pub progress: u64,
    pub file_data_sent: bool,
    pub outstanding_read: Option<u64>,
    pub file_checksum: u32,
    pub end_of_file_condition_code: Option<ConditionCode>,
    pub end_of_file_pending: bool,
    pub canceled: bool,
    pub suspended: bool,
    pub frozen: bool,
    pub positive_acknowledgment: Option<PositiveAcknowledgment>,
    pub check_timer: Option<Timer>,
    pub inactivity_timer: Option<Timer>,
    pub finished_acknowledgment: Option<ConditionCode>,
    pub prompt: Option<ResponseRequired>,
    pub closing: bool,
}

impl SendingTransactionState {
    /// CCSDS 727.0-B-5 - 4.12.2.2 Transmission Opportunity Procedures
    pub fn is_inhibited(&self) -> bool {
        self.suspended || self.frozen
    }

    /// CCSDS 727.0-B-5 - 4.11.2.6.2 Notice of Suspension Procedures at the Sending Entity
    pub fn suspend_timers(&mut self, now: Duration) {
        if let Some(PositiveAcknowledgment { timer: Some(timer), .. }) = &mut self.positive_acknowledgment {
            timer.suspend(now);
        }

        if let Some(inactivity_timer) = &mut self.inactivity_timer {
            inactivity_timer.suspend(now);
        }
    }

    /// CCSDS 727.0-B-5 - 4.6.7.2.2 Resume Procedures at the Sending Entity
    pub fn resume_timers(&mut self, now: Duration) {
        if let Some(PositiveAcknowledgment { timer: Some(timer), .. }) = &mut self.positive_acknowledgment {
            timer.resume(now);
        }

        if let Some(inactivity_timer) = &mut self.inactivity_timer {
            inactivity_timer.resume(now);
        }
    }

    /// CCSDS 727.0-B-5 - 4.11.1.1.1 Notice of Completion Procedures at the Sending Entity
    pub fn terminate(&mut self) {
        self.metadata_pending = false;
        self.file_data_sent = true;
        self.outstanding_read = None;
        self.end_of_file_pending = false;
        self.positive_acknowledgment = None;
        self.check_timer = None;
        self.inactivity_timer = None;
        self.prompt = None;
    }

    pub fn next_expiration(&self) -> Option<Duration> {
        if self.closing {
            return None;
        }

        let positive_acknowledgment_timer = self.positive_acknowledgment.and_then(|positive_acknowledgment| positive_acknowledgment.timer);

        [positive_acknowledgment_timer, self.check_timer, self.inactivity_timer].into_iter().flatten().filter_map(|timer| timer.expiration()).min()
    }
}

/// CCSDS 727.0-B-5 - 4.6.1.1 Copy File Procedures at the Sending Entity
#[derive(Debug)]
pub struct SendingTransaction<'s> {
    pub transaction_metadata: TransactionMetadata<'s>,
    pub retransmission_extents: ExtentList<'s>,
    pub state: Option<SendingTransactionState>,
}

impl<'s> SendingTransaction<'s> {
    pub fn new(metadata_buffer: &'s mut [u8], retransmission_extents: &'s mut [Extent]) -> Self {
        Self {
            transaction_metadata: TransactionMetadata::new(metadata_buffer),
            retransmission_extents: ExtentList::new(retransmission_extents),
            state: None,
        }
    }

    pub fn close(&mut self) {
        self.transaction_metadata.clear();
        self.retransmission_extents.clear();
        self.state = None;
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::test_support::sending_transaction_state;
    use crate::function::transaction::Extent;
    use crate::function::transaction::Timer;
    use crate::function::transaction::sending_transaction::SendingTransaction;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;

    #[test]
    fn expires_at_the_earliest_running_timer() {
        let mut state = sending_transaction_state(TransmissionMode::Acknowledged);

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
        let mut state = sending_transaction_state(TransmissionMode::Acknowledged);

        state.inactivity_timer = Some(Timer::start(Duration::ZERO, Duration::from_secs(9)));
        state.suspend_timers(Duration::from_secs(1));

        assert_eq!(state.next_expiration(), None);

        state.resume_timers(Duration::from_secs(4));

        assert_eq!(state.next_expiration(), Some(Duration::from_secs(12)));
    }

    #[test]
    fn is_inhibited_while_suspended_or_frozen() {
        for (suspended, frozen) in [(false, false), (false, true), (true, false), (true, true)] {
            let mut state = sending_transaction_state(TransmissionMode::Acknowledged);

            state.suspended = suspended;
            state.frozen = frozen;

            assert_eq!(state.is_inhibited(), suspended || frozen);
        }
    }

    #[test]
    fn clears_its_storage_when_closed() {
        let mut metadata_buffer = [0u8; 32];
        let mut extents = [Extent::default(); 2];
        let mut sending_transaction = SendingTransaction::new(&mut metadata_buffer, &mut extents);

        assert!(sending_transaction.transaction_metadata.store(b"a", b"b", &[]).is_ok());

        sending_transaction.state = Some(sending_transaction_state(TransmissionMode::Acknowledged));
        sending_transaction.close();

        assert!(sending_transaction.state.is_none());
        assert!(sending_transaction.transaction_metadata.metadata().is_none());
    }
}
