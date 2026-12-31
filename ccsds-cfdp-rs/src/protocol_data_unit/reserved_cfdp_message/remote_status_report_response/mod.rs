pub mod remote_status_report_response;
pub mod remote_status_report_response_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteStatusReportResponseError {
    InvalidLength,
    LengthMismatch,
    InvalidSpare,
    InvalidLengthOfEntityIdentifier,
    InvalidLengthOfTransactionSequenceNumber,
}

pub const REMOTE_STATUS_REPORT_RESPONSE_MINIMUM_LENGTH: usize = 4;
pub const REMOTE_STATUS_REPORT_RESPONSE_MAXIMUM_LENGTH: usize = 18;

pub const LENGTH_OF_ENTITY_IDENTIFIER_MINIMUM: u8 = 1;
pub const LENGTH_OF_ENTITY_IDENTIFIER_MAXIMUM: u8 = 8;

pub const LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MINIMUM: u8 = 1;
pub const LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MAXIMUM: u8 = 8;

pub const REPORT_RESPONSE_CODE_UNSUCCESSFUL: u8 = 0;
pub const REPORT_RESPONSE_CODE_SUCCESSFUL: u8 = 1;

/// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportResponseCode {
    Unsuccessful,
    Successful,
}

impl TryFrom<u8> for ReportResponseCode {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    fn try_from(report_response_code: u8) -> Result<Self, Self::Error> {
        match report_response_code {
            REPORT_RESPONSE_CODE_UNSUCCESSFUL => Ok(ReportResponseCode::Unsuccessful),
            REPORT_RESPONSE_CODE_SUCCESSFUL => Ok(ReportResponseCode::Successful),
            _ => Err(report_response_code),
        }
    }
}

impl From<ReportResponseCode> for u8 {
    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    fn from(report_response_code: ReportResponseCode) -> u8 {
        match report_response_code {
            ReportResponseCode::Unsuccessful => REPORT_RESPONSE_CODE_UNSUCCESSFUL,
            ReportResponseCode::Successful => REPORT_RESPONSE_CODE_SUCCESSFUL,
        }
    }
}
