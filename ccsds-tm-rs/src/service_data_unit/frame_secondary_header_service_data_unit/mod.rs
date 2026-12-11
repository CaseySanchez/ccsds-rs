pub mod frame_secondary_header_service_data_unit;
pub mod frame_secondary_header_service_data_unit_mut;

use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TransferFrameSecondaryHeaderError;

/// CCSDS 132.0-B-3 - 3.2.4 Frame Secondary Header Service Data Unit (FSH_SDU)
pub const FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MINIMUM_LENGTH: usize = 2;

/// CCSDS 132.0-B-3 - 3.2.4 Frame Secondary Header Service Data Unit (FSH_SDU)
pub const FRAME_SECONDARY_HEADER_SERVICE_DATA_UNIT_MAXIMUM_LENGTH: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameSecondaryHeaderServiceDataUnitError {
    InvalidLength,
    TransferFrameSecondaryHeaderError(TransferFrameSecondaryHeaderError),
}
