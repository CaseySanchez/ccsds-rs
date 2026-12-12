use crate::function::PacketConstruction;
use crate::function::PacketConstructionIterator;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;

pub use crate::function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunctionError;

/// CCSDS 732.1-B-3 - 4.2.6 VC Packet Processing Function
pub struct VirtualChannelPacketProcessingFunction<'c, 'b> {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    packet_construction: PacketConstruction<'c, 'b>,
    service_type: Option<ServiceType>,
}

impl<'c, 'b> VirtualChannelPacketProcessingFunction<'c, 'b> {
    /// CCSDS 732.1-B-3 - 4.2.6 VC Packet Processing Function
    pub fn new(physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel: &MasterChannelManagedParameters<'_>, virtual_channel: &VirtualChannelManagedParameters<'c>, blocking: bool, buffer: &'b mut [u8]) -> Result<Self, VirtualChannelPacketProcessingFunctionError> {
        if let Err(managed_parameters_error) = virtual_channel.validate(physical_channel, master_channel) {
            return Err(VirtualChannelPacketProcessingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let (packet_transfer, unified_space_data_link_protocol_identifier) = match virtual_channel.data_field_content {
            VirtualChannelDataFieldContent::Packets { packet_transfer, unified_space_data_link_protocol_identifier } => (packet_transfer, unified_space_data_link_protocol_identifier),
            _ => return Err(VirtualChannelPacketProcessingFunctionError::UnmanagedVirtualChannel),
        };

        let transfer_frame_layout = match TransferFrameLayout::new(physical_channel, master_channel, virtual_channel, ServiceType::Expedited) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => return Err(VirtualChannelPacketProcessingFunctionError::ManagedParametersError(managed_parameters_error)),
        };

        match PacketConstruction::new(transfer_frame_layout.transfer_frame_type, packet_transfer, blocking, unified_space_data_link_protocol_identifier, transfer_frame_layout.transfer_frame_data_field_length, buffer) {
            Ok(packet_construction) => Ok(Self { global_virtual_channel_identifier: virtual_channel.global_virtual_channel_identifier(), packet_construction, service_type: None }),
            Err(transfer_frame_data_field_construction_error) => Err(VirtualChannelPacketProcessingFunctionError::TransferFrameDataFieldConstructionError(transfer_frame_data_field_construction_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier == *global_virtual_channel_identifier
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn global_virtual_channel_identifier(&self) -> GlobalVirtualChannelIdentifier {
        self.global_virtual_channel_identifier
    }

    /// CCSDS 732.1-B-3 - 4.2.6.1.5 VC Packet Processing for Fixed-Length TFDZ
    pub fn is_empty(&self) -> bool {
        self.packet_construction.is_empty()
    }

    /// CCSDS 732.1-B-3 - 4.1.4.3 Transfer Frame Data Zone
    pub fn service_type(&self) -> Option<ServiceType> {
        self.service_type
    }

    /// CCSDS 732.1-B-3 - 4.2.6 VC Packet Processing Function
    pub fn process<'f, 'p>(&'f mut self, packet_version_number: u8, packet: &'p [u8], service_type: ServiceType) -> Result<PacketConstructionIterator<'f, 'c, 'b, 'p>, VirtualChannelPacketProcessingFunctionError> {
        match self.packet_construction.process(packet_version_number, packet) {
            Ok(packet_construction_iterator) => {
                self.service_type = Some(service_type);

                Ok(packet_construction_iterator)
            },
            Err(transfer_frame_data_field_construction_error) => Err(VirtualChannelPacketProcessingFunctionError::TransferFrameDataFieldConstructionError(transfer_frame_data_field_construction_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.6.1.5 VC Packet Processing for Fixed-Length TFDZ
    pub fn release(&mut self) -> Result<Option<&[u8]>, VirtualChannelPacketProcessingFunctionError> {
        match self.packet_construction.release() {
            Ok(transfer_frame_data_field) => Ok(transfer_frame_data_field),
            Err(transfer_frame_data_field_construction_error) => Err(VirtualChannelPacketProcessingFunctionError::TransferFrameDataFieldConstructionError(transfer_frame_data_field_construction_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::managed_parameters::test::virtual_channel_access;
    use crate::function::managed_parameters::test::virtual_channel_packets;
    use crate::function::test::space_packet;
    use crate::function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunctionError;
    use crate::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunction;
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;

    #[test]
    fn processes_packets_into_fixed_length_transfer_frame_data_fields() {
        let physical_channel = physical_channel(TransferFrameType::FixedLength, 24, false);
        let master_channel = master_channel(TransferFrameType::FixedLength, false);
        let mut buffer = [0u8; 64];

        let mut virtual_channel_packet_processing_function = match VirtualChannelPacketProcessingFunction::new(&physical_channel, &master_channel, &virtual_channel(TransferFrameType::FixedLength, 1, virtual_channel_packets()), false, &mut buffer) {
            Ok(virtual_channel_packet_processing_function) => virtual_channel_packet_processing_function,
            Err(virtual_channel_packet_processing_function_error) => panic!("{virtual_channel_packet_processing_function_error:?}"),
        };

        let packet = space_packet::<8>(0x11);

        assert!(virtual_channel_packet_processing_function.matches(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1)));
        assert_eq!(virtual_channel_packet_processing_function.global_virtual_channel_identifier(), global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1));

        match virtual_channel_packet_processing_function.process(0, &packet, ServiceType::SequenceControlled) {
            Ok(mut packet_construction_iterator) => assert_eq!(packet_construction_iterator.next_transfer_frame_data_field(), None),
            Err(virtual_channel_packet_processing_function_error) => panic!("{virtual_channel_packet_processing_function_error:?}"),
        }

        assert_eq!(virtual_channel_packet_processing_function.service_type(), Some(ServiceType::SequenceControlled));

        assert!(!virtual_channel_packet_processing_function.is_empty());
        assert_eq!(virtual_channel_packet_processing_function.release(), Ok(Some(&[0x00, 0x00, 0x00, 0x08, 0x01, 0xC0, 0x00, 0x00, 0x01, 0x11, 0x11, 0xE1, 0x03, 0x00][..])));
        assert!(virtual_channel_packet_processing_function.is_empty());
    }

    #[test]
    fn rejects_virtual_channels_without_packets() {
        let physical_channel = physical_channel(TransferFrameType::FixedLength, 24, false);
        let master_channel = master_channel(TransferFrameType::FixedLength, false);
        let mut buffer = [0u8; 64];

        assert_eq!(VirtualChannelPacketProcessingFunction::new(&physical_channel, &master_channel, &virtual_channel(TransferFrameType::FixedLength, 1, virtual_channel_access()), false, &mut buffer).err(), Some(VirtualChannelPacketProcessingFunctionError::UnmanagedVirtualChannel));
    }
}
