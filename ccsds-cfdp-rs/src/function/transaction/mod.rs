use core::time::Duration;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
use crate::service::cfdp_service::StatusReport;
use crate::service::cfdp_service::TransactionIdentifier;

pub mod extent_list;
pub mod notice_outbox;
pub mod receiving_transaction;
pub mod sending_transaction;
pub mod transaction_history;
pub mod transaction_metadata;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionError {
    ExtentListFull,
    NoticeOutboxFull,
    MetadataTooLong,
}

/// CCSDS 727.0-B-5 - 4.6.4.3.1 Acknowledged Mode Procedures at the Receiving Entity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Extent {
    pub start: u64,
    pub end: u64,
}

impl Extent {
    pub fn new(start: u64, end: u64) -> Self {
        Self { start, end }
    }
}

/// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timer {
    expiration: Duration,
    suspended_at: Option<Duration>,
}

impl Timer {
    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    pub fn start(now: Duration, interval: Duration) -> Self {
        Self {
            expiration: now.saturating_add(interval),
            suspended_at: None,
        }
    }

    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    pub fn is_expired(&self, now: Duration) -> bool {
        self.suspended_at.is_none() && now >= self.expiration
    }

    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    pub fn expiration(&self) -> Option<Duration> {
        if self.suspended_at.is_some() {
            return None;
        }

        Some(self.expiration)
    }

    /// CCSDS 727.0-B-5 - 4.11.2.6 Notice of Suspension Procedures at the Sending Entity
    pub fn suspend(&mut self, now: Duration) {
        self.suspended_at.get_or_insert(now);
    }

    /// CCSDS 727.0-B-5 - 4.6.7 Resume Procedures
    pub fn resume(&mut self, now: Duration) {
        if let Some(suspended_at) = self.suspended_at.take() {
            self.expiration = self.expiration.saturating_add(now.saturating_sub(suspended_at));
        }
    }
}

/// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PositiveAcknowledgment {
    pub condition_code: ConditionCode,
    pub transmission_retries: u64,
    pub timer: Option<Timer>,
}

/// CCSDS 727.0-B-5 - 4.8.3 Fault Handling Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaultLogEntry {
    pub transaction_identifier: TransactionIdentifier,
    pub condition_code: ConditionCode,
    pub handler_code: HandlerCode,
}

/// CCSDS 727.0-B-5 - 3.2.2 Summary of Primitives
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    Transaction {
        transaction_identifier: TransactionIdentifier,
    },
    EndOfFileSent {
        transaction_identifier: TransactionIdentifier,
    },
    TransactionFinishedAtSendingEntity {
        transaction_identifier: TransactionIdentifier,
        status_report: StatusReport,
        condition_code: ConditionCode,
        file_status: FileStatus,
        delivery_code: DeliveryCode,
    },
    TransactionFinishedAtReceivingEntity {
        receiving_transaction_index: usize,
        transaction_identifier: TransactionIdentifier,
        status_report: StatusReport,
        condition_code: ConditionCode,
        file_status: FileStatus,
        delivery_code: DeliveryCode,
    },
    MetadataReceived {
        receiving_transaction_index: usize,
        transaction_identifier: TransactionIdentifier,
        file_size: Option<u64>,
    },
    FileSegmentReceived {
        transaction_identifier: TransactionIdentifier,
        offset: u64,
        length: u64,
        record_continuation_state: Option<RecordContinuationState>,
    },
    Suspended {
        transaction_identifier: TransactionIdentifier,
        condition_code: ConditionCode,
    },
    Resumed {
        transaction_identifier: TransactionIdentifier,
        progress: u64,
    },
    Report {
        transaction_identifier: TransactionIdentifier,
        status_report: StatusReport,
    },
    Fault {
        transaction_identifier: TransactionIdentifier,
        condition_code: ConditionCode,
        progress: u64,
    },
    Abandoned {
        transaction_identifier: TransactionIdentifier,
        condition_code: ConditionCode,
        progress: u64,
    },
    EndOfFileReceived {
        transaction_identifier: TransactionIdentifier,
    },
    FaultLog(FaultLogEntry),
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::transaction::Timer;

    #[test]
    fn expires_after_interval() {
        let timer = Timer::start(Duration::from_secs(1), Duration::from_secs(5));

        assert_eq!(timer.expiration(), Some(Duration::from_secs(6)));
        assert!(!timer.is_expired(Duration::from_secs(5)));
        assert!(timer.is_expired(Duration::from_secs(6)));
    }

    #[test]
    fn excludes_suspended_time() {
        let mut timer = Timer::start(Duration::from_secs(0), Duration::from_secs(5));

        timer.suspend(Duration::from_secs(2));
        timer.suspend(Duration::from_secs(3));

        assert_eq!(timer.expiration(), None);
        assert!(!timer.is_expired(Duration::from_secs(100)));

        timer.resume(Duration::from_secs(12));
        timer.resume(Duration::from_secs(50));

        assert_eq!(timer.expiration(), Some(Duration::from_secs(15)));
    }
}
