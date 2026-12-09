use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field::FrameErrorControlField;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::protocol_data_unit::tc_transfer_frame::validate_tc_transfer_frame;

pub use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;

/// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
pub struct TcTransferFrame<'a> {
    pub buffer: &'a [u8],
    pub transfer_frame_primary_header: TransferFramePrimaryHeader<'a>,
    pub transfer_frame_data_field: TransferFrameDataField<'a>,
    pub frame_error_control_field: Option<FrameErrorControlField<'a>>,
}

impl<'a> TcTransferFrame<'a> {
    /// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
    pub fn new(buffer: &'a [u8], presence_of_frame_error_control_field: bool) -> Result<Self, TcTransferFrameError> {
        let tc_transfer_frame_layout = match validate_tc_transfer_frame(buffer, presence_of_frame_error_control_field) {
            Ok(tc_transfer_frame_layout) => tc_transfer_frame_layout,
            Err(tc_transfer_frame_error) => return Err(tc_transfer_frame_error),
        };

        let transfer_frame_primary_header_start = tc_transfer_frame_layout.transfer_frame_primary_header_start;
        let transfer_frame_primary_header_end = tc_transfer_frame_layout.transfer_frame_primary_header_end;
        let transfer_frame_data_field_start = tc_transfer_frame_layout.transfer_frame_data_field_start;
        let transfer_frame_data_field_end = tc_transfer_frame_layout.transfer_frame_data_field_end;
        let frame_error_control_field_start = tc_transfer_frame_layout.frame_error_control_field_start;
        let frame_error_control_field_end = tc_transfer_frame_layout.frame_error_control_field_end;

        let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(TcTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        let transfer_frame_data_field = match TransferFrameDataField::new(&buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(transfer_frame_data_field_error) => return Err(TcTransferFrameError::TransferFrameDataFieldError(transfer_frame_data_field_error)),
        };

        let frame_error_control_field = if presence_of_frame_error_control_field {
            match FrameErrorControlField::new(&buffer[frame_error_control_field_start..frame_error_control_field_end]) {
                Ok(frame_error_control_field) => Some(frame_error_control_field),
                Err(frame_error_control_field_error) => return Err(TcTransferFrameError::FrameErrorControlFieldError(frame_error_control_field_error)),
            }
        } else {
            None
        };

        Ok(Self { buffer, transfer_frame_primary_header, transfer_frame_data_field, frame_error_control_field })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrameError;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

    #[test]
    fn views_fields() {
        let buffer = [0x00, 0x01, 0x04, 0x07, 0x03, 0xAA, 0x12, 0x34];

        let tc_transfer_frame = match TcTransferFrame::new(&buffer, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(_) => panic!("invalid tc transfer frame"),
        };

        assert_eq!(tc_transfer_frame.transfer_frame_primary_header.spacecraft_identifier(), 1);
        assert_eq!(tc_transfer_frame.transfer_frame_primary_header.virtual_channel_identifier(), 1);
        assert_eq!(tc_transfer_frame.transfer_frame_primary_header.frame_sequence_number(), 3);
        assert_eq!(tc_transfer_frame.transfer_frame_data_field.buffer, &[0xAA]);

        match tc_transfer_frame.frame_error_control_field {
            Some(frame_error_control_field) => assert_eq!(frame_error_control_field.frame_error_control_field(), 0x1234),
            None => panic!("missing frame error control field"),
        }
    }

    #[test]
    fn views_fields_without_frame_error_control_field() {
        let buffer = [0x00, 0x01, 0x04, 0x05, 0x03, 0xAA];

        match TcTransferFrame::new(&buffer, false) {
            Ok(tc_transfer_frame) => {
                assert_eq!(tc_transfer_frame.transfer_frame_data_field.buffer, &[0xAA]);
                assert!(tc_transfer_frame.frame_error_control_field.is_none());
            },
            Err(_) => panic!("invalid tc transfer frame"),
        }
    }

    #[test]
    fn rejects_invalid_header() {
        let buffer = [0x40, 0x01, 0x04, 0x05, 0x03, 0xAA];

        assert!(matches!(TcTransferFrame::new(&buffer, false), Err(TcTransferFrameError::TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber))));
    }
}
