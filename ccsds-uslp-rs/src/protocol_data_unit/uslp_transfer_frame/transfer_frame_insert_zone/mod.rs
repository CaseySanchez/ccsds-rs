pub mod transfer_frame_insert_zone;
pub mod transfer_frame_insert_zone_mut;

/// CCSDS 732.1-B-3 - 3.2.8 Insert Service Data Unit
pub const TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM: usize = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFrameInsertZoneError {
    InvalidLength,
}
