pub mod transfer_frame_primary_header;
pub mod transfer_frame_data_field;
pub mod frame_error_control_field;
pub mod tc_transfer_frame;
pub mod tc_transfer_frame_mut;

use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FrameErrorControlFieldError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::TransferFrameDataFieldError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::frame_length;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::validate_transfer_frame_primary_header;

/// CCSDS 232.0-B-4 - 4.1.2.7 Frame Length
pub const TC_TRANSFER_FRAME_MAXIMUM_LENGTH: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TcTransferFrameError {
    InvalidLength,
    InvalidFrameLength,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    TransferFrameDataFieldError(TransferFrameDataFieldError),
    FrameErrorControlFieldError(FrameErrorControlFieldError),
}

/// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TcTransferFrameLayout {
    pub(crate) transfer_frame_primary_header_start: usize,
    pub(crate) transfer_frame_primary_header_end: usize,
    pub(crate) transfer_frame_data_field_start: usize,
    pub(crate) transfer_frame_data_field_end: usize,
    pub(crate) frame_error_control_field_start: usize,
    pub(crate) frame_error_control_field_end: usize,
}

/// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
pub(crate) fn validate_tc_transfer_frame(buffer: &[u8], presence_of_frame_error_control_field: bool) -> Result<TcTransferFrameLayout, TcTransferFrameError> {
    let frame_error_control_field_length = if presence_of_frame_error_control_field { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 };

    if buffer.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + frame_error_control_field_length || buffer.len() > TC_TRANSFER_FRAME_MAXIMUM_LENGTH {
        return Err(TcTransferFrameError::InvalidLength);
    }

    let transfer_frame_primary_header_start = 0usize;
    let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

    if let Err(transfer_frame_primary_header_error) = validate_transfer_frame_primary_header(&buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
        return Err(TcTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
    }

    if frame_length(buffer) as usize + 1 != buffer.len() {
        return Err(TcTransferFrameError::InvalidFrameLength);
    }

    let frame_error_control_field_end = buffer.len();
    let frame_error_control_field_start = frame_error_control_field_end - frame_error_control_field_length;
    let transfer_frame_data_field_start = transfer_frame_primary_header_end;
    let transfer_frame_data_field_end = frame_error_control_field_start;

    Ok(TcTransferFrameLayout {
        transfer_frame_primary_header_start,
        transfer_frame_primary_header_end,
        transfer_frame_data_field_start,
        transfer_frame_data_field_end,
        frame_error_control_field_start,
        frame_error_control_field_end,
    })
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;
    use crate::protocol_data_unit::tc_transfer_frame::validate_tc_transfer_frame;

    #[test]
    fn computes_layout() {
        let buffer = [0x00, 0x01, 0x04, 0x07, 0x00, 0xAA, 0x12, 0x34];

        match validate_tc_transfer_frame(&buffer, true) {
            Ok(tc_transfer_frame_layout) => {
                assert_eq!(tc_transfer_frame_layout.transfer_frame_data_field_start, 5);
                assert_eq!(tc_transfer_frame_layout.transfer_frame_data_field_end, 6);
                assert_eq!(tc_transfer_frame_layout.frame_error_control_field_start, 6);
                assert_eq!(tc_transfer_frame_layout.frame_error_control_field_end, 8);
            },
            Err(_) => panic!("invalid tc transfer frame"),
        }
    }

    #[test]
    fn rejects_inconsistent_frame_length() {
        let buffer = [0x00, 0x01, 0x04, 0x06, 0x00, 0xAA, 0x12, 0x34];

        assert_eq!(validate_tc_transfer_frame(&buffer, true), Err(TcTransferFrameError::InvalidFrameLength));
        assert_eq!(validate_tc_transfer_frame(&[0u8; 4], false), Err(TcTransferFrameError::InvalidLength));
        assert_eq!(validate_tc_transfer_frame(&[0u8; 1025], false), Err(TcTransferFrameError::InvalidLength));
    }
}
