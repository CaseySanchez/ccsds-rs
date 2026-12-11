/// CCSDS 232.0-B-4 - 4.1.3.3.2 Unlock
pub const UNLOCK: [u8; 1] = [0b0000_0000];

/// CCSDS 232.0-B-4 - 4.1.3.3.3 Set V(R)
pub const SET_RECEIVER_FRAME_SEQUENCE_NUMBER: [u8; 2] = [0b1000_0010, 0b0000_0000];

/// CCSDS 232.0-B-4 - 4.1.3.3.3 Set V(R)
pub const SET_RECEIVER_FRAME_SEQUENCE_NUMBER_LENGTH: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlCommandError {
    InvalidLength,
    ReservedControlCommand,
}

/// CCSDS 232.0-B-4 - 4.1.3.3 Control Commands
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlCommand {
    Unlock,
    SetReceiverFrameSequenceNumber(u8),
}

impl ControlCommand {
    /// CCSDS 232.0-B-4 - 4.1.3.3 Control Commands
    pub fn decode(buffer: &[u8]) -> Result<Self, ControlCommandError> {
        if buffer == UNLOCK {
            return Ok(ControlCommand::Unlock);
        }

        if buffer.len() == SET_RECEIVER_FRAME_SEQUENCE_NUMBER_LENGTH && buffer.starts_with(&SET_RECEIVER_FRAME_SEQUENCE_NUMBER) {
            return Ok(ControlCommand::SetReceiverFrameSequenceNumber(buffer[2]));
        }

        Err(ControlCommandError::ReservedControlCommand)
    }

    /// CCSDS 232.0-B-4 - 4.1.3.3 Control Commands
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, ControlCommandError> {
        if buffer.len() < self.length() {
            return Err(ControlCommandError::InvalidLength);
        }

        match self {
            ControlCommand::Unlock => {
                buffer[0] = UNLOCK[0];
            },
            ControlCommand::SetReceiverFrameSequenceNumber(receiver_frame_sequence_number) => {
                buffer[0] = SET_RECEIVER_FRAME_SEQUENCE_NUMBER[0];
                buffer[1] = SET_RECEIVER_FRAME_SEQUENCE_NUMBER[1];
                buffer[2] = *receiver_frame_sequence_number;
            },
        }

        Ok(self.length())
    }

    /// CCSDS 232.0-B-4 - 4.1.3.3 Control Commands
    pub fn length(&self) -> usize {
        match self {
            ControlCommand::Unlock => UNLOCK.len(),
            ControlCommand::SetReceiverFrameSequenceNumber(_) => SET_RECEIVER_FRAME_SEQUENCE_NUMBER_LENGTH,
        }
    }
}

impl From<ccsds_cop1_rs::service::ControlCommand> for ControlCommand {
    /// CCSDS 232.0-B-4 - 4.1.3.3 Control Commands
    fn from(control_command: ccsds_cop1_rs::service::ControlCommand) -> Self {
        match control_command {
            ccsds_cop1_rs::service::ControlCommand::Unlock => ControlCommand::Unlock,
            ccsds_cop1_rs::service::ControlCommand::SetReceiverFrameSequenceNumber(receiver_frame_sequence_number) => ControlCommand::SetReceiverFrameSequenceNumber(receiver_frame_sequence_number),
        }
    }
}

impl From<ControlCommand> for ccsds_cop1_rs::service::ControlCommand {
    /// CCSDS 232.0-B-4 - 4.1.3.3 Control Commands
    fn from(control_command: ControlCommand) -> Self {
        match control_command {
            ControlCommand::Unlock => ccsds_cop1_rs::service::ControlCommand::Unlock,
            ControlCommand::SetReceiverFrameSequenceNumber(receiver_frame_sequence_number) => ccsds_cop1_rs::service::ControlCommand::SetReceiverFrameSequenceNumber(receiver_frame_sequence_number),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommand;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommandError;

    #[test]
    fn decodes_control_commands() {
        assert_eq!(ControlCommand::decode(&[0b0000_0000]), Ok(ControlCommand::Unlock));
        assert_eq!(ControlCommand::decode(&[0b1000_0010, 0b0000_0000, 0x2A]), Ok(ControlCommand::SetReceiverFrameSequenceNumber(0x2A)));
    }

    #[test]
    fn rejects_reserved_control_commands() {
        assert_eq!(ControlCommand::decode(&[0b0000_0001]), Err(ControlCommandError::ReservedControlCommand));
        assert_eq!(ControlCommand::decode(&[0b0000_0000, 0b0000_0000]), Err(ControlCommandError::ReservedControlCommand));
        assert_eq!(ControlCommand::decode(&[0b1000_0010, 0b0000_0001, 0x2A]), Err(ControlCommandError::ReservedControlCommand));
        assert_eq!(ControlCommand::decode(&[0b1000_0010, 0b0000_0000]), Err(ControlCommandError::ReservedControlCommand));
        assert_eq!(ControlCommand::decode(&[]), Err(ControlCommandError::ReservedControlCommand));
    }

    #[test]
    fn encodes_control_commands() {
        let mut buffer = [0xFFu8; 3];

        assert_eq!(ControlCommand::Unlock.encode(&mut buffer), Ok(1));
        assert_eq!(buffer[0], 0);
        assert_eq!(ControlCommand::SetReceiverFrameSequenceNumber(7).encode(&mut buffer), Ok(3));
        assert_eq!(buffer, [0b1000_0010, 0b0000_0000, 7]);

        let mut short_buffer = [0u8; 2];

        assert_eq!(ControlCommand::SetReceiverFrameSequenceNumber(7).encode(&mut short_buffer), Err(ControlCommandError::InvalidLength));
    }

    #[test]
    fn converts_communications_operation_procedure_1_control_commands() {
        assert_eq!(ControlCommand::from(ccsds_cop1_rs::service::ControlCommand::Unlock), ControlCommand::Unlock);
        assert_eq!(ControlCommand::from(ccsds_cop1_rs::service::ControlCommand::SetReceiverFrameSequenceNumber(7)), ControlCommand::SetReceiverFrameSequenceNumber(7));
        assert_eq!(ccsds_cop1_rs::service::ControlCommand::from(ControlCommand::Unlock), ccsds_cop1_rs::service::ControlCommand::Unlock);
        assert_eq!(ccsds_cop1_rs::service::ControlCommand::from(ControlCommand::SetReceiverFrameSequenceNumber(7)), ccsds_cop1_rs::service::ControlCommand::SetReceiverFrameSequenceNumber(7));
    }
}
