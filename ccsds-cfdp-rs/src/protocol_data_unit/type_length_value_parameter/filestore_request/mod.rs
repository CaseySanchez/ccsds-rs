pub mod filestore_request;
pub mod filestore_request_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilestoreRequestError {
    InvalidLength,
    InvalidActionCode,
    InvalidSpare,
    LengthMismatch,
}

pub const FILESTORE_REQUEST_MINIMUM_LENGTH: usize = 2;
pub const FILESTORE_REQUEST_MAXIMUM_LENGTH: usize = 255;

pub const ACTION_CODE_CREATE_FILE: u8 = 0;
pub const ACTION_CODE_DELETE_FILE: u8 = 1;
pub const ACTION_CODE_RENAME_FILE: u8 = 2;
pub const ACTION_CODE_APPEND_FILE: u8 = 3;
pub const ACTION_CODE_REPLACE_FILE: u8 = 4;
pub const ACTION_CODE_CREATE_DIRECTORY: u8 = 5;
pub const ACTION_CODE_REMOVE_DIRECTORY: u8 = 6;
pub const ACTION_CODE_DENY_FILE: u8 = 7;
pub const ACTION_CODE_DENY_DIRECTORY: u8 = 8;

/// CCSDS 727.0-B-5 - 5.4.1.3 Filestore Request TLV
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionCode {
    CreateFile,
    DeleteFile,
    RenameFile,
    AppendFile,
    ReplaceFile,
    CreateDirectory,
    RemoveDirectory,
    DenyFile,
    DenyDirectory,
}

impl TryFrom<u8> for ActionCode {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.4.1.3 Filestore Request TLV
    fn try_from(action_code: u8) -> Result<Self, Self::Error> {
        match action_code {
            ACTION_CODE_CREATE_FILE => Ok(ActionCode::CreateFile),
            ACTION_CODE_DELETE_FILE => Ok(ActionCode::DeleteFile),
            ACTION_CODE_RENAME_FILE => Ok(ActionCode::RenameFile),
            ACTION_CODE_APPEND_FILE => Ok(ActionCode::AppendFile),
            ACTION_CODE_REPLACE_FILE => Ok(ActionCode::ReplaceFile),
            ACTION_CODE_CREATE_DIRECTORY => Ok(ActionCode::CreateDirectory),
            ACTION_CODE_REMOVE_DIRECTORY => Ok(ActionCode::RemoveDirectory),
            ACTION_CODE_DENY_FILE => Ok(ActionCode::DenyFile),
            ACTION_CODE_DENY_DIRECTORY => Ok(ActionCode::DenyDirectory),
            _ => Err(action_code),
        }
    }
}

impl From<ActionCode> for u8 {
    /// CCSDS 727.0-B-5 - 5.4.1.3 Filestore Request TLV
    fn from(action_code: ActionCode) -> u8 {
        match action_code {
            ActionCode::CreateFile => ACTION_CODE_CREATE_FILE,
            ActionCode::DeleteFile => ACTION_CODE_DELETE_FILE,
            ActionCode::RenameFile => ACTION_CODE_RENAME_FILE,
            ActionCode::AppendFile => ACTION_CODE_APPEND_FILE,
            ActionCode::ReplaceFile => ACTION_CODE_REPLACE_FILE,
            ActionCode::CreateDirectory => ACTION_CODE_CREATE_DIRECTORY,
            ActionCode::RemoveDirectory => ACTION_CODE_REMOVE_DIRECTORY,
            ActionCode::DenyFile => ACTION_CODE_DENY_FILE,
            ActionCode::DenyDirectory => ACTION_CODE_DENY_DIRECTORY,
        }
    }
}

impl ActionCode {
    /// CCSDS 727.0-B-5 - 5.4.1.3 Filestore Request TLV
    pub fn second_file_name_present(self) -> bool {
        matches!(self, ActionCode::RenameFile | ActionCode::AppendFile | ActionCode::ReplaceFile)
    }
}
