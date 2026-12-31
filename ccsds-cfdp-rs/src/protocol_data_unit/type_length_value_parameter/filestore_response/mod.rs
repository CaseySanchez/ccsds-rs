pub mod filestore_response;
pub mod filestore_response_mut;

use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilestoreResponseError {
    InvalidLength,
    InvalidActionCode,
    InvalidStatusCode,
    LengthMismatch,
}

pub const FILESTORE_RESPONSE_MINIMUM_LENGTH: usize = 3;
pub const FILESTORE_RESPONSE_MAXIMUM_LENGTH: usize = 255;

/// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusCode {
    Successful,
    CreateNotAllowed,
    FileDoesNotExist,
    DeleteNotAllowed,
    OldFileNameDoesNotExist,
    NewFileNameAlreadyExists,
    RenameNotAllowed,
    FileName1DoesNotExist,
    FileName2DoesNotExist,
    AppendNotAllowed,
    ReplaceNotAllowed,
    DirectoryCannotBeCreated,
    DirectoryDoesNotExist,
    NotPerformed,
}

pub const STATUS_CODE_SUCCESSFUL: u8 = 0b0000;
pub const STATUS_CODE_NOT_PERFORMED: u8 = 0b1111;

impl StatusCode {
    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn decode(action_code: ActionCode, status_code: u8) -> Result<Self, u8> {
        match (action_code, status_code) {
            (_, STATUS_CODE_SUCCESSFUL) => Ok(StatusCode::Successful),
            (_, STATUS_CODE_NOT_PERFORMED) => Ok(StatusCode::NotPerformed),
            (ActionCode::CreateFile, 1) => Ok(StatusCode::CreateNotAllowed),
            (ActionCode::DeleteFile, 1) => Ok(StatusCode::FileDoesNotExist),
            (ActionCode::DeleteFile, 2) => Ok(StatusCode::DeleteNotAllowed),
            (ActionCode::RenameFile, 1) => Ok(StatusCode::OldFileNameDoesNotExist),
            (ActionCode::RenameFile, 2) => Ok(StatusCode::NewFileNameAlreadyExists),
            (ActionCode::RenameFile, 3) => Ok(StatusCode::RenameNotAllowed),
            (ActionCode::AppendFile, 1) => Ok(StatusCode::FileName1DoesNotExist),
            (ActionCode::AppendFile, 2) => Ok(StatusCode::FileName2DoesNotExist),
            (ActionCode::AppendFile, 3) => Ok(StatusCode::AppendNotAllowed),
            (ActionCode::ReplaceFile, 1) => Ok(StatusCode::FileName1DoesNotExist),
            (ActionCode::ReplaceFile, 2) => Ok(StatusCode::FileName2DoesNotExist),
            (ActionCode::ReplaceFile, 3) => Ok(StatusCode::ReplaceNotAllowed),
            (ActionCode::CreateDirectory, 1) => Ok(StatusCode::DirectoryCannotBeCreated),
            (ActionCode::RemoveDirectory, 1) => Ok(StatusCode::DirectoryDoesNotExist),
            (ActionCode::RemoveDirectory, 2) => Ok(StatusCode::DeleteNotAllowed),
            (ActionCode::DenyFile, 2) => Ok(StatusCode::DeleteNotAllowed),
            (ActionCode::DenyDirectory, 2) => Ok(StatusCode::DeleteNotAllowed),
            _ => Err(status_code),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.2.2 Filestore Response TLV
    pub fn encode(self, action_code: ActionCode) -> Option<u8> {
        match (action_code, self) {
            (_, StatusCode::Successful) => Some(STATUS_CODE_SUCCESSFUL),
            (_, StatusCode::NotPerformed) => Some(STATUS_CODE_NOT_PERFORMED),
            (ActionCode::CreateFile, StatusCode::CreateNotAllowed) => Some(1),
            (ActionCode::DeleteFile, StatusCode::FileDoesNotExist) => Some(1),
            (ActionCode::DeleteFile, StatusCode::DeleteNotAllowed) => Some(2),
            (ActionCode::RenameFile, StatusCode::OldFileNameDoesNotExist) => Some(1),
            (ActionCode::RenameFile, StatusCode::NewFileNameAlreadyExists) => Some(2),
            (ActionCode::RenameFile, StatusCode::RenameNotAllowed) => Some(3),
            (ActionCode::AppendFile, StatusCode::FileName1DoesNotExist) => Some(1),
            (ActionCode::AppendFile, StatusCode::FileName2DoesNotExist) => Some(2),
            (ActionCode::AppendFile, StatusCode::AppendNotAllowed) => Some(3),
            (ActionCode::ReplaceFile, StatusCode::FileName1DoesNotExist) => Some(1),
            (ActionCode::ReplaceFile, StatusCode::FileName2DoesNotExist) => Some(2),
            (ActionCode::ReplaceFile, StatusCode::ReplaceNotAllowed) => Some(3),
            (ActionCode::CreateDirectory, StatusCode::DirectoryCannotBeCreated) => Some(1),
            (ActionCode::RemoveDirectory, StatusCode::DirectoryDoesNotExist) => Some(1),
            (ActionCode::RemoveDirectory, StatusCode::DeleteNotAllowed) => Some(2),
            (ActionCode::DenyFile, StatusCode::DeleteNotAllowed) => Some(2),
            (ActionCode::DenyDirectory, StatusCode::DeleteNotAllowed) => Some(2),
            _ => None,
        }
    }
}
