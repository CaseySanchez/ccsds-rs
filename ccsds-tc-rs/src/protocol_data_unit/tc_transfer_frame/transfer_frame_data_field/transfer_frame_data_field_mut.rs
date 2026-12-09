use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::TRANSFER_FRAME_DATA_FIELD_MAXIMUM_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommand;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::frame_data_unit_mut::FrameDataUnitMut;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;

pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::TransferFrameDataFieldError;

/// CCSDS 232.0-B-4 - 4.1.3 Transfer Frame Data Field
pub struct TransferFrameDataFieldMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> TransferFrameDataFieldMut<'a> {
    /// CCSDS 232.0-B-4 - 4.1.3.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TransferFrameDataFieldError> {
        if buffer.len() > TRANSFER_FRAME_DATA_FIELD_MAXIMUM_LENGTH {
            return Err(TransferFrameDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 232.0-B-4 - 4.1.3 Transfer Frame Data Field
    pub fn transfer_frame_data_field(&self) -> TransferFrameDataField<'_> {
        TransferFrameDataField { buffer: self.buffer }
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
    pub fn frame_data_unit_mut(&mut self, presence_of_segment_header: bool) -> Result<FrameDataUnitMut<'_>, TransferFrameDataFieldError> {
        match FrameDataUnitMut::new(self.buffer, presence_of_segment_header) {
            Ok(frame_data_unit) => Ok(frame_data_unit),
            Err(frame_data_unit_error) => Err(TransferFrameDataFieldError::FrameDataUnitError(frame_data_unit_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.3.3 Control Commands
    pub fn set_control_command(&mut self, control_command: ControlCommand) -> Result<(), TransferFrameDataFieldError> {
        if self.buffer.len() != control_command.length() {
            return Err(TransferFrameDataFieldError::InvalidLength);
        }

        match control_command.encode(self.buffer) {
            Ok(_) => Ok(()),
            Err(control_command_error) => Err(TransferFrameDataFieldError::ControlCommandError(control_command_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommand;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_mut::TransferFrameDataFieldError;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_mut::TransferFrameDataFieldMut;

    #[test]
    fn writes_control_command() {
        let mut buffer = [0xFFu8; 3];

        let mut transfer_frame_data_field = match TransferFrameDataFieldMut::new(&mut buffer) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => panic!("invalid transfer frame data field"),
        };

        assert_eq!(transfer_frame_data_field.set_control_command(ControlCommand::Unlock), Err(TransferFrameDataFieldError::InvalidLength));
        assert_eq!(transfer_frame_data_field.set_control_command(ControlCommand::SetReceiverFrameSequenceNumber(9)), Ok(()));
        assert_eq!(transfer_frame_data_field.transfer_frame_data_field().control_command(), Ok(ControlCommand::SetReceiverFrameSequenceNumber(9)));
    }

    #[test]
    fn writes_frame_data_unit() {
        let mut buffer = [0u8; 2];

        let mut transfer_frame_data_field = match TransferFrameDataFieldMut::new(&mut buffer) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => panic!("invalid transfer frame data field"),
        };

        match transfer_frame_data_field.frame_data_unit_mut(false) {
            Ok(frame_data_unit) => frame_data_unit.user_data.copy_from_slice(&[1, 2]),
            Err(_) => panic!("invalid frame data unit"),
        }

        assert_eq!(buffer, [1, 2]);
    }
}
