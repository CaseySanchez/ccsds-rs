use crate::function::PacketConstruction;
use crate::function::PacketConstructionIterator;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::ServiceType;

pub use crate::function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunctionError;

/// CCSDS 732.1-B-3 - 4.2.2 MAP Packet Processing Function
pub struct MultiplexerAccessPointPacketProcessingFunction<'c, 'b> {
    global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    packet_construction: PacketConstruction<'c, 'b>,
    service_type: Option<ServiceType>,
}

impl<'c, 'b> MultiplexerAccessPointPacketProcessingFunction<'c, 'b> {
    /// CCSDS 732.1-B-3 - 4.2.2 MAP Packet Processing Function
    pub fn new(physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel: &MasterChannelManagedParameters<'_>, virtual_channel: &VirtualChannelManagedParameters<'c>, multiplexer_access_point_identifier: u8, blocking: bool, buffer: &'b mut [u8]) -> Result<Self, MultiplexerAccessPointPacketProcessingFunctionError> {
        if let Err(managed_parameters_error) = virtual_channel.validate(physical_channel, master_channel) {
            return Err(MultiplexerAccessPointPacketProcessingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: virtual_channel.global_virtual_channel_identifier(), multiplexer_access_point_identifier };

        let (packet_transfer, unified_space_data_link_protocol_identifier) = match virtual_channel.multiplexer_access_point_channel(&global_multiplexer_access_point_identifier) {
            Some(multiplexer_access_point_channel) => match multiplexer_access_point_channel.data_field_content {
                MultiplexerAccessPointDataFieldContent::Packets { packet_transfer } => (packet_transfer, multiplexer_access_point_channel.unified_space_data_link_protocol_identifier),
                _ => return Err(MultiplexerAccessPointPacketProcessingFunctionError::UnmanagedMultiplexerAccessPointChannel),
            },
            None => return Err(MultiplexerAccessPointPacketProcessingFunctionError::UnmanagedMultiplexerAccessPointChannel),
        };

        let transfer_frame_layout = match TransferFrameLayout::new(physical_channel, master_channel, virtual_channel, ServiceType::Expedited) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => return Err(MultiplexerAccessPointPacketProcessingFunctionError::ManagedParametersError(managed_parameters_error)),
        };

        match PacketConstruction::new(transfer_frame_layout.transfer_frame_type, packet_transfer, blocking, unified_space_data_link_protocol_identifier, transfer_frame_layout.transfer_frame_data_field_length, buffer) {
            Ok(packet_construction) => Ok(Self { global_multiplexer_access_point_identifier, packet_construction, service_type: None }),
            Err(transfer_frame_data_field_construction_error) => Err(MultiplexerAccessPointPacketProcessingFunctionError::TransferFrameDataFieldConstructionError(transfer_frame_data_field_construction_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_multiplexer_access_point_identifier: &GlobalMultiplexerAccessPointIdentifier) -> bool {
        self.global_multiplexer_access_point_identifier == *global_multiplexer_access_point_identifier
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn global_multiplexer_access_point_identifier(&self) -> GlobalMultiplexerAccessPointIdentifier {
        self.global_multiplexer_access_point_identifier
    }

    /// CCSDS 732.1-B-3 - 4.2.2.1.5 MAP Packet Processing for Fixed-Length TFDZ
    pub fn is_empty(&self) -> bool {
        self.packet_construction.is_empty()
    }

    /// CCSDS 732.1-B-3 - 4.1.4.3 Transfer Frame Data Zone
    pub fn service_type(&self) -> Option<ServiceType> {
        self.service_type
    }

    /// CCSDS 732.1-B-3 - 4.2.2 MAP Packet Processing Function
    pub fn process<'f, 'p>(&'f mut self, packet_version_number: u8, packet: &'p [u8], service_type: ServiceType) -> Result<PacketConstructionIterator<'f, 'c, 'b, 'p>, MultiplexerAccessPointPacketProcessingFunctionError> {
        match self.packet_construction.process(packet_version_number, packet) {
            Ok(packet_construction_iterator) => {
                self.service_type = Some(service_type);

                Ok(packet_construction_iterator)
            },
            Err(transfer_frame_data_field_construction_error) => Err(MultiplexerAccessPointPacketProcessingFunctionError::TransferFrameDataFieldConstructionError(transfer_frame_data_field_construction_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.2.1.5 MAP Packet Processing for Fixed-Length TFDZ
    pub fn release(&mut self) -> Result<Option<&[u8]>, MultiplexerAccessPointPacketProcessingFunctionError> {
        match self.packet_construction.release() {
            Ok(transfer_frame_data_field) => Ok(transfer_frame_data_field),
            Err(transfer_frame_data_field_construction_error) => Err(MultiplexerAccessPointPacketProcessingFunctionError::TransferFrameDataFieldConstructionError(transfer_frame_data_field_construction_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::multiplexer_access_point_channels;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunctionError;
    use crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunction;
    use crate::function::test::space_packet;
    use crate::service::ServiceType;
    use crate::service::test::global_multiplexer_access_point_identifier;

    fn variable_length_virtual_channel() -> VirtualChannelManagedParameters<'static> {
        virtual_channel(TransferFrameType::VariableLength, 1, multiplexer_access_point_channels())
    }

    #[test]
    fn processes_packets() {
        let physical_channel = physical_channel(TransferFrameType::VariableLength, 20, false);
        let master_channel = master_channel(TransferFrameType::VariableLength, false);
        let mut buffer = [0u8; 64];

        let mut multiplexer_access_point_packet_processing_function = match MultiplexerAccessPointPacketProcessingFunction::new(&physical_channel, &master_channel, &variable_length_virtual_channel(), 1, false, &mut buffer) {
            Ok(multiplexer_access_point_packet_processing_function) => multiplexer_access_point_packet_processing_function,
            Err(multiplexer_access_point_packet_processing_function_error) => panic!("{multiplexer_access_point_packet_processing_function_error:?}"),
        };

        let packet = space_packet::<8>(0x11);

        assert!(multiplexer_access_point_packet_processing_function.matches(&global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 1)));
        assert_eq!(multiplexer_access_point_packet_processing_function.global_multiplexer_access_point_identifier(), global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 1));
        assert!(multiplexer_access_point_packet_processing_function.is_empty());
        assert_eq!(multiplexer_access_point_packet_processing_function.service_type(), None);

        match multiplexer_access_point_packet_processing_function.process(0, &packet, ServiceType::Expedited) {
            Ok(mut packet_construction_iterator) => {
                assert_eq!(packet_construction_iterator.next_transfer_frame_data_field(), Some(&[0xE0, 0x08, 0x01, 0xC0, 0x00, 0x00, 0x01, 0x11, 0x11][..]));
                assert_eq!(packet_construction_iterator.next_transfer_frame_data_field(), None);
            },
            Err(multiplexer_access_point_packet_processing_function_error) => panic!("{multiplexer_access_point_packet_processing_function_error:?}"),
        }

        assert_eq!(multiplexer_access_point_packet_processing_function.service_type(), Some(ServiceType::Expedited));

        assert_eq!(multiplexer_access_point_packet_processing_function.release(), Ok(None));
        assert!(multiplexer_access_point_packet_processing_function.process(1, &packet, ServiceType::Expedited).is_err());
    }

    #[test]
    fn rejects_unmanaged_multiplexer_access_point_channels() {
        let physical_channel = physical_channel(TransferFrameType::VariableLength, 20, false);
        let master_channel = master_channel(TransferFrameType::VariableLength, false);
        let mut buffer = [0u8; 64];

        for multiplexer_access_point_identifier in [0, 2, 3] {
            assert_eq!(MultiplexerAccessPointPacketProcessingFunction::new(&physical_channel, &master_channel, &variable_length_virtual_channel(), multiplexer_access_point_identifier, false, &mut buffer).err(), Some(MultiplexerAccessPointPacketProcessingFunctionError::UnmanagedMultiplexerAccessPointChannel));
        }
    }
}
