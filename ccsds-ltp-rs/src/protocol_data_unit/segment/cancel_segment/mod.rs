pub mod cancel_segment;

/// RFC 5326 - 3.2.4 Session Management Segments
pub const REASON_CODE_LENGTH: usize = 1;

/// RFC 5326 - 3.2.4 Session Management Segments
pub const REASON_CODE_USR_CNCLD: u8 = 0x00;

/// RFC 5326 - 3.2.4 Session Management Segments
pub const REASON_CODE_UNREACH: u8 = 0x01;

/// RFC 5326 - 3.2.4 Session Management Segments
pub const REASON_CODE_RLEXC: u8 = 0x02;

/// RFC 5326 - 3.2.4 Session Management Segments
pub const REASON_CODE_MISCOLORED: u8 = 0x03;

/// RFC 5326 - 3.2.4 Session Management Segments
pub const REASON_CODE_SYS_CNCLD: u8 = 0x04;

/// RFC 5326 - 3.2.4 Session Management Segments
pub const REASON_CODE_RXMTCYCEXC: u8 = 0x05;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelSegmentError {
    InvalidLength,
}

/// RFC 5326 - 3.2.4 Session Management Segments
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReasonCode {
    ClientServiceCanceledSession,
    UnreachableClientService,
    RetransmissionLimitExceeded,
    Miscolored,
    SystemErrorCondition,
    RetransmissionCyclesLimitExceeded,
    Reserved(u8),
}

impl From<u8> for ReasonCode {
    fn from(value: u8) -> Self {
        match value {
            REASON_CODE_USR_CNCLD => ReasonCode::ClientServiceCanceledSession,
            REASON_CODE_UNREACH => ReasonCode::UnreachableClientService,
            REASON_CODE_RLEXC => ReasonCode::RetransmissionLimitExceeded,
            REASON_CODE_MISCOLORED => ReasonCode::Miscolored,
            REASON_CODE_SYS_CNCLD => ReasonCode::SystemErrorCondition,
            REASON_CODE_RXMTCYCEXC => ReasonCode::RetransmissionCyclesLimitExceeded,
            _ => ReasonCode::Reserved(value),
        }
    }
}

impl From<ReasonCode> for u8 {
    fn from(value: ReasonCode) -> Self {
        match value {
            ReasonCode::ClientServiceCanceledSession => REASON_CODE_USR_CNCLD,
            ReasonCode::UnreachableClientService => REASON_CODE_UNREACH,
            ReasonCode::RetransmissionLimitExceeded => REASON_CODE_RLEXC,
            ReasonCode::Miscolored => REASON_CODE_MISCOLORED,
            ReasonCode::SystemErrorCondition => REASON_CODE_SYS_CNCLD,
            ReasonCode::RetransmissionCyclesLimitExceeded => REASON_CODE_RXMTCYCEXC,
            ReasonCode::Reserved(value) => value,
        }
    }
}
