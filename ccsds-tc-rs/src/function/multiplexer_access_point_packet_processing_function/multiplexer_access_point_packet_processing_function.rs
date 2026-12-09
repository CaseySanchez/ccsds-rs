use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::ApplySecurity;
use crate::function::ChannelCodingRequest;
use crate::function::FrameOperationProcedure;
use crate::function::Segments;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::Segmentation;
use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::FrameDataUnitRequest;
use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::SegmentHeaderParameters;
use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::TcSpaceDataLinkProtocolParameters;
use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;

pub use crate::function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunctionError;

type ProcessingError<FrameOperation, Parameters, Security, SenderError> = MultiplexerAccessPointPacketProcessingFunctionError<<FrameOperation as FrameOperationProcedure<Parameters>>::Error, <Security as ApplySecurity>::Error, SenderError>;

/// CCSDS 232.0-B-4 - 4.3.1 MAP Packet Processing Function
pub fn multiplexer_access_point_packet_processing_function_sync<Parameters, FrameOperation, Security, Sender, SenderError>(virtual_channel_generation: &mut VirtualChannelGenerationFunction<'_, '_, Parameters, FrameOperation, Security>, multiplexer_access_point_packet_request: &MultiplexerAccessPointPacketRequest<'_, Parameters>, sender: &mut Sender) -> Result<(), ProcessingError<FrameOperation, Parameters, Security, SenderError>>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    FrameOperation: FrameOperationProcedure<Parameters>,
    Security: ApplySecurity,
    Sender: for<'a> SyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
{
    let maximum_user_data_length = match maximum_user_data_length(virtual_channel_generation, multiplexer_access_point_packet_request) {
        Ok(maximum_user_data_length) => maximum_user_data_length,
        Err(multiplexer_access_point_packet_processing_function_error) => return Err(multiplexer_access_point_packet_processing_function_error),
    };

    for (sequence_flags, user_data) in Segments::new(multiplexer_access_point_packet_request.packet.buffer, maximum_user_data_length) {
        let frame_data_unit_request = frame_data_unit_request(multiplexer_access_point_packet_request, SegmentHeaderParameters { sequence_flags, multiplexer_access_point_identifier: multiplexer_access_point_packet_request.multiplexer_access_point_identifier }, user_data);

        if let Err(virtual_channel_generation_function_error) = virtual_channel_generation.frame_data_unit_sync(&frame_data_unit_request, sender) {
            return Err(MultiplexerAccessPointPacketProcessingFunctionError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error));
        }
    }

    Ok(())
}

/// CCSDS 232.0-B-4 - 4.3.1 MAP Packet Processing Function
pub async fn multiplexer_access_point_packet_processing_function_async<Parameters, FrameOperation, Security, Sender, SenderError>(virtual_channel_generation: &mut VirtualChannelGenerationFunction<'_, '_, Parameters, FrameOperation, Security>, multiplexer_access_point_packet_request: &MultiplexerAccessPointPacketRequest<'_, Parameters>, sender: &mut Sender) -> Result<(), ProcessingError<FrameOperation, Parameters, Security, SenderError>>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    FrameOperation: FrameOperationProcedure<Parameters>,
    Security: ApplySecurity,
    Sender: for<'a> AsyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
{
    let maximum_user_data_length = match maximum_user_data_length(virtual_channel_generation, multiplexer_access_point_packet_request) {
        Ok(maximum_user_data_length) => maximum_user_data_length,
        Err(multiplexer_access_point_packet_processing_function_error) => return Err(multiplexer_access_point_packet_processing_function_error),
    };

    for (sequence_flags, user_data) in Segments::new(multiplexer_access_point_packet_request.packet.buffer, maximum_user_data_length) {
        let frame_data_unit_request = frame_data_unit_request(multiplexer_access_point_packet_request, SegmentHeaderParameters { sequence_flags, multiplexer_access_point_identifier: multiplexer_access_point_packet_request.multiplexer_access_point_identifier }, user_data);

        if let Err(virtual_channel_generation_function_error) = virtual_channel_generation.frame_data_unit_async(&frame_data_unit_request, sender).await {
            return Err(MultiplexerAccessPointPacketProcessingFunctionError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error));
        }
    }

    Ok(())
}

/// CCSDS 232.0-B-4 - 4.3.1 MAP Packet Processing Function
fn frame_data_unit_request<'r, Parameters: TcSpaceDataLinkProtocolParameters>(multiplexer_access_point_packet_request: &'r MultiplexerAccessPointPacketRequest<'_, Parameters>, segment_header: SegmentHeaderParameters, user_data: &'r [u8]) -> FrameDataUnitRequest<'r, Parameters> {
    FrameDataUnitRequest {
        global_virtual_channel_identifier: multiplexer_access_point_packet_request.global_virtual_channel_identifier,
        segment_header: Some(segment_header),
        user_data,
        service_type: multiplexer_access_point_packet_request.service_type,
        service_data_unit_identifier: Some(&multiplexer_access_point_packet_request.service_data_unit_identifier),
    }
}

/// CCSDS 232.0-B-4 - 4.3.1 MAP Packet Processing Function
fn maximum_user_data_length<Parameters, FrameOperation, Security, SenderError>(virtual_channel_generation: &VirtualChannelGenerationFunction<'_, '_, Parameters, FrameOperation, Security>, multiplexer_access_point_packet_request: &MultiplexerAccessPointPacketRequest<'_, Parameters>) -> Result<usize, ProcessingError<FrameOperation, Parameters, Security, SenderError>>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    FrameOperation: FrameOperationProcedure<Parameters>,
    Security: ApplySecurity,
{
    let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier {
        global_virtual_channel_identifier: multiplexer_access_point_packet_request.global_virtual_channel_identifier,
        multiplexer_access_point_identifier: multiplexer_access_point_packet_request.multiplexer_access_point_identifier,
    };

    let multiplexer_access_point_channel = match virtual_channel_generation.multiplexer_access_point_channel(&global_multiplexer_access_point_identifier) {
        Some(multiplexer_access_point_channel) => multiplexer_access_point_channel,
        None => return Err(MultiplexerAccessPointPacketProcessingFunctionError::UnmanagedServiceAccessPoint),
    };

    let packet_transfer = match multiplexer_access_point_channel.data_field_content {
        MultiplexerAccessPointDataFieldContent::Packets { packet_transfer, .. } => packet_transfer,
        MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit => return Err(MultiplexerAccessPointPacketProcessingFunctionError::UnmanagedServiceAccessPoint),
    };

    if !packet_transfer.valid_packet_version_numbers.contains(&multiplexer_access_point_packet_request.packet_version_number) {
        return Err(MultiplexerAccessPointPacketProcessingFunctionError::InvalidPacketVersionNumber);
    }

    if multiplexer_access_point_packet_request.packet.buffer.len() > packet_transfer.maximum_packet_length {
        return Err(MultiplexerAccessPointPacketProcessingFunctionError::InvalidPacketLength);
    }

    let maximum_user_data_length = match virtual_channel_generation.maximum_user_data_length(&multiplexer_access_point_packet_request.global_virtual_channel_identifier, Some(multiplexer_access_point_packet_request.multiplexer_access_point_identifier)) {
        Ok(maximum_user_data_length) => maximum_user_data_length,
        Err(virtual_channel_generation_function_error) => return Err(MultiplexerAccessPointPacketProcessingFunctionError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
    };

    let packet_length = multiplexer_access_point_packet_request.packet.buffer.len();

    if packet_length > maximum_user_data_length && (multiplexer_access_point_channel.segmentation == Segmentation::Prohibited || maximum_user_data_length == 0) {
        return Err(MultiplexerAccessPointPacketProcessingFunctionError::SegmentationProhibited);
    }

    Ok(maximum_user_data_length)
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::Segmentation;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunctionError;
    use crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function_async;
    use crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function_sync;
    use crate::function::test::Loopback;
    use crate::function::test::block_on;
    use crate::function::test::multiplexer_access_point_channels;
    use crate::function::test::segment_header;
    use crate::function::test::space_packet;
    use crate::function::test::transfer_frames;
    use crate::function::test::virtual_channel_generation;
    use crate::function::test::virtual_channels;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::service::ServiceType;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service_data_unit::packet::packet::Packet;

    fn request(packet: &[u8], multiplexer_access_point_identifier: u8, packet_version_number: u8) -> MultiplexerAccessPointPacketRequest<'_, TestParameters> {
        match MultiplexerAccessPointPacketRequest::new(Packet::new(packet), global_virtual_channel_identifier(0x2A, 1), multiplexer_access_point_identifier, packet_version_number, 1, ServiceType::SequenceControlled) {
            Ok(request) => request,
            Err(service_error) => panic!("{:?}", service_error),
        }
    }

    #[test]
    fn segments_packets() {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut virtual_channel_generation = virtual_channel_generation(&master_channels, &virtual_channels, &multiplexer_access_point_channels, &mut transfer_frame_buffer);
        let mut loopback = Loopback::new();
        let segmented_packet = space_packet::<64>(0x11);
        let unsegmented_packet = space_packet::<10>(0x22);
        let oversized_packet = space_packet::<65>(0x33);

        assert_eq!(multiplexer_access_point_packet_processing_function_sync(&mut virtual_channel_generation, &request(&unsegmented_packet, 5, 0), &mut loopback), Ok(()));
        assert_eq!(multiplexer_access_point_packet_processing_function_sync(&mut virtual_channel_generation, &request(&segmented_packet, 5, 0), &mut loopback), Ok(()));
        assert_eq!(block_on(multiplexer_access_point_packet_processing_function_async(&mut virtual_channel_generation, &request(&unsegmented_packet, 5, 0), &mut loopback)), Ok(()));
        assert_eq!(multiplexer_access_point_packet_processing_function_sync(&mut virtual_channel_generation, &request(&oversized_packet, 5, 0), &mut loopback), Err(MultiplexerAccessPointPacketProcessingFunctionError::InvalidPacketLength));
        assert_eq!(multiplexer_access_point_packet_processing_function_sync(&mut virtual_channel_generation, &request(&unsegmented_packet, 5, 1), &mut loopback), Err(MultiplexerAccessPointPacketProcessingFunctionError::InvalidPacketVersionNumber));
        assert_eq!(multiplexer_access_point_packet_processing_function_sync(&mut virtual_channel_generation, &request(&unsegmented_packet, 6, 0), &mut loopback), Err(MultiplexerAccessPointPacketProcessingFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(multiplexer_access_point_packet_processing_function_sync(&mut virtual_channel_generation, &request(&unsegmented_packet, 7, 0), &mut loopback), Err(MultiplexerAccessPointPacketProcessingFunctionError::UnmanagedServiceAccessPoint));

        let segment_headers = [SequenceFlags::NoSegmentation, SequenceFlags::FirstPortion, SequenceFlags::ContinuingPortion, SequenceFlags::LastPortion, SequenceFlags::NoSegmentation];

        assert_eq!(transfer_frames(&mut loopback).count(), segment_headers.len());

        for (transfer_frame, sequence_flags) in transfer_frames(&mut loopback).zip(segment_headers) {
            assert_eq!(segment_header(transfer_frame), Some((sequence_flags, 5)));
        }
    }

    #[test]
    fn rejects_segmentation_when_prohibited() {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let mut multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut loopback = Loopback::new();
        let packet = space_packet::<40>(0x11);

        multiplexer_access_point_channels[0].segmentation = Segmentation::Prohibited;

        let mut virtual_channel_generation = virtual_channel_generation(&master_channels, &virtual_channels, &multiplexer_access_point_channels, &mut transfer_frame_buffer);

        assert_eq!(multiplexer_access_point_packet_processing_function_sync(&mut virtual_channel_generation, &request(&packet, 5, 0), &mut loopback), Err(MultiplexerAccessPointPacketProcessingFunctionError::SegmentationProhibited));
        assert_eq!(block_on(multiplexer_access_point_packet_processing_function_async(&mut virtual_channel_generation, &request(&packet, 5, 0), &mut loopback)), Err(MultiplexerAccessPointPacketProcessingFunctionError::SegmentationProhibited));
        assert_eq!(loopback.count, 0);
    }
}
