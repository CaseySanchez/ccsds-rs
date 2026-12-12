use crate::function::TransferFrameDataFieldRequest;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::UslpSpaceDataLinkProtocolParameters;

pub use crate::function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunctionError;

/// CCSDS 732.1-B-3 - 4.2.5 MAP Multiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MultiplexerAccessPointMultiplexingFunction<'c> {
    virtual_channel: VirtualChannelManagedParameters<'c>,
}

impl<'c> MultiplexerAccessPointMultiplexingFunction<'c> {
    /// CCSDS 732.1-B-3 - 4.2.5 MAP Multiplexing Function
    pub fn new(virtual_channel: VirtualChannelManagedParameters<'c>) -> Result<Self, MultiplexerAccessPointMultiplexingFunctionError> {
        match virtual_channel.data_field_content {
            VirtualChannelDataFieldContent::MultiplexerAccessPointChannels { .. } => Ok(Self { virtual_channel }),
            _ => Err(MultiplexerAccessPointMultiplexingFunctionError::MultiplexerAccessPointChannelsAbsent),
        }
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.virtual_channel.matches(global_virtual_channel_identifier)
    }

    /// CCSDS 732.1-B-3 - 4.2.5 MAP Multiplexing Function
    pub fn multiplex<'a, Parameters: UslpSpaceDataLinkProtocolParameters>(&self, transfer_frame_data_field_request: TransferFrameDataFieldRequest<'a, Parameters>) -> Result<TransferFrameDataFieldRequest<'a, Parameters>, MultiplexerAccessPointMultiplexingFunctionError> {
        if self.virtual_channel.multiplexer_access_point_channel(&transfer_frame_data_field_request.global_multiplexer_access_point_identifier).is_none() {
            return Err(MultiplexerAccessPointMultiplexingFunctionError::UnmanagedMultiplexerAccessPointChannel);
        }

        Ok(transfer_frame_data_field_request)
    }
}

#[cfg(test)]
mod test {
    use crate::function::TransferFrameDataFieldRequest;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::multiplexer_access_point_channels;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::managed_parameters::test::virtual_channel_packets;
    use crate::function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunctionError;
    use crate::function::multiplexer_access_point_multiplexing_function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunction;
    use crate::service::ServiceType;
    use crate::service::test::TestParameters;
    use crate::service::test::global_multiplexer_access_point_identifier;
    use crate::service::test::global_virtual_channel_identifier;

    fn request(virtual_channel_identifier: u8, multiplexer_access_point_identifier: u8) -> TransferFrameDataFieldRequest<'static, TestParameters> {
        TransferFrameDataFieldRequest { global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier, multiplexer_access_point_identifier), transfer_frame_data_field: &[0xE0, 1], service_type: ServiceType::Expedited, service_data_unit_identifier: Some(7) }
    }

    #[test]
    fn multiplexes_transfer_frame_data_fields() {
        let multiplexer_access_point_multiplexing_function = match MultiplexerAccessPointMultiplexingFunction::new(virtual_channel(TransferFrameType::VariableLength, 1, multiplexer_access_point_channels())) {
            Ok(multiplexer_access_point_multiplexing_function) => multiplexer_access_point_multiplexing_function,
            Err(multiplexer_access_point_multiplexing_function_error) => panic!("{multiplexer_access_point_multiplexing_function_error:?}"),
        };

        assert!(multiplexer_access_point_multiplexing_function.matches(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1)));

        for multiplexer_access_point_identifier in [1, 2, 3] {
            match multiplexer_access_point_multiplexing_function.multiplex(request(1, multiplexer_access_point_identifier)) {
                Ok(transfer_frame_data_field_request) => assert_eq!(transfer_frame_data_field_request.global_multiplexer_access_point_identifier.multiplexer_access_point_identifier, multiplexer_access_point_identifier),
                Err(multiplexer_access_point_multiplexing_function_error) => panic!("{multiplexer_access_point_multiplexing_function_error:?}"),
            }
        }

        assert_eq!(multiplexer_access_point_multiplexing_function.multiplex(request(1, 4)).err(), Some(MultiplexerAccessPointMultiplexingFunctionError::UnmanagedMultiplexerAccessPointChannel));
        assert_eq!(multiplexer_access_point_multiplexing_function.multiplex(request(2, 1)).err(), Some(MultiplexerAccessPointMultiplexingFunctionError::UnmanagedMultiplexerAccessPointChannel));
        assert_eq!(MultiplexerAccessPointMultiplexingFunction::new(virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_packets())).err(), Some(MultiplexerAccessPointMultiplexingFunctionError::MultiplexerAccessPointChannelsAbsent));
    }
}
