use crate::function::ExtractedPacket;
use crate::function::PacketExtractionOutput;
pub use crate::function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunctionError;

use crate::function::PacketExtraction;
use crate::function::PacketExtractionProgress;
use crate::function::PacketLengthField;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::VirtualChannelManagedParameters;
use crate::service::GlobalMultiplexerAccessPointIdentifier;

/// CCSDS 732.1-B-3 - 4.3.2 MAP Packet Extraction Function
pub struct MultiplexerAccessPointPacketExtractionFunction<'c, 'b, Length> {
    global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    packet_extraction: PacketExtraction<'c, 'b, Length>,
}

impl<'c, 'b, Length: PacketLengthField> MultiplexerAccessPointPacketExtractionFunction<'c, 'b, Length> {
    /// CCSDS 732.1-B-3 - 4.3.2 MAP Packet Extraction Function
    pub fn new(physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel: &MasterChannelManagedParameters<'_>, virtual_channel: &VirtualChannelManagedParameters<'c>, multiplexer_access_point_identifier: u8, packet_length_field: Length, buffer: &'b mut [u8]) -> Result<Self, MultiplexerAccessPointPacketExtractionFunctionError> {
        if let Err(managed_parameters_error) = virtual_channel.validate(physical_channel, master_channel) {
            return Err(MultiplexerAccessPointPacketExtractionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: virtual_channel.global_virtual_channel_identifier(), multiplexer_access_point_identifier };

        let packet_transfer = match virtual_channel.multiplexer_access_point_channel(&global_multiplexer_access_point_identifier) {
            Some(multiplexer_access_point_channel) => match multiplexer_access_point_channel.data_field_content {
                MultiplexerAccessPointDataFieldContent::Packets { packet_transfer } => packet_transfer,
                _ => return Err(MultiplexerAccessPointPacketExtractionFunctionError::UnmanagedMultiplexerAccessPointChannel),
            },
            None => return Err(MultiplexerAccessPointPacketExtractionFunctionError::UnmanagedMultiplexerAccessPointChannel),
        };

        match PacketExtraction::new(packet_transfer, packet_length_field, buffer) {
            Ok(packet_extraction) => Ok(Self { global_multiplexer_access_point_identifier, packet_extraction }),
            Err(transfer_frame_data_field_extraction_error) => Err(MultiplexerAccessPointPacketExtractionFunctionError::TransferFrameDataFieldExtractionError(transfer_frame_data_field_extraction_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_multiplexer_access_point_identifier: &GlobalMultiplexerAccessPointIdentifier) -> bool {
        self.global_multiplexer_access_point_identifier == *global_multiplexer_access_point_identifier
    }

    /// CCSDS 732.1-B-3 - 4.3.2 MAP Packet Extraction Function
    pub fn extract<'p>(&self, transfer_frame_data_field: &'p [u8], loss_flag: bool) -> Result<PacketExtractionProgress<'p>, MultiplexerAccessPointPacketExtractionFunctionError> {
        match self.packet_extraction.extract(transfer_frame_data_field, loss_flag) {
            Ok(packet_extraction_progress) => Ok(packet_extraction_progress),
            Err(transfer_frame_data_field_extraction_error) => Err(MultiplexerAccessPointPacketExtractionFunctionError::TransferFrameDataFieldExtractionError(transfer_frame_data_field_extraction_error)),
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.2 MAP Packet Extraction Function
    pub fn poll<'a, 'p: 'a>(&'a mut self, packet_extraction_progress: &mut PacketExtractionProgress<'p>) -> Option<Result<PacketExtractionOutput<'a>, MultiplexerAccessPointPacketExtractionFunctionError>> {
        match self.next_packet(packet_extraction_progress) {
            Some(Ok(extracted_packet)) => Some(Ok(self.packet(extracted_packet))),
            Some(Err(multiplexer_access_point_packet_extraction_function_error)) => Some(Err(multiplexer_access_point_packet_extraction_function_error)),
            None => None,
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.2 MAP Packet Extraction Function
    pub(crate) fn next_packet<'p>(&mut self, packet_extraction_progress: &mut PacketExtractionProgress<'p>) -> Option<Result<ExtractedPacket<'p>, MultiplexerAccessPointPacketExtractionFunctionError>> {
        match self.packet_extraction.next_packet(packet_extraction_progress) {
            Some(Ok(extracted_packet)) => Some(Ok(extracted_packet)),
            Some(Err(transfer_frame_data_field_extraction_error)) => Some(Err(MultiplexerAccessPointPacketExtractionFunctionError::TransferFrameDataFieldExtractionError(transfer_frame_data_field_extraction_error))),
            None => None,
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.2 MAP Packet Extraction Function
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
    use crate::function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunctionError;
    use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction;
    use crate::service::PacketQualityIndicator;
    use crate::service::test::global_multiplexer_access_point_identifier;

    #[test]
    fn extracts_packets() {
        let physical_channel = physical_channel(TransferFrameType::VariableLength, 64, false);
        let master_channel = master_channel(TransferFrameType::VariableLength, false);
        let virtual_channel = virtual_channel(TransferFrameType::VariableLength, 1, multiplexer_access_point_channels());
        let mut buffer = [0u8; 64];

        assert!(matches!(MultiplexerAccessPointPacketExtractionFunction::new(&physical_channel, &master_channel, &virtual_channel, 2, SpacePacketAndEncapsulationPacket, &mut buffer), Err(MultiplexerAccessPointPacketExtractionFunctionError::UnmanagedMultiplexerAccessPointChannel)));

        let mut multiplexer_access_point_packet_extraction_function = match MultiplexerAccessPointPacketExtractionFunction::new(&physical_channel, &master_channel, &virtual_channel, 1, SpacePacketAndEncapsulationPacket, &mut buffer) {
            Ok(multiplexer_access_point_packet_extraction_function) => multiplexer_access_point_packet_extraction_function,
            Err(multiplexer_access_point_packet_extraction_function_error) => panic!("invalid multiplexer access point packet extraction function: {:?}", multiplexer_access_point_packet_extraction_function_error),
        };

        let transfer_frame_data_field = [0xE0, 0x08, 0x01, 0xC0, 0x00, 0x00, 0x00, 0x11];

        assert!(multiplexer_access_point_packet_extraction_function.matches(&global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 1)));

        let mut packet_extraction_progress = match multiplexer_access_point_packet_extraction_function.extract(&transfer_frame_data_field, false) {
            Ok(packet_extraction_progress) => packet_extraction_progress,
            Err(multiplexer_access_point_packet_extraction_function_error) => panic!("invalid transfer frame data field: {:?}", multiplexer_access_point_packet_extraction_function_error),
        };

        assert_eq!(multiplexer_access_point_packet_extraction_function.poll(&mut packet_extraction_progress), Some(Ok(PacketExtractionOutput { packet: &[0x08, 0x01, 0xC0, 0x00, 0x00, 0x00, 0x11], packet_version_number: 0, packet_quality_indicator: PacketQualityIndicator::Complete })));
        assert_eq!(multiplexer_access_point_packet_extraction_function.poll(&mut packet_extraction_progress), None);
        assert!(multiplexer_access_point_packet_extraction_function.extract(&[0x20, 0x00, 0x00, 0x11], false).is_err());
    }
}
