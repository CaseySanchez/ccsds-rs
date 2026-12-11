use crate::service::CommunicationsOperationProcedureParameters;
use crate::service::ServiceType;

/// CCSDS 232.1-B-2 - 3.2.2.3.2 Request to Transfer FDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestToTransferFrameDataUnit<'a, Parameters: CommunicationsOperationProcedureParameters> {
    pub request_identifier: Parameters::RequestIdentifier,
    pub global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier,
    pub frame_data_unit: &'a [u8],
    pub service_type: ServiceType,
}

impl<'a, Parameters: CommunicationsOperationProcedureParameters> RequestToTransferFrameDataUnit<'a, Parameters> {
    /// CCSDS 232.1-B-2 - 3.2.2.3.2 Request to Transfer FDU
    pub fn new(request_identifier: Parameters::RequestIdentifier, global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier, frame_data_unit: &'a [u8], service_type: ServiceType) -> Self {
        Self {
            request_identifier,
            global_virtual_channel_identifier,
            frame_data_unit,
            service_type,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER;
    use crate::function::test::TestParameters;
    use crate::service::ServiceType;
    use crate::service::request_to_transfer_frame_data_unit::RequestToTransferFrameDataUnit;

    #[test]
    fn creates_request_to_transfer_frame_data_unit() {
        let frame_data_unit = [1u8, 2];
        let request_to_transfer_frame_data_unit = RequestToTransferFrameDataUnit::<TestParameters>::new(3, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, &frame_data_unit, ServiceType::ExpeditedService);

        assert_eq!(request_to_transfer_frame_data_unit.request_identifier, 3);
        assert_eq!(request_to_transfer_frame_data_unit.global_virtual_channel_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER);
        assert_eq!(request_to_transfer_frame_data_unit.frame_data_unit, &[1, 2]);
        assert_eq!(request_to_transfer_frame_data_unit.service_type, ServiceType::ExpeditedService);
    }
}
