pub mod fault_handler_override;
pub mod fault_handler_override_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultHandlerOverrideError {
    InvalidLength,
    InvalidConditionCode,
    InvalidHandlerCode,
}

pub const FAULT_HANDLER_OVERRIDE_LENGTH: usize = 1;

pub const HANDLER_CODE_ISSUE_NOTICE_OF_CANCELLATION: u8 = 1;
pub const HANDLER_CODE_ISSUE_NOTICE_OF_SUSPENSION: u8 = 2;
pub const HANDLER_CODE_IGNORE_ERROR: u8 = 3;
pub const HANDLER_CODE_ABANDON_TRANSACTION: u8 = 4;

/// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandlerCode {
    IssueNoticeOfCancellation,
    IssueNoticeOfSuspension,
    IgnoreError,
    AbandonTransaction,
    Reserved(u8),
}

impl TryFrom<u8> for HandlerCode {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
    fn try_from(handler_code: u8) -> Result<Self, Self::Error> {
        match handler_code {
            HANDLER_CODE_ISSUE_NOTICE_OF_CANCELLATION => Ok(HandlerCode::IssueNoticeOfCancellation),
            HANDLER_CODE_ISSUE_NOTICE_OF_SUSPENSION => Ok(HandlerCode::IssueNoticeOfSuspension),
            HANDLER_CODE_IGNORE_ERROR => Ok(HandlerCode::IgnoreError),
            HANDLER_CODE_ABANDON_TRANSACTION => Ok(HandlerCode::AbandonTransaction),
            0b0000 | 0b0101..=0b1111 => Ok(HandlerCode::Reserved(handler_code)),
            _ => Err(handler_code),
        }
    }
}

impl From<HandlerCode> for u8 {
    /// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
    fn from(handler_code: HandlerCode) -> u8 {
        match handler_code {
            HandlerCode::IssueNoticeOfCancellation => HANDLER_CODE_ISSUE_NOTICE_OF_CANCELLATION,
            HandlerCode::IssueNoticeOfSuspension => HANDLER_CODE_ISSUE_NOTICE_OF_SUSPENSION,
            HandlerCode::IgnoreError => HANDLER_CODE_IGNORE_ERROR,
            HandlerCode::AbandonTransaction => HANDLER_CODE_ABANDON_TRANSACTION,
            HandlerCode::Reserved(handler_code) => handler_code,
        }
    }
}
