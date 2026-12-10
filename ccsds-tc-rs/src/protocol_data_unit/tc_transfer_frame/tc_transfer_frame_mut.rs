use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_mut::TransferFrameDataFieldMut;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
use crate::protocol_data_unit::tc_transfer_frame::TC_TRANSFER_FRAME_MAXIMUM_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

pub use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;

/// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
pub struct TcTransferFrameMut<'a> {
    pub transfer_frame_primary_header: TransferFramePrimaryHeaderMut<'a>,
    pub transfer_frame_data_field: TransferFrameDataFieldMut<'a>,
    pub frame_error_control_field: Option<FrameErrorControlFieldMut<'a>>,
}

impl<'a> TcTransferFrameMut<'a> {
    /// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
    pub fn new(buffer: &'a mut [u8], presence_of_frame_error_control_field: bool) -> Result<Self, TcTransferFrameError> {
        let frame_error_control_field_length = if presence_of_frame_error_control_field { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 };

        if buffer.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + frame_error_control_field_length || buffer.len() > TC_TRANSFER_FRAME_MAXIMUM_LENGTH {
            return Err(TcTransferFrameError::InvalidLength);
        }

        let transfer_frame_data_field_length = buffer.len() - TRANSFER_FRAME_PRIMARY_HEADER_LENGTH - frame_error_control_field_length;

        let (transfer_frame_primary_header, remainder) = match buffer.split_at_mut_checked(TRANSFER_FRAME_PRIMARY_HEADER_LENGTH) {
            Some(buffers) => buffers,
            None => return Err(TcTransferFrameError::InvalidLength),
        };

        let (transfer_frame_data_field, frame_error_control_field) = match remainder.split_at_mut_checked(transfer_frame_data_field_length) {
            Some(buffers) => buffers,
            None => return Err(TcTransferFrameError::InvalidLength),
        };

        let transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(transfer_frame_primary_header) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(TcTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        let transfer_frame_data_field = match TransferFrameDataFieldMut::new(transfer_frame_data_field) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(transfer_frame_data_field_error) => return Err(TcTransferFrameError::TransferFrameDataFieldError(transfer_frame_data_field_error)),
        };

        let frame_error_control_field = if presence_of_frame_error_control_field {
            match FrameErrorControlFieldMut::new(frame_error_control_field) {
                Ok(frame_error_control_field) => Some(frame_error_control_field),
                Err(frame_error_control_field_error) => return Err(TcTransferFrameError::FrameErrorControlFieldError(frame_error_control_field_error)),
            }
        } else {
            None
        };

        Ok(Self { transfer_frame_primary_header, transfer_frame_data_field, frame_error_control_field })
    }

    /// CCSDS 232.0-B-4 - 4.1.1 TC Transfer Frame
    pub fn validate(&self) -> Result<(), TcTransferFrameError> {
        if let Err(transfer_frame_primary_header_error) = self.transfer_frame_primary_header.validate() {
            return Err(TcTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
        }

        let frame_error_control_field_length = match &self.frame_error_control_field {
            Some(frame_error_control_field) => frame_error_control_field.buffer.len(),
            None => 0,
        };

        if usize::from(self.transfer_frame_primary_header.frame_length()) + 1 != self.transfer_frame_primary_header.buffer.len() + self.transfer_frame_data_field.buffer.len() + frame_error_control_field_length {
            return Err(TcTransferFrameError::InvalidFrameLength);
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame_mut::TcTransferFrameError;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame_mut::TcTransferFrameMut;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommand;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;

    #[test]
    fn writes_fields() {
        let mut buffer = [0x00, 0x00, 0x00, 0x05, 0x00, 0x00];

        let mut tc_transfer_frame = match TcTransferFrameMut::new(&mut buffer, false) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(_) => panic!("invalid tc transfer frame"),
        };

        tc_transfer_frame.transfer_frame_primary_header.set_transfer_frame_type(TransferFrameType::TypeBC);

        assert_eq!(tc_transfer_frame.transfer_frame_primary_header.set_spacecraft_identifier(1), Ok(()));
        assert_eq!(tc_transfer_frame.transfer_frame_data_field.set_control_command(ControlCommand::Unlock), Ok(()));
        assert_eq!(tc_transfer_frame.transfer_frame_primary_header.transfer_frame_type(), Ok(TransferFrameType::TypeBC));
        assert_eq!(tc_transfer_frame.validate(), Ok(()));
        assert_eq!(buffer, [0x30, 0x01, 0x00, 0x05, 0x00, 0x00]);
    }

    #[test]
    fn writes_frame_error_control_field() {
        let mut buffer = [0x00, 0x00, 0x00, 0x06, 0x00, 0x00, 0x00];

        let mut tc_transfer_frame = match TcTransferFrameMut::new(&mut buffer, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(_) => panic!("invalid tc transfer frame"),
        };

        match &mut tc_transfer_frame.frame_error_control_field {
            Some(frame_error_control_field) => frame_error_control_field.set_frame_error_control_field(0xBEEF),
            None => panic!("missing frame error control field"),
        }

        assert_eq!(buffer, [0x00, 0x00, 0x00, 0x06, 0x00, 0xBE, 0xEF]);
    }

    #[test]
    fn rejects_inconsistent_frame_length() {
        let mut buffer = [0x00, 0x00, 0x00, 0x09, 0x00, 0x00];

        match TcTransferFrameMut::new(&mut buffer, false) {
            Ok(tc_transfer_frame) => assert_eq!(tc_transfer_frame.validate(), Err(TcTransferFrameError::InvalidFrameLength)),
            Err(_) => panic!("invalid tc transfer frame length"),
        }
    }
}
