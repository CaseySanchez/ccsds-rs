use crate::service::BypassFlag;
use crate::service::CommunicationsOperationProcedureParameters;
use crate::service::ControlCommandFlag;
use crate::service::TransferFrameDataField;

/// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransmitRequestForFrame<'a, Parameters: CommunicationsOperationProcedureParameters> {
    pub global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier,
    pub bypass_flag: BypassFlag,
    pub control_command_flag: ControlCommandFlag,
    pub frame_sequence_number: u8,
    pub transfer_frame_data_field: TransferFrameDataField<'a>,
}

impl<'a, Parameters: CommunicationsOperationProcedureParameters> TransmitRequestForFrame<'a, Parameters> {
    /// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
    pub fn new(global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier, bypass_flag: BypassFlag, control_command_flag: ControlCommandFlag, frame_sequence_number: u8, transfer_frame_data_field: TransferFrameDataField<'a>) -> Self {
        Self {
            global_virtual_channel_identifier,
            bypass_flag,
            control_command_flag,
            frame_sequence_number,
            transfer_frame_data_field,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER;
    use crate::function::test::TestParameters;
    use crate::service::BypassFlag;
    use crate::service::ControlCommand;
    use crate::service::ControlCommandFlag;
    use crate::service::TransferFrameDataField;
    use crate::service::transmit_request_for_frame::TransmitRequestForFrame;

    #[test]
    fn creates_transmit_request_for_frame() {
        let transmit_request_for_frame = TransmitRequestForFrame::<TestParameters>::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, BypassFlag::TypeB, ControlCommandFlag::TypeC, 0, TransferFrameDataField::ControlCommand(ControlCommand::Unlock));

        assert_eq!(transmit_request_for_frame.global_virtual_channel_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER);
        assert_eq!(transmit_request_for_frame.bypass_flag, BypassFlag::TypeB);
        assert_eq!(transmit_request_for_frame.control_command_flag, ControlCommandFlag::TypeC);
        assert_eq!(transmit_request_for_frame.frame_sequence_number, 0);
        assert_eq!(transmit_request_for_frame.transfer_frame_data_field, TransferFrameDataField::ControlCommand(ControlCommand::Unlock));
    }
}
