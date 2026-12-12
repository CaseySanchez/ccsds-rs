pub mod bundle_processing_control_flags;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const BUNDLE_IS_A_FRAGMENT_BIT: u32 = 0;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const APPLICATION_DATA_UNIT_IS_AN_ADMINISTRATIVE_RECORD_BIT: u32 = 1;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const BUNDLE_MUST_NOT_BE_FRAGMENTED_BIT: u32 = 2;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const CUSTODY_TRANSFER_IS_REQUESTED_BIT: u32 = 3;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const DESTINATION_ENDPOINT_IS_A_SINGLETON_BIT: u32 = 4;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const ACKNOWLEDGEMENT_BY_APPLICATION_IS_REQUESTED_BIT: u32 = 5;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const REQUEST_REPORTING_OF_BUNDLE_RECEPTION_BIT: u32 = 14;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const REQUEST_REPORTING_OF_CUSTODY_ACCEPTANCE_BIT: u32 = 15;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const REQUEST_REPORTING_OF_BUNDLE_FORWARDING_BIT: u32 = 16;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const REQUEST_REPORTING_OF_BUNDLE_DELIVERY_BIT: u32 = 17;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const REQUEST_REPORTING_OF_BUNDLE_DELETION_BIT: u32 = 18;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const PRIORITY_SHIFT: u32 = 7;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const PRIORITY_MASK: u64 = 0b11 << PRIORITY_SHIFT;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const PRIORITY_BULK: u8 = 0b00;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const PRIORITY_NORMAL: u8 = 0b01;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const PRIORITY_EXPEDITED: u8 = 0b10;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
pub const PRIORITY_RESERVED: u8 = 0b11;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Bulk,
    Normal,
    Expedited,
    Reserved(u8),
}

impl TryFrom<u8> for Priority {
    type Error = BundleProcessingControlFlagsError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            PRIORITY_BULK => Ok(Priority::Bulk),
            PRIORITY_NORMAL => Ok(Priority::Normal),
            PRIORITY_EXPEDITED => Ok(Priority::Expedited),
            PRIORITY_RESERVED => Ok(Priority::Reserved(value)),
            _ => Err(BundleProcessingControlFlagsError::InvalidPriority),
        }
    }
}

impl From<Priority> for u8 {
    fn from(priority: Priority) -> Self {
        match priority {
            Priority::Bulk => PRIORITY_BULK,
            Priority::Normal => PRIORITY_NORMAL,
            Priority::Expedited => PRIORITY_EXPEDITED,
            Priority::Reserved(value) => value,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BundleProcessingControlFlagsError {
    InvalidPriority,
    AdministrativeRecordRequestsCustodyTransfer,
    AdministrativeRecordRequestsStatusReports,
}
