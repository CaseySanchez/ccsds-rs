use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::TRANSFER_FRAME_DATA_FIELD_MAXIMUM_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommand;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::frame_data_unit::FrameDataUnit;

pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::TransferFrameDataFieldError;

/// CCSDS 232.0-B-4 - 4.1.3 Transfer Frame Data Field
pub struct TransferFrameDataField<'a> {
    buffer: &'a [u8],
}

impl<'a> TransferFrameDataField<'a> {
    /// CCSDS 232.0-B-4 - 4.1.3.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, TransferFrameDataFieldError> {
        if buffer.len() > TRANSFER_FRAME_DATA_FIELD_MAXIMUM_LENGTH {
            return Err(TransferFrameDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 232.0-B-4 - 4.1.3 Transfer Frame Data Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
    pub fn frame_data_unit(&self, presence_of_segment_header: bool) -> Result<FrameDataUnit<'a>, TransferFrameDataFieldError> {
        match FrameDataUnit::new(self.buffer, presence_of_segment_header) {
            Ok(frame_data_unit) => Ok(frame_data_unit),
            Err(_) => Err(TransferFrameDataFieldError::InvalidLength),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.3.3 Control Commands
    pub fn control_command(&self) -> Result<ControlCommand, TransferFrameDataFieldError> {
        match ControlCommand::decode(self.buffer) {
            Ok(control_command) => Ok(control_command),
            Err(control_command_error) => Err(TransferFrameDataFieldError::ControlCommandError(control_command_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
    pub fn into_frame_data_unit(self, presence_of_segment_header: bool) -> Result<FrameDataUnit<'a>, TransferFrameDataFieldError> {
        match FrameDataUnit::new(self.buffer, presence_of_segment_header) {
            Ok(frame_data_unit) => Ok(frame_data_unit),
            Err(_) => Err(TransferFrameDataFieldError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommand;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommandError;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataFieldError;

    #[test]
    fn views_frame_data_unit_and_control_command() {
        let buffer = [0b1000_0010, 0b0000_0000, 0x10];

        let transfer_frame_data_field = match TransferFrameDataField::new(&buffer) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => panic!("invalid transfer frame data field"),
        };

        assert_eq!(transfer_frame_data_field.control_command(), Ok(ControlCommand::SetReceiverFrameSequenceNumber(0x10)));

        match transfer_frame_data_field.frame_data_unit(true) {
            Ok(frame_data_unit) => assert_eq!(frame_data_unit.user_data(), &[0b0000_0000, 0x10]),
            Err(_) => panic!("invalid frame data unit"),
        }
    }

    #[test]
    fn rejects_invalid_contents() {
        let buffer = [0u8; 1020];

        assert!(matches!(TransferFrameDataField::new(&buffer), Err(TransferFrameDataFieldError::InvalidLength)));

        let buffer = [0x01];

        match TransferFrameDataField::new(&buffer) {
            Ok(transfer_frame_data_field) => assert_eq!(transfer_frame_data_field.control_command(), Err(TransferFrameDataFieldError::ControlCommandError(ControlCommandError::ReservedControlCommand))),
            Err(_) => panic!("invalid transfer frame data field"),
        }
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 2];

        let octets = match TransferFrameDataField::new(&buffer) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field.buffer(),
            Err(transfer_frame_data_field_error) => panic!("invalid transfer frame data field: {:?}", transfer_frame_data_field_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_subfields_outlive_transfer_frame_data_field() {
        let buffer = [0b1000_0010, 0b0000_0000, 0x10];

        let frame_data_unit = match TransferFrameDataField::new(&buffer) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field.into_frame_data_unit(true),
            Err(transfer_frame_data_field_error) => panic!("invalid transfer frame data field: {:?}", transfer_frame_data_field_error),
        };

        match frame_data_unit {
            Ok(frame_data_unit) => assert_eq!(frame_data_unit.buffer(), &[0b1000_0010, 0b0000_0000, 0x10]),
            Err(transfer_frame_data_field_error) => panic!("invalid frame data unit: {:?}", transfer_frame_data_field_error),
        }

        let buffer = [0u8; 0];

        let frame_data_unit = match TransferFrameDataField::new(&buffer) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field.into_frame_data_unit(true),
            Err(transfer_frame_data_field_error) => panic!("invalid transfer frame data field: {:?}", transfer_frame_data_field_error),
        };

        assert!(matches!(frame_data_unit, Err(TransferFrameDataFieldError::InvalidLength)));
    }
}
