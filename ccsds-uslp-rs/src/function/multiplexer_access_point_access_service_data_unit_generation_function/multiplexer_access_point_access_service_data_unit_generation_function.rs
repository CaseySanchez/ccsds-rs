use crate::function::AccessServiceDataUnitConstruction;
use crate::function::AccessServiceDataUnitConstructionIterator;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::ServiceType;

pub use crate::function::multiplexer_access_point_access_service_data_unit_generation_function::MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError;

/// CCSDS 732.1-B-3 - 4.2.3 MAPA_SDU Generation Function
pub struct MultiplexerAccessPointAccessServiceDataUnitGenerationFunction<'c, 'b> {
    global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    access_service_data_unit_construction: AccessServiceDataUnitConstruction<'c>,
    buffer: &'b mut [u8],
}

impl<'c, 'b> MultiplexerAccessPointAccessServiceDataUnitGenerationFunction<'c, 'b> {
    /// CCSDS 732.1-B-3 - 4.2.3 MAPA_SDU Generation Function
    pub fn new(physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel: &MasterChannelManagedParameters<'_>, virtual_channel: &VirtualChannelManagedParameters<'c>, multiplexer_access_point_identifier: u8, buffer: &'b mut [u8]) -> Result<Self, MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError> {
        if let Err(managed_parameters_error) = virtual_channel.validate(physical_channel, master_channel) {
            return Err(MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: virtual_channel.global_virtual_channel_identifier(), multiplexer_access_point_identifier };

        let (idle_pattern, unified_space_data_link_protocol_identifier) = match virtual_channel.multiplexer_access_point_channel(&global_multiplexer_access_point_identifier) {
            Some(multiplexer_access_point_channel) => match multiplexer_access_point_channel.data_field_content {
                MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointAccessServiceDataUnit { idle_pattern } => (idle_pattern, multiplexer_access_point_channel.unified_space_data_link_protocol_identifier),
                _ => return Err(MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError::UnmanagedMultiplexerAccessPointChannel),
            },
            None => return Err(MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError::UnmanagedMultiplexerAccessPointChannel),
        };

        let transfer_frame_layout = match TransferFrameLayout::new(physical_channel, master_channel, virtual_channel, ServiceType::Expedited) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => return Err(MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError::ManagedParametersError(managed_parameters_error)),
        };

        let access_service_data_unit_construction = match AccessServiceDataUnitConstruction::new(transfer_frame_layout.transfer_frame_type, transfer_frame_layout.transfer_frame_data_field_length, unified_space_data_link_protocol_identifier, idle_pattern) {
            Ok(access_service_data_unit_construction) => access_service_data_unit_construction,
            Err(transfer_frame_data_field_construction_error) => return Err(MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError::TransferFrameDataFieldConstructionError(transfer_frame_data_field_construction_error)),
        };

        if buffer.len() < access_service_data_unit_construction.transfer_frame_data_field_length() {
            return Err(MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError::InvalidBufferLength);
        }

        Ok(Self { global_multiplexer_access_point_identifier, access_service_data_unit_construction, buffer })
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_multiplexer_access_point_identifier: &GlobalMultiplexerAccessPointIdentifier) -> bool {
        self.global_multiplexer_access_point_identifier == *global_multiplexer_access_point_identifier
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn global_multiplexer_access_point_identifier(&self) -> GlobalMultiplexerAccessPointIdentifier {
        self.global_multiplexer_access_point_identifier
    }

    /// CCSDS 732.1-B-3 - 4.2.3 MAPA_SDU Generation Function
    pub fn generate<'f, 's>(&'f mut self, multiplexer_access_point_access_service_data_unit: &'s [u8]) -> Result<AccessServiceDataUnitConstructionIterator<'f, 'c, 's>, MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError> {
        if multiplexer_access_point_access_service_data_unit.is_empty() {
            return Err(MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError::InvalidServiceDataUnitLength);
        }

        Ok(AccessServiceDataUnitConstructionIterator::new(&self.access_service_data_unit_construction, self.buffer, multiplexer_access_point_access_service_data_unit))
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::fixed_length_multiplexer_access_point_channels;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::multiplexer_access_point_access_service_data_unit_generation_function::MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError;
    use crate::function::multiplexer_access_point_access_service_data_unit_generation_function::multiplexer_access_point_access_service_data_unit_generation_function::MultiplexerAccessPointAccessServiceDataUnitGenerationFunction;
    use crate::service::test::global_multiplexer_access_point_identifier;

    #[test]
    fn generates_fixed_length_transfer_frame_data_fields() {
        let physical_channel = physical_channel(TransferFrameType::FixedLength, 16, false);
        let master_channel = master_channel(TransferFrameType::FixedLength, false);
        let virtual_channel = virtual_channel(TransferFrameType::FixedLength, 1, fixed_length_multiplexer_access_point_channels());
        let mut buffer = [0u8; 16];

        let mut multiplexer_access_point_access_service_data_unit_generation_function = match MultiplexerAccessPointAccessServiceDataUnitGenerationFunction::new(&physical_channel, &master_channel, &virtual_channel, 2, &mut buffer) {
            Ok(multiplexer_access_point_access_service_data_unit_generation_function) => multiplexer_access_point_access_service_data_unit_generation_function,
            Err(multiplexer_access_point_access_service_data_unit_generation_function_error) => panic!("{multiplexer_access_point_access_service_data_unit_generation_function_error:?}"),
        };

        assert!(multiplexer_access_point_access_service_data_unit_generation_function.matches(&global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 2)));
        assert_eq!(multiplexer_access_point_access_service_data_unit_generation_function.global_multiplexer_access_point_identifier(), global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 2));

        match multiplexer_access_point_access_service_data_unit_generation_function.generate(&[1, 2, 3, 4, 5, 6, 7]) {
            Ok(mut access_service_data_unit_construction_iterator) => {
                assert_eq!(access_service_data_unit_construction_iterator.next_transfer_frame_data_field(), Some(&[0x25, 0xFF, 0xFF, 1, 2, 3][..]));
                assert_eq!(access_service_data_unit_construction_iterator.next_transfer_frame_data_field(), Some(&[0x45, 0xFF, 0xFF, 4, 5, 6][..]));
                assert_eq!(access_service_data_unit_construction_iterator.next_transfer_frame_data_field(), Some(&[0x45, 0x00, 0x00, 7, 0x55, 0xAA][..]));
                assert_eq!(access_service_data_unit_construction_iterator.next_transfer_frame_data_field(), None);
            },
            Err(multiplexer_access_point_access_service_data_unit_generation_function_error) => panic!("{multiplexer_access_point_access_service_data_unit_generation_function_error:?}"),
        }

        assert_eq!(multiplexer_access_point_access_service_data_unit_generation_function.generate(&[]).err(), Some(MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError::InvalidServiceDataUnitLength));
    }

    #[test]
    fn rejects_invalid_generation_functions() {
        let physical_channel = physical_channel(TransferFrameType::FixedLength, 16, false);
        let master_channel = master_channel(TransferFrameType::FixedLength, false);
        let virtual_channel = virtual_channel(TransferFrameType::FixedLength, 1, fixed_length_multiplexer_access_point_channels());
        let mut buffer = [0u8; 16];

        assert_eq!(MultiplexerAccessPointAccessServiceDataUnitGenerationFunction::new(&physical_channel, &master_channel, &virtual_channel, 1, &mut buffer).err(), Some(MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError::UnmanagedMultiplexerAccessPointChannel));
        assert_eq!(MultiplexerAccessPointAccessServiceDataUnitGenerationFunction::new(&physical_channel, &master_channel, &virtual_channel, 2, &mut buffer[..5]).err(), Some(MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError::InvalidBufferLength));
    }
}
