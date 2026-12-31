pub mod store_and_forward_overlay_report;
pub mod store_and_forward_overlay_report_mut;

use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::StoreAndForwardOverlayReportFixedFieldsError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreAndForwardOverlayReportError {
    InvalidLength,
    LengthMismatch,
    StoreAndForwardOverlayReportFixedFieldsError(StoreAndForwardOverlayReportFixedFieldsError),
}

pub const STORE_AND_FORWARD_OVERLAY_REPORT_MINIMUM_LENGTH: usize = 8;
pub const STORE_AND_FORWARD_OVERLAY_REPORT_MAXIMUM_LENGTH: usize = 250;
