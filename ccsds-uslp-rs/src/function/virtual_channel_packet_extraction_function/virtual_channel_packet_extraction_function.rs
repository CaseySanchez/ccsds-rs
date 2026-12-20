use crate::function::ExtractedPacket;
use crate::function::PacketExtractionOutput;
pub use crate::function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunctionError;

use crate::function::PacketExtraction;
use crate::function::PacketExtractionProgress;
use crate::function::PacketLengthField;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 732.1-B-3 - 4.3.6 VC Packet Extraction Function
pub struct VirtualChannelPacketExtractionFunction<'c, 'b, Length> {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    packet_extraction: PacketExtraction<'c, 'b, Length>,
}

impl<'c, 'b, Length: PacketLengthField> VirtualChannelPacketExtractionFunction<'c, 'b, Length> {
    /// CCSDS 732.1-B-3 - 4.3.6 VC Packet Extraction Function
    pub fn new(physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel: &MasterChannelManagedParameters<'_>, virtual_channel: &VirtualChannelManagedParameters<'c>, packet_length_field: Length, buffer: &'b mut [u8]) -> Result<Self, VirtualChannelPacketExtractionFunctionError> {
        if let Err(managed_parameters_error) = virtual_channel.validate(physical_channel, master_channel) {
            return Err(VirtualChannelPacketExtractionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let packet_transfer = match virtual_channel.data_field_content {
            VirtualChannelDataFieldContent::Packets { packet_transfer, .. } => packet_transfer,
            _ => return Err(VirtualChannelPacketExtractionFunctionError::UnmanagedVirtualChannel),
        };

        match PacketExtraction::new(packet_transfer, packet_length_field, buffer) {
            Ok(packet_extraction) => Ok(Self { global_virtual_channel_identifier: virtual_channel.global_virtual_channel_identifier(), packet_extraction }),
            Err(transfer_frame_data_field_extraction_error) => Err(VirtualChannelPacketExtractionFunctionError::TransferFrameDataFieldExtractionError(transfer_frame_data_field_extraction_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier == *global_virtual_channel_identifier
    }

    /// CCSDS 732.1-B-3 - 4.3.6 VC Packet Extraction Function
    pub fn extract<'p>(&self, transfer_frame_data_field: &'p [u8], loss_flag: bool) -> Result<PacketExtractionProgress<'p>, VirtualChannelPacketExtractionFunctionError> {
        match self.packet_extraction.extract(transfer_frame_data_field, loss_flag) {
            Ok(packet_extraction_progress) => Ok(packet_extraction_progress),
            Err(transfer_frame_data_field_extraction_error) => Err(VirtualChannelPacketExtractionFunctionError::TransferFrameDataFieldExtractionError(transfer_frame_data_field_extraction_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.6 VC Packet Extraction Function
    pub fn poll<'a, 'p: 'a>(&'a mut self, packet_extraction_progress: &mut PacketExtractionProgress<'p>) -> Option<Result<PacketExtractionOutput<'a>, VirtualChannelPacketExtractionFunctionError>> {
        match self.next_packet(packet_extraction_progress) {
            Some(Ok(extracted_packet)) => Some(Ok(self.packet(extracted_packet))),
            Some(Err(virtual_channel_packet_extraction_function_error)) => Some(Err(virtual_channel_packet_extraction_function_error)),
            None => None,
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.6 VC Packet Extraction Function
    pub(crate) fn next_packet<'p>(&mut self, packet_extraction_progress: &mut PacketExtractionProgress<'p>) -> Option<Result<ExtractedPacket<'p>, VirtualChannelPacketExtractionFunctionError>> {
        match self.packet_extraction.next_packet(packet_extraction_progress) {
            Some(Ok(extracted_packet)) => Some(Ok(extracted_packet)),
            Some(Err(transfer_frame_data_field_extraction_error)) => Some(Err(VirtualChannelPacketExtractionFunctionError::TransferFrameDataFieldExtractionError(transfer_frame_data_field_extraction_error))),
            None => None,
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.6 VC Packet Extraction Function
    pub(crate) fn packet<'a>(&'a self, extracted_packet: ExtractedPacket<'a>) -> PacketExtractionOutput<'a> {
        self.packet_extraction.packet(extracted_packet)
    }
}

#[cfg(test)]
mod test {
    use crate::function::PacketExtractionOutput;
    use crate::function::SpacePacketAndEncapsulationPacket;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::multiplexer_access_point_channels;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::managed_parameters::test::virtual_channel_packets;
    use crate::function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunctionError;
    use crate::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction;
    use crate::service::PacketQualityIndicator;
    use crate::service::test::global_virtual_channel_identifier;

    #[test]
    fn extracts_packets() {
        let physical_channel = physical_channel(TransferFrameType::FixedLength, 24, false);
        let master_channel = master_channel(TransferFrameType::FixedLength, false);
        let mut buffer = [0u8; 64];

        assert!(matches!(VirtualChannelPacketExtractionFunction::new(&physical_channel, &master_channel, &virtual_channel(TransferFrameType::FixedLength, 1, multiplexer_access_point_channels()), SpacePacketAndEncapsulationPacket, &mut buffer), Err(VirtualChannelPacketExtractionFunctionError::ManagedParametersError(_)) | Err(VirtualChannelPacketExtractionFunctionError::UnmanagedVirtualChannel)));

        let virtual_channel = virtual_channel(TransferFrameType::FixedLength, 1, virtual_channel_packets());

        let mut virtual_channel_packet_extraction_function = match VirtualChannelPacketExtractionFunction::new(&physical_channel, &master_channel, &virtual_channel, SpacePacketAndEncapsulationPacket, &mut buffer) {
            Ok(virtual_channel_packet_extraction_function) => virtual_channel_packet_extraction_function,
            Err(virtual_channel_packet_extraction_function_error) => panic!("invalid virtual channel packet extraction function: {:?}", virtual_channel_packet_extraction_function_error),
        };

        let transfer_frame_data_field = [0x00, 0x00, 0x00, 0x08, 0x01, 0xC0, 0x00, 0x00, 0x01, 0x11, 0x11, 0xE1, 0x03, 0x00];

        assert!(virtual_channel_packet_extraction_function.matches(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1)));

        let mut packet_extraction_progress = match virtual_channel_packet_extraction_function.extract(&transfer_frame_data_field, false) {
            Ok(packet_extraction_progress) => packet_extraction_progress,
            Err(virtual_channel_packet_extraction_function_error) => panic!("invalid transfer frame data field: {:?}", virtual_channel_packet_extraction_function_error),
        };

        assert_eq!(virtual_channel_packet_extraction_function.poll(&mut packet_extraction_progress), Some(Ok(PacketExtractionOutput { packet: &[0x08, 0x01, 0xC0, 0x00, 0x00, 0x01, 0x11, 0x11], packet_version_number: 0, packet_quality_indicator: PacketQualityIndicator::Complete })));
        assert_eq!(virtual_channel_packet_extraction_function.poll(&mut packet_extraction_progress), None);
    }
}
