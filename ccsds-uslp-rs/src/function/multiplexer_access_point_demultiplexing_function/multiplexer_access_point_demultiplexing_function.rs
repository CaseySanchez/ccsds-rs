pub use crate::function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunctionError;
pub use crate::function::multiplexer_access_point_demultiplexing_function::ServiceAccessPoint;

use crate::function::TransferFrameDataFieldIndication;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 732.1-B-3 - 4.3.5 MAP Demultiplexing Function
pub struct MultiplexerAccessPointDemultiplexingFunction<'c> {
    virtual_channel: VirtualChannelManagedParameters<'c>,
}

impl<'c> MultiplexerAccessPointDemultiplexingFunction<'c> {
    /// CCSDS 732.1-B-3 - 4.3.5 MAP Demultiplexing Function
    pub fn new(physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel: &MasterChannelManagedParameters<'_>, virtual_channel: VirtualChannelManagedParameters<'c>) -> Result<Self, MultiplexerAccessPointDemultiplexingFunctionError> {
        if let Err(managed_parameters_error) = virtual_channel.validate(physical_channel, master_channel) {
            return Err(MultiplexerAccessPointDemultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if !matches!(virtual_channel.data_field_content, VirtualChannelDataFieldContent::MultiplexerAccessPointChannels { .. }) {
            return Err(MultiplexerAccessPointDemultiplexingFunctionError::MultiplexerAccessPointChannelsAbsent);
        }

        Ok(Self { virtual_channel })
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.virtual_channel.matches(global_virtual_channel_identifier)
    }

    /// CCSDS 732.1-B-3 - 4.3.5.2 MAP Demultiplexing Function
    pub fn demultiplex<'a>(&self, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'a>) -> Result<Option<(ServiceAccessPoint, TransferFrameDataFieldIndication<'a>)>, MultiplexerAccessPointDemultiplexingFunctionError> {
        if !self.matches(&transfer_frame_data_field_indication.global_multiplexer_access_point_identifier.global_virtual_channel_identifier) {
            return Err(MultiplexerAccessPointDemultiplexingFunctionError::UnmanagedVirtualChannel);
        }

        let service_access_point = match self.virtual_channel.multiplexer_access_point_channel(&transfer_frame_data_field_indication.global_multiplexer_access_point_identifier) {
            Some(multiplexer_access_point_channel) => match multiplexer_access_point_channel.data_field_content {
                MultiplexerAccessPointDataFieldContent::Packets { .. } => ServiceAccessPoint::MultiplexerAccessPointPacketExtractionFunction,
                MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointAccessServiceDataUnit { .. } => ServiceAccessPoint::MultiplexerAccessPointAccessServiceDataUnitExtractionFunction,
                MultiplexerAccessPointDataFieldContent::OctetStreamData => ServiceAccessPoint::MultiplexerAccessPointOctetStreamExtractionFunction,
            },
            None => return Ok(None),
        };

        Ok(Some((service_access_point, transfer_frame_data_field_indication)))
    }
}

#[cfg(test)]
mod test {
    use crate::function::TransferFrameDataFieldIndication;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::multiplexer_access_point_channels;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::managed_parameters::test::virtual_channel_packets;
    use crate::function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunctionError;
    use crate::function::multiplexer_access_point_demultiplexing_function::ServiceAccessPoint;
    use crate::function::multiplexer_access_point_demultiplexing_function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunction;
    use crate::service::ServiceType;
    use crate::service::test::global_multiplexer_access_point_identifier;

    fn transfer_frame_data_field_indication(virtual_channel_identifier: u8, multiplexer_access_point_identifier: u8) -> TransferFrameDataFieldIndication<'static> {
        TransferFrameDataFieldIndication { global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier, multiplexer_access_point_identifier), transfer_frame_data_field: &[0xE0, 0x01], service_type: ServiceType::Expedited, loss_flag: false, verification_status_code: None }
    }

    #[test]
    fn demultiplexes_transfer_frame_data_fields() {
        let physical_channel = physical_channel(TransferFrameType::VariableLength, 64, false);
        let master_channel = master_channel(TransferFrameType::VariableLength, false);

        assert!(matches!(MultiplexerAccessPointDemultiplexingFunction::new(&physical_channel, &master_channel, virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_packets())), Err(MultiplexerAccessPointDemultiplexingFunctionError::MultiplexerAccessPointChannelsAbsent)));

        let multiplexer_access_point_demultiplexing_function = match MultiplexerAccessPointDemultiplexingFunction::new(&physical_channel, &master_channel, virtual_channel(TransferFrameType::VariableLength, 1, multiplexer_access_point_channels())) {
            Ok(multiplexer_access_point_demultiplexing_function) => multiplexer_access_point_demultiplexing_function,
            Err(multiplexer_access_point_demultiplexing_function_error) => panic!("invalid multiplexer access point demultiplexing function: {:?}", multiplexer_access_point_demultiplexing_function_error),
        };

        assert_eq!(multiplexer_access_point_demultiplexing_function.demultiplex(transfer_frame_data_field_indication(1, 1)), Ok(Some((ServiceAccessPoint::MultiplexerAccessPointPacketExtractionFunction, transfer_frame_data_field_indication(1, 1)))));
        assert_eq!(multiplexer_access_point_demultiplexing_function.demultiplex(transfer_frame_data_field_indication(1, 2)), Ok(Some((ServiceAccessPoint::MultiplexerAccessPointAccessServiceDataUnitExtractionFunction, transfer_frame_data_field_indication(1, 2)))));
        assert_eq!(multiplexer_access_point_demultiplexing_function.demultiplex(transfer_frame_data_field_indication(1, 3)), Ok(Some((ServiceAccessPoint::MultiplexerAccessPointOctetStreamExtractionFunction, transfer_frame_data_field_indication(1, 3)))));
        assert_eq!(multiplexer_access_point_demultiplexing_function.demultiplex(transfer_frame_data_field_indication(1, 4)), Ok(None));
        assert_eq!(multiplexer_access_point_demultiplexing_function.demultiplex(transfer_frame_data_field_indication(2, 1)), Err(MultiplexerAccessPointDemultiplexingFunctionError::UnmanagedVirtualChannel));
    }
}
