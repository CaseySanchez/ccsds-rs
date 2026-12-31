pub mod end_of_file;
pub mod finished;
pub mod acknowledgment;
pub mod metadata;
pub mod negative_acknowledgment;
pub mod prompt;
pub mod keep_alive;

pub mod file_directive;
pub mod file_directive_mut;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::AcknowledgmentError;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::acknowledgment::Acknowledgment;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::acknowledgment_mut::AcknowledgmentMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::EndOfFileError;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::end_of_file::EndOfFile;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::end_of_file_mut::EndOfFileMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FinishedError;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::finished::Finished;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::finished_mut::FinishedMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::keep_alive::KeepAliveError;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::keep_alive::keep_alive::KeepAlive;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::keep_alive::keep_alive_mut::KeepAliveMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::MetadataError;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::metadata::Metadata;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::metadata_mut::MetadataMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::NegativeAcknowledgmentError;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::negative_acknowledgment::NegativeAcknowledgment;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::negative_acknowledgment::negative_acknowledgment_mut::NegativeAcknowledgmentMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::PromptError;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::prompt::Prompt;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::prompt_mut::PromptMut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileDirectiveError {
    InvalidLength,
    InvalidDirectiveCode,
    EndOfFileError(EndOfFileError),
    FinishedError(FinishedError),
    AcknowledgmentError(AcknowledgmentError),
    MetadataError(MetadataError),
    NegativeAcknowledgmentError(NegativeAcknowledgmentError),
    PromptError(PromptError),
    KeepAliveError(KeepAliveError),
}

pub const DIRECTIVE_CODE_LENGTH: usize = 1;

/// CCSDS 727.0-B-5 - 5.2.1 General
pub enum DirectiveParameterField<'a> {
    EndOfFile(EndOfFile<'a>),
    Finished(Finished<'a>),
    Acknowledgment(Acknowledgment<'a>),
    Metadata(Metadata<'a>),
    NegativeAcknowledgment(NegativeAcknowledgment<'a>),
    Prompt(Prompt<'a>),
    KeepAlive(KeepAlive<'a>),
}

/// CCSDS 727.0-B-5 - 5.2.1 General
pub enum DirectiveParameterFieldMut<'a> {
    EndOfFile(EndOfFileMut<'a>),
    Finished(FinishedMut<'a>),
    Acknowledgment(AcknowledgmentMut<'a>),
    Metadata(MetadataMut<'a>),
    NegativeAcknowledgment(NegativeAcknowledgmentMut<'a>),
    Prompt(PromptMut<'a>),
    KeepAlive(KeepAliveMut<'a>),
}

pub const DIRECTIVE_CODE_END_OF_FILE: u8 = 0x04;
pub const DIRECTIVE_CODE_FINISHED: u8 = 0x05;
pub const DIRECTIVE_CODE_ACKNOWLEDGMENT: u8 = 0x06;
pub const DIRECTIVE_CODE_METADATA: u8 = 0x07;
pub const DIRECTIVE_CODE_NEGATIVE_ACKNOWLEDGMENT: u8 = 0x08;
pub const DIRECTIVE_CODE_PROMPT: u8 = 0x09;
pub const DIRECTIVE_CODE_KEEP_ALIVE: u8 = 0x0C;

/// CCSDS 727.0-B-5 - 5.2.1 General
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectiveCode {
    EndOfFile,
    Finished,
    Acknowledgment,
    Metadata,
    NegativeAcknowledgment,
    Prompt,
    KeepAlive,
    Reserved(u8),
}

impl TryFrom<u8> for DirectiveCode {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.2.1 General
    fn try_from(directive_code: u8) -> Result<Self, Self::Error> {
        match directive_code {
            DIRECTIVE_CODE_END_OF_FILE => Ok(DirectiveCode::EndOfFile),
            DIRECTIVE_CODE_FINISHED => Ok(DirectiveCode::Finished),
            DIRECTIVE_CODE_ACKNOWLEDGMENT => Ok(DirectiveCode::Acknowledgment),
            DIRECTIVE_CODE_METADATA => Ok(DirectiveCode::Metadata),
            DIRECTIVE_CODE_NEGATIVE_ACKNOWLEDGMENT => Ok(DirectiveCode::NegativeAcknowledgment),
            DIRECTIVE_CODE_PROMPT => Ok(DirectiveCode::Prompt),
            DIRECTIVE_CODE_KEEP_ALIVE => Ok(DirectiveCode::KeepAlive),
            0x00..=0x03 | 0x0D..=0xFF => Ok(DirectiveCode::Reserved(directive_code)),
            _ => Err(directive_code),
        }
    }
}

impl From<DirectiveCode> for u8 {
    /// CCSDS 727.0-B-5 - 5.2.1 General
    fn from(directive_code: DirectiveCode) -> u8 {
        match directive_code {
            DirectiveCode::EndOfFile => DIRECTIVE_CODE_END_OF_FILE,
            DirectiveCode::Finished => DIRECTIVE_CODE_FINISHED,
            DirectiveCode::Acknowledgment => DIRECTIVE_CODE_ACKNOWLEDGMENT,
            DirectiveCode::Metadata => DIRECTIVE_CODE_METADATA,
            DirectiveCode::NegativeAcknowledgment => DIRECTIVE_CODE_NEGATIVE_ACKNOWLEDGMENT,
            DirectiveCode::Prompt => DIRECTIVE_CODE_PROMPT,
            DirectiveCode::KeepAlive => DIRECTIVE_CODE_KEEP_ALIVE,
            DirectiveCode::Reserved(directive_code) => directive_code,
        }
    }
}

pub const CONDITION_CODE_NO_ERROR: u8 = 0;
pub const CONDITION_CODE_POSITIVE_ACKNOWLEDGMENT_LIMIT_REACHED: u8 = 1;
pub const CONDITION_CODE_KEEP_ALIVE_LIMIT_REACHED: u8 = 2;
pub const CONDITION_CODE_INVALID_TRANSMISSION_MODE: u8 = 3;
pub const CONDITION_CODE_FILESTORE_REJECTION: u8 = 4;
pub const CONDITION_CODE_FILE_CHECKSUM_FAILURE: u8 = 5;
pub const CONDITION_CODE_FILE_SIZE_ERROR: u8 = 6;
pub const CONDITION_CODE_NAK_LIMIT_REACHED: u8 = 7;
pub const CONDITION_CODE_INACTIVITY_DETECTED: u8 = 8;
pub const CONDITION_CODE_INVALID_FILE_STRUCTURE: u8 = 9;
pub const CONDITION_CODE_CHECK_LIMIT_REACHED: u8 = 10;
pub const CONDITION_CODE_UNSUPPORTED_CHECKSUM_TYPE: u8 = 11;
pub const CONDITION_CODE_SUSPEND_REQUEST_RECEIVED: u8 = 14;
pub const CONDITION_CODE_CANCEL_REQUEST_RECEIVED: u8 = 15;

/// CCSDS 727.0-B-5 - 5.2.1.3 General
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConditionCode {
    NoError,
    PositiveAcknowledgmentLimitReached,
    KeepAliveLimitReached,
    InvalidTransmissionMode,
    FilestoreRejection,
    FileChecksumFailure,
    FileSizeError,
    NakLimitReached,
    InactivityDetected,
    InvalidFileStructure,
    CheckLimitReached,
    UnsupportedChecksumType,
    SuspendRequestReceived,
    CancelRequestReceived,
    Reserved(u8),
}

impl TryFrom<u8> for ConditionCode {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.2.1.3 General
    fn try_from(condition_code: u8) -> Result<Self, Self::Error> {
        match condition_code {
            CONDITION_CODE_NO_ERROR => Ok(ConditionCode::NoError),
            CONDITION_CODE_POSITIVE_ACKNOWLEDGMENT_LIMIT_REACHED => Ok(ConditionCode::PositiveAcknowledgmentLimitReached),
            CONDITION_CODE_KEEP_ALIVE_LIMIT_REACHED => Ok(ConditionCode::KeepAliveLimitReached),
            CONDITION_CODE_INVALID_TRANSMISSION_MODE => Ok(ConditionCode::InvalidTransmissionMode),
            CONDITION_CODE_FILESTORE_REJECTION => Ok(ConditionCode::FilestoreRejection),
            CONDITION_CODE_FILE_CHECKSUM_FAILURE => Ok(ConditionCode::FileChecksumFailure),
            CONDITION_CODE_FILE_SIZE_ERROR => Ok(ConditionCode::FileSizeError),
            CONDITION_CODE_NAK_LIMIT_REACHED => Ok(ConditionCode::NakLimitReached),
            CONDITION_CODE_INACTIVITY_DETECTED => Ok(ConditionCode::InactivityDetected),
            CONDITION_CODE_INVALID_FILE_STRUCTURE => Ok(ConditionCode::InvalidFileStructure),
            CONDITION_CODE_CHECK_LIMIT_REACHED => Ok(ConditionCode::CheckLimitReached),
            CONDITION_CODE_UNSUPPORTED_CHECKSUM_TYPE => Ok(ConditionCode::UnsupportedChecksumType),
            CONDITION_CODE_SUSPEND_REQUEST_RECEIVED => Ok(ConditionCode::SuspendRequestReceived),
            CONDITION_CODE_CANCEL_REQUEST_RECEIVED => Ok(ConditionCode::CancelRequestReceived),
            12..=13 => Ok(ConditionCode::Reserved(condition_code)),
            _ => Err(condition_code),
        }
    }
}

impl From<ConditionCode> for u8 {
    /// CCSDS 727.0-B-5 - 5.2.1.3 General
    fn from(condition_code: ConditionCode) -> u8 {
        match condition_code {
            ConditionCode::NoError => CONDITION_CODE_NO_ERROR,
            ConditionCode::PositiveAcknowledgmentLimitReached => CONDITION_CODE_POSITIVE_ACKNOWLEDGMENT_LIMIT_REACHED,
            ConditionCode::KeepAliveLimitReached => CONDITION_CODE_KEEP_ALIVE_LIMIT_REACHED,
            ConditionCode::InvalidTransmissionMode => CONDITION_CODE_INVALID_TRANSMISSION_MODE,
            ConditionCode::FilestoreRejection => CONDITION_CODE_FILESTORE_REJECTION,
            ConditionCode::FileChecksumFailure => CONDITION_CODE_FILE_CHECKSUM_FAILURE,
            ConditionCode::FileSizeError => CONDITION_CODE_FILE_SIZE_ERROR,
            ConditionCode::NakLimitReached => CONDITION_CODE_NAK_LIMIT_REACHED,
            ConditionCode::InactivityDetected => CONDITION_CODE_INACTIVITY_DETECTED,
            ConditionCode::InvalidFileStructure => CONDITION_CODE_INVALID_FILE_STRUCTURE,
            ConditionCode::CheckLimitReached => CONDITION_CODE_CHECK_LIMIT_REACHED,
            ConditionCode::UnsupportedChecksumType => CONDITION_CODE_UNSUPPORTED_CHECKSUM_TYPE,
            ConditionCode::SuspendRequestReceived => CONDITION_CODE_SUSPEND_REQUEST_RECEIVED,
            ConditionCode::CancelRequestReceived => CONDITION_CODE_CANCEL_REQUEST_RECEIVED,
            ConditionCode::Reserved(condition_code) => condition_code,
        }
    }
}

impl ConditionCode {
    /// CCSDS 727.0-B-5 - 3.2.12 Summary of Parameters
    pub fn is_fault(self) -> bool {
        !matches!(self, ConditionCode::NoError | ConditionCode::SuspendRequestReceived | ConditionCode::CancelRequestReceived | ConditionCode::Reserved(_))
    }
}
