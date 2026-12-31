pub mod finished;
pub mod finished_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinishedError {
    InvalidLength,
    InvalidSpare,
    InvalidFaultLocation,
}

pub const FINISHED_MINIMUM_LENGTH: usize = 1;

pub const DELIVERY_CODE_DATA_COMPLETE: u8 = 0;
pub const DELIVERY_CODE_DATA_INCOMPLETE: u8 = 1;

/// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryCode {
    DataComplete,
    DataIncomplete,
}

impl TryFrom<u8> for DeliveryCode {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    fn try_from(delivery_code: u8) -> Result<Self, Self::Error> {
        match delivery_code {
            DELIVERY_CODE_DATA_COMPLETE => Ok(DeliveryCode::DataComplete),
            DELIVERY_CODE_DATA_INCOMPLETE => Ok(DeliveryCode::DataIncomplete),
            _ => Err(delivery_code),
        }
    }
}

impl From<DeliveryCode> for u8 {
    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    fn from(delivery_code: DeliveryCode) -> u8 {
        match delivery_code {
            DeliveryCode::DataComplete => DELIVERY_CODE_DATA_COMPLETE,
            DeliveryCode::DataIncomplete => DELIVERY_CODE_DATA_INCOMPLETE,
        }
    }
}

pub const FILE_STATUS_DISCARDED_DELIBERATELY: u8 = 0;
pub const FILE_STATUS_DISCARDED_DUE_TO_FILESTORE_REJECTION: u8 = 1;
pub const FILE_STATUS_RETAINED_IN_FILESTORE_SUCCESSFULLY: u8 = 2;
pub const FILE_STATUS_UNREPORTED: u8 = 3;

/// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatus {
    DiscardedDeliberately,
    DiscardedDueToFilestoreRejection,
    RetainedInFilestoreSuccessfully,
    Unreported,
}

impl TryFrom<u8> for FileStatus {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    fn try_from(file_status: u8) -> Result<Self, Self::Error> {
        match file_status {
            FILE_STATUS_DISCARDED_DELIBERATELY => Ok(FileStatus::DiscardedDeliberately),
            FILE_STATUS_DISCARDED_DUE_TO_FILESTORE_REJECTION => Ok(FileStatus::DiscardedDueToFilestoreRejection),
            FILE_STATUS_RETAINED_IN_FILESTORE_SUCCESSFULLY => Ok(FileStatus::RetainedInFilestoreSuccessfully),
            FILE_STATUS_UNREPORTED => Ok(FileStatus::Unreported),
            _ => Err(file_status),
        }
    }
}

impl From<FileStatus> for u8 {
    /// CCSDS 727.0-B-5 - 5.2.3 Finished PDU
    fn from(file_status: FileStatus) -> u8 {
        match file_status {
            FileStatus::DiscardedDeliberately => FILE_STATUS_DISCARDED_DELIBERATELY,
            FileStatus::DiscardedDueToFilestoreRejection => FILE_STATUS_DISCARDED_DUE_TO_FILESTORE_REJECTION,
            FileStatus::RetainedInFilestoreSuccessfully => FILE_STATUS_RETAINED_IN_FILESTORE_SUCCESSFULLY,
            FileStatus::Unreported => FILE_STATUS_UNREPORTED,
        }
    }
}
