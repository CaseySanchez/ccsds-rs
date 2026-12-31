pub mod store_and_forward_overlay_report_fixed_fields;
pub mod store_and_forward_overlay_report_fixed_fields_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreAndForwardOverlayReportFixedFieldsError {
    InvalidLength,
    InvalidReportCode,
}

pub const STORE_AND_FORWARD_OVERLAY_REPORT_FIXED_FIELDS_LENGTH: usize = 4;

pub const REPORT_CODE_FINAL_FILE_DELIVERY_TRANSACTION_COMPLETED: u8 = 1;
pub const REPORT_CODE_RELAY_TRANSACTION_FAILED: u8 = 2;
pub const REPORT_CODE_ROUTING_FAILED: u8 = 3;
pub const REPORT_CODE_RELAY_TRANSACTION_SUCCEEDED: u8 = 4;
pub const REPORT_CODE_FINAL_FILE_DELIVERY_TRANSACTION_FAILED: u8 = 5;
pub const REPORT_CODE_MAXIMUM_NUMBER_OF_WAYPOINTS_EXCEEDED: u8 = 6;
pub const REPORT_CODE_INVALID_INTERMEDIATE_DESTINATION_FILE_NAME: u8 = 7;

/// CCSDS 727.0-B-5 - B2.6.2 SFO Report
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportCode {
    FinalFileDeliveryTransactionCompleted,
    RelayTransactionFailed,
    RoutingFailed,
    RelayTransactionSucceeded,
    FinalFileDeliveryTransactionFailed,
    MaximumNumberOfWaypointsExceeded,
    InvalidIntermediateDestinationFileName,
}

impl TryFrom<u8> for ReportCode {
    type Error = u8;

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    fn try_from(report_code: u8) -> Result<Self, Self::Error> {
        match report_code {
            REPORT_CODE_FINAL_FILE_DELIVERY_TRANSACTION_COMPLETED => Ok(ReportCode::FinalFileDeliveryTransactionCompleted),
            REPORT_CODE_RELAY_TRANSACTION_FAILED => Ok(ReportCode::RelayTransactionFailed),
            REPORT_CODE_ROUTING_FAILED => Ok(ReportCode::RoutingFailed),
            REPORT_CODE_RELAY_TRANSACTION_SUCCEEDED => Ok(ReportCode::RelayTransactionSucceeded),
            REPORT_CODE_FINAL_FILE_DELIVERY_TRANSACTION_FAILED => Ok(ReportCode::FinalFileDeliveryTransactionFailed),
            REPORT_CODE_MAXIMUM_NUMBER_OF_WAYPOINTS_EXCEEDED => Ok(ReportCode::MaximumNumberOfWaypointsExceeded),
            REPORT_CODE_INVALID_INTERMEDIATE_DESTINATION_FILE_NAME => Ok(ReportCode::InvalidIntermediateDestinationFileName),
            _ => Err(report_code),
        }
    }
}

impl From<ReportCode> for u8 {
    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    fn from(report_code: ReportCode) -> u8 {
        match report_code {
            ReportCode::FinalFileDeliveryTransactionCompleted => REPORT_CODE_FINAL_FILE_DELIVERY_TRANSACTION_COMPLETED,
            ReportCode::RelayTransactionFailed => REPORT_CODE_RELAY_TRANSACTION_FAILED,
            ReportCode::RoutingFailed => REPORT_CODE_ROUTING_FAILED,
            ReportCode::RelayTransactionSucceeded => REPORT_CODE_RELAY_TRANSACTION_SUCCEEDED,
            ReportCode::FinalFileDeliveryTransactionFailed => REPORT_CODE_FINAL_FILE_DELIVERY_TRANSACTION_FAILED,
            ReportCode::MaximumNumberOfWaypointsExceeded => REPORT_CODE_MAXIMUM_NUMBER_OF_WAYPOINTS_EXCEEDED,
            ReportCode::InvalidIntermediateDestinationFileName => REPORT_CODE_INVALID_INTERMEDIATE_DESTINATION_FILE_NAME,
        }
    }
}

pub const REPORT_DIRECTION_TOWARD_SOURCE: u8 = 0;
pub const REPORT_DIRECTION_TOWARD_DESTINATION: u8 = 1;

/// CCSDS 727.0-B-5 - B2.6.2 SFO Report
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportDirection {
    TowardSource,
    TowardDestination,
}

impl TryFrom<u8> for ReportDirection {
    type Error = u8;

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    fn try_from(report_direction: u8) -> Result<Self, Self::Error> {
        match report_direction {
            REPORT_DIRECTION_TOWARD_SOURCE => Ok(ReportDirection::TowardSource),
            REPORT_DIRECTION_TOWARD_DESTINATION => Ok(ReportDirection::TowardDestination),
            _ => Err(report_direction),
        }
    }
}

impl From<ReportDirection> for u8 {
    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    fn from(report_direction: ReportDirection) -> u8 {
        match report_direction {
            ReportDirection::TowardSource => REPORT_DIRECTION_TOWARD_SOURCE,
            ReportDirection::TowardDestination => REPORT_DIRECTION_TOWARD_DESTINATION,
        }
    }
}
