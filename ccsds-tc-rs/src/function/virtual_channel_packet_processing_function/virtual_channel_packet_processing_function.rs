use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::ApplySecurity;
use crate::function::ChannelCodingRequest;
use crate::function::FrameOperationProcedure;
use crate::function::managed_parameters::PresenceOfSegmentHeader;
use crate::function::managed_parameters::VirtualChannelDataFieldContent;
use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::FrameDataUnitRequest;
use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
use crate::service::TcSpaceDataLinkProtocolParameters;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

pub use crate::function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunctionError;

type ProcessingError<FrameOperation, Parameters, Security, SenderError> = VirtualChannelPacketProcessingFunctionError<<FrameOperation as FrameOperationProcedure<Parameters>>::Error, <Security as ApplySecurity>::Error, SenderError>;

/// CCSDS 232.0-B-4 - 4.3.4 VC Packet Processing Function
pub fn virtual_channel_packet_processing_function_sync<Parameters, FrameOperation, Security, Sender, SenderError>(virtual_channel_generation: &mut VirtualChannelGenerationFunction<'_, '_, Parameters, FrameOperation, Security>, virtual_channel_packet_request: &VirtualChannelPacketRequest<'_, Parameters>, sender: &mut Sender) -> Result<(), ProcessingError<FrameOperation, Parameters, Security, SenderError>>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    FrameOperation: FrameOperationProcedure<Parameters>,
    Security: ApplySecurity,
    Sender: for<'a> SyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
{
    let frame_data_unit_request = match frame_data_unit_request(virtual_channel_generation, virtual_channel_packet_request) {
        Ok(frame_data_unit_request) => frame_data_unit_request,
        Err(virtual_channel_packet_processing_function_error) => return Err(virtual_channel_packet_processing_function_error),
    };

    match virtual_channel_generation.frame_data_unit_sync(&frame_data_unit_request, sender) {
        Ok(()) => Ok(()),
        Err(virtual_channel_generation_function_error) => Err(VirtualChannelPacketProcessingFunctionError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
    }
}

/// CCSDS 232.0-B-4 - 4.3.4 VC Packet Processing Function
pub async fn virtual_channel_packet_processing_function_async<Parameters, FrameOperation, Security, Sender, SenderError>(virtual_channel_generation: &mut VirtualChannelGenerationFunction<'_, '_, Parameters, FrameOperation, Security>, virtual_channel_packet_request: &VirtualChannelPacketRequest<'_, Parameters>, sender: &mut Sender) -> Result<(), ProcessingError<FrameOperation, Parameters, Security, SenderError>>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    FrameOperation: FrameOperationProcedure<Parameters>,
    Security: ApplySecurity,
    Sender: for<'a> AsyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
{
    let frame_data_unit_request = match frame_data_unit_request(virtual_channel_generation, virtual_channel_packet_request) {
        Ok(frame_data_unit_request) => frame_data_unit_request,
        Err(virtual_channel_packet_processing_function_error) => return Err(virtual_channel_packet_processing_function_error),
    };

    match virtual_channel_generation.frame_data_unit_async(&frame_data_unit_request, sender).await {
        Ok(()) => Ok(()),
        Err(virtual_channel_generation_function_error) => Err(VirtualChannelPacketProcessingFunctionError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
    }
}

/// CCSDS 232.0-B-4 - 4.3.4 VC Packet Processing Function
fn frame_data_unit_request<'r, Parameters, FrameOperation, Security, SenderError>(virtual_channel_generation: &VirtualChannelGenerationFunction<'_, '_, Parameters, FrameOperation, Security>, virtual_channel_packet_request: &'r VirtualChannelPacketRequest<'_, Parameters>) -> Result<FrameDataUnitRequest<'r, Parameters>, ProcessingError<FrameOperation, Parameters, Security, SenderError>>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    FrameOperation: FrameOperationProcedure<Parameters>,
    Security: ApplySecurity,
{
    let packet_transfer = match virtual_channel_generation.virtual_channel(&virtual_channel_packet_request.global_virtual_channel_identifier) {
        Some(virtual_channel) => match virtual_channel.presence_of_segment_header {
            PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::Packets { packet_transfer, .. }, .. } => packet_transfer,
            _ => return Err(VirtualChannelPacketProcessingFunctionError::UnmanagedServiceAccessPoint),
        },
        None => return Err(VirtualChannelPacketProcessingFunctionError::UnmanagedServiceAccessPoint),
    };

    if !packet_transfer.valid_packet_version_numbers.contains(&virtual_channel_packet_request.packet_version_number) {
        return Err(VirtualChannelPacketProcessingFunctionError::InvalidPacketVersionNumber);
    }

    if virtual_channel_packet_request.packet.buffer.len() > packet_transfer.maximum_packet_length {
        return Err(VirtualChannelPacketProcessingFunctionError::InvalidPacketLength);
    }

    Ok(FrameDataUnitRequest {
        global_virtual_channel_identifier: virtual_channel_packet_request.global_virtual_channel_identifier,
        segment_header: None,
        user_data: virtual_channel_packet_request.packet.buffer,
        service_type: virtual_channel_packet_request.service_type,
        service_data_unit_identifier: Some(&virtual_channel_packet_request.service_data_unit_identifier),
    })
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::test::Loopback;
    use crate::function::test::block_on;
    use crate::function::test::multiplexer_access_point_channels;
    use crate::function::test::space_packet;
    use crate::function::test::transfer_frames;
    use crate::function::test::virtual_channel_generation;
    use crate::function::test::virtual_channels;
    use crate::function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunctionError;
    use crate::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function_async;
    use crate::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function_sync;
    use crate::service::ServiceType;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
    use crate::service_data_unit::packet::packet::Packet;

    fn request(packet: &[u8], virtual_channel_identifier: u8, packet_version_number: u8) -> VirtualChannelPacketRequest<'_, TestParameters> {
        VirtualChannelPacketRequest { packet: Packet::new(packet), global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, virtual_channel_identifier), packet_version_number, service_data_unit_identifier: 1, service_type: ServiceType::SequenceControlled }
    }

    #[test]
    fn transfers_packets() {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut virtual_channel_generation = virtual_channel_generation(&master_channels, &virtual_channels, &multiplexer_access_point_channels, &mut transfer_frame_buffer);
        let mut loopback = Loopback::new();
        let packet = space_packet::<12>(0x33);
        let oversized_packet = space_packet::<65>(0x33);
        let user_data_start = 5usize;
        let user_data_end = user_data_start + packet.len();

        assert_eq!(virtual_channel_packet_processing_function_sync(&mut virtual_channel_generation, &request(&packet, 2, 0), &mut loopback), Ok(()));
        assert_eq!(block_on(virtual_channel_packet_processing_function_async(&mut virtual_channel_generation, &request(&packet, 2, 0), &mut loopback)), Ok(()));
        assert_eq!(virtual_channel_packet_processing_function_sync(&mut virtual_channel_generation, &request(&packet, 2, 1), &mut loopback), Err(VirtualChannelPacketProcessingFunctionError::InvalidPacketVersionNumber));
        assert_eq!(virtual_channel_packet_processing_function_sync(&mut virtual_channel_generation, &request(&oversized_packet, 2, 0), &mut loopback), Err(VirtualChannelPacketProcessingFunctionError::InvalidPacketLength));
        assert_eq!(virtual_channel_packet_processing_function_sync(&mut virtual_channel_generation, &request(&packet, 3, 0), &mut loopback), Err(VirtualChannelPacketProcessingFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(virtual_channel_packet_processing_function_sync(&mut virtual_channel_generation, &request(&packet, 9, 0), &mut loopback), Err(VirtualChannelPacketProcessingFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(transfer_frames(&mut loopback).count(), 2);

        for transfer_frame in transfer_frames(&mut loopback) {
            assert_eq!(&transfer_frame[user_data_start..user_data_end], &packet);
        }
    }
}
