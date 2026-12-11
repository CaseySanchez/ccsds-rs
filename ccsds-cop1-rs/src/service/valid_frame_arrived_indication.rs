use crate::service::BypassFlag;
use crate::service::CommunicationsOperationProcedureParameters;
use crate::service::ControlCommandFlag;
use crate::service::TransferFrameDataField;

/// CCSDS 232.1-B-2 - 3.3.3 FARM-1 Interface to Lower Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValidFrameArrivedIndication<'a, Parameters: CommunicationsOperationProcedureParameters> {
    pub global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier,
    pub bypass_flag: BypassFlag,
    pub control_command_flag: ControlCommandFlag,
    pub frame_sequence_number: u8,
    pub transfer_frame_data_field: TransferFrameDataField<'a>,
}

impl<'a, Parameters: CommunicationsOperationProcedureParameters> ValidFrameArrivedIndication<'a, Parameters> {
    /// CCSDS 232.1-B-2 - 3.3.3 FARM-1 Interface to Lower Procedures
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
    use crate::service::ControlCommandFlag;
    use crate::service::TransferFrameDataField;
    use crate::service::valid_frame_arrived_indication::ValidFrameArrivedIndication;

    #[test]
    fn creates_valid_frame_arrived_indication() {
        let frame_data_unit = [1u8];
        let valid_frame_arrived_indication = ValidFrameArrivedIndication::<TestParameters>::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, BypassFlag::TypeA, ControlCommandFlag::TypeD, 4, TransferFrameDataField::FrameDataUnit(&frame_data_unit));

        assert_eq!(valid_frame_arrived_indication.global_virtual_channel_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER);
        assert_eq!(valid_frame_arrived_indication.bypass_flag, BypassFlag::TypeA);
        assert_eq!(valid_frame_arrived_indication.control_command_flag, ControlCommandFlag::TypeD);
        assert_eq!(valid_frame_arrived_indication.frame_sequence_number, 4);
        assert_eq!(valid_frame_arrived_indication.transfer_frame_data_field, TransferFrameDataField::FrameDataUnit(&frame_data_unit));
    }
}
