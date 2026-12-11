use crate::service::CommunicationsOperationProcedureParameters;

/// CCSDS 232.1-B-2 - 3.3.2 FARM-1 Interface to Higher Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameDataUnitArrivedIndication<'a, Parameters: CommunicationsOperationProcedureParameters> {
    pub global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier,
    pub frame_data_unit: &'a [u8],
}

impl<'a, Parameters: CommunicationsOperationProcedureParameters> FrameDataUnitArrivedIndication<'a, Parameters> {
    /// CCSDS 232.1-B-2 - 3.3.2 FARM-1 Interface to Higher Procedures
    pub fn new(global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier, frame_data_unit: &'a [u8]) -> Self {
        Self {
            global_virtual_channel_identifier,
            frame_data_unit,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER;
    use crate::function::test::TestParameters;
    use crate::service::frame_data_unit_arrived_indication::FrameDataUnitArrivedIndication;

    #[test]
    fn creates_frame_data_unit_arrived_indication() {
        let frame_data_unit = [1u8, 2];
        let frame_data_unit_arrived_indication = FrameDataUnitArrivedIndication::<TestParameters>::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, &frame_data_unit);

        assert_eq!(frame_data_unit_arrived_indication.global_virtual_channel_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER);
        assert_eq!(frame_data_unit_arrived_indication.frame_data_unit, &[1, 2]);
    }
}
