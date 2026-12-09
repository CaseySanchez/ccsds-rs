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
use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;

pub use crate::function::multiplexer_access_point_generation_function::MultiplexerAccessPointGenerationFunctionError;

type GenerationError<FrameOperation, Parameters, Security, SenderError> = MultiplexerAccessPointGenerationFunctionError<<FrameOperation as FrameOperationProcedure<Parameters>>::Error, <Security as ApplySecurity>::Error, SenderError>;

/// CCSDS 232.0-B-4 - 4.3.2 MAP Generation Function
pub fn multiplexer_access_point_generation_function_sync<Parameters, FrameOperation, Security, Sender, SenderError>(virtual_channel_generation: &mut VirtualChannelGenerationFunction<'_, '_, Parameters, FrameOperation, Security>, multiplexer_access_point_access_request: &MultiplexerAccessPointAccessRequest<'_, Parameters>, sender: &mut Sender) -> Result<(), GenerationError<FrameOperation, Parameters, Security, SenderError>>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    FrameOperation: FrameOperationProcedure<Parameters>,
    Security: ApplySecurity,
    Sender: for<'a> SyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
{
    let maximum_user_data_length = match maximum_user_data_length(virtual_channel_generation, multiplexer_access_point_access_request) {
        Ok(maximum_user_data_length) => maximum_user_data_length,
        Err(multiplexer_access_point_generation_function_error) => return Err(multiplexer_access_point_generation_function_error),
    };

    for (sequence_flags, user_data) in Segments::new(multiplexer_access_point_access_request.multiplexer_access_point_service_data_unit.buffer, maximum_user_data_length) {
        let frame_data_unit_request = frame_data_unit_request(multiplexer_access_point_access_request, SegmentHeaderParameters { sequence_flags, multiplexer_access_point_identifier: multiplexer_access_point_access_request.multiplexer_access_point_identifier }, user_data);

        if let Err(virtual_channel_generation_function_error) = virtual_channel_generation.frame_data_unit_sync(&frame_data_unit_request, sender) {
            return Err(MultiplexerAccessPointGenerationFunctionError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error));
        }
    }

    Ok(())
}

/// CCSDS 232.0-B-4 - 4.3.2 MAP Generation Function
pub async fn multiplexer_access_point_generation_function_async<Parameters, FrameOperation, Security, Sender, SenderError>(virtual_channel_generation: &mut VirtualChannelGenerationFunction<'_, '_, Parameters, FrameOperation, Security>, multiplexer_access_point_access_request: &MultiplexerAccessPointAccessRequest<'_, Parameters>, sender: &mut Sender) -> Result<(), GenerationError<FrameOperation, Parameters, Security, SenderError>>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    FrameOperation: FrameOperationProcedure<Parameters>,
    Security: ApplySecurity,
    Sender: for<'a> AsyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
{
    let maximum_user_data_length = match maximum_user_data_length(virtual_channel_generation, multiplexer_access_point_access_request) {
        Ok(maximum_user_data_length) => maximum_user_data_length,
        Err(multiplexer_access_point_generation_function_error) => return Err(multiplexer_access_point_generation_function_error),
    };

    for (sequence_flags, user_data) in Segments::new(multiplexer_access_point_access_request.multiplexer_access_point_service_data_unit.buffer, maximum_user_data_length) {
        let frame_data_unit_request = frame_data_unit_request(multiplexer_access_point_access_request, SegmentHeaderParameters { sequence_flags, multiplexer_access_point_identifier: multiplexer_access_point_access_request.multiplexer_access_point_identifier }, user_data);

        if let Err(virtual_channel_generation_function_error) = virtual_channel_generation.frame_data_unit_async(&frame_data_unit_request, sender).await {
            return Err(MultiplexerAccessPointGenerationFunctionError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error));
        }
    }

    Ok(())
}

/// CCSDS 232.0-B-4 - 4.3.2 MAP Generation Function
fn frame_data_unit_request<'r, Parameters: TcSpaceDataLinkProtocolParameters>(multiplexer_access_point_access_request: &'r MultiplexerAccessPointAccessRequest<'_, Parameters>, segment_header: SegmentHeaderParameters, user_data: &'r [u8]) -> FrameDataUnitRequest<'r, Parameters> {
    FrameDataUnitRequest {
        global_virtual_channel_identifier: multiplexer_access_point_access_request.global_virtual_channel_identifier,
        segment_header: Some(segment_header),
        user_data,
        service_type: multiplexer_access_point_access_request.service_type,
        service_data_unit_identifier: Some(&multiplexer_access_point_access_request.service_data_unit_identifier),
    }
}

/// CCSDS 232.0-B-4 - 4.3.2 MAP Generation Function
fn maximum_user_data_length<Parameters, FrameOperation, Security, SenderError>(virtual_channel_generation: &VirtualChannelGenerationFunction<'_, '_, Parameters, FrameOperation, Security>, multiplexer_access_point_access_request: &MultiplexerAccessPointAccessRequest<'_, Parameters>) -> Result<usize, GenerationError<FrameOperation, Parameters, Security, SenderError>>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    FrameOperation: FrameOperationProcedure<Parameters>,
    Security: ApplySecurity,
{
    let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier {
        global_virtual_channel_identifier: multiplexer_access_point_access_request.global_virtual_channel_identifier,
        multiplexer_access_point_identifier: multiplexer_access_point_access_request.multiplexer_access_point_identifier,
    };

    let multiplexer_access_point_channel = match virtual_channel_generation.multiplexer_access_point_channel(&global_multiplexer_access_point_identifier) {
        Some(multiplexer_access_point_channel) => multiplexer_access_point_channel,
        None => return Err(MultiplexerAccessPointGenerationFunctionError::UnmanagedServiceAccessPoint),
    };

    if multiplexer_access_point_channel.data_field_content != MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit {
        return Err(MultiplexerAccessPointGenerationFunctionError::UnmanagedServiceAccessPoint);
    }

    let maximum_user_data_length = match virtual_channel_generation.maximum_user_data_length(&multiplexer_access_point_access_request.global_virtual_channel_identifier, Some(multiplexer_access_point_access_request.multiplexer_access_point_identifier)) {
        Ok(maximum_user_data_length) => maximum_user_data_length,
        Err(virtual_channel_generation_function_error) => return Err(MultiplexerAccessPointGenerationFunctionError::VirtualChannelGenerationFunctionError(virtual_channel_generation_function_error)),
    };

    let multiplexer_access_point_service_data_unit_length = multiplexer_access_point_access_request.multiplexer_access_point_service_data_unit.buffer.len();

    match multiplexer_access_point_channel.segmentation {
        Segmentation::Permitted { maximum_multiplexer_access_point_service_data_unit_length } => {
            if multiplexer_access_point_service_data_unit_length > maximum_multiplexer_access_point_service_data_unit_length {
                return Err(MultiplexerAccessPointGenerationFunctionError::InvalidMultiplexerAccessPointServiceDataUnitLength);
            }

            if multiplexer_access_point_service_data_unit_length > maximum_user_data_length && maximum_user_data_length == 0 {
                return Err(MultiplexerAccessPointGenerationFunctionError::SegmentationProhibited);
            }
        },
        Segmentation::Prohibited => {
            if multiplexer_access_point_service_data_unit_length > maximum_user_data_length {
                return Err(MultiplexerAccessPointGenerationFunctionError::SegmentationProhibited);
            }
        },
    }

    Ok(maximum_user_data_length)
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::Segmentation;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::multiplexer_access_point_generation_function::MultiplexerAccessPointGenerationFunctionError;
    use crate::function::multiplexer_access_point_generation_function::multiplexer_access_point_generation_function::multiplexer_access_point_generation_function_async;
    use crate::function::multiplexer_access_point_generation_function::multiplexer_access_point_generation_function::multiplexer_access_point_generation_function_sync;
    use crate::function::test::Loopback;
    use crate::function::test::block_on;
    use crate::function::test::multiplexer_access_point_channels;
    use crate::function::test::segment_header;
    use crate::function::test::transfer_frames;
    use crate::function::test::virtual_channel_generation;
    use crate::function::test::virtual_channels;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::service::ServiceType;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service_data_unit::multiplexer_access_point_service_data_unit::multiplexer_access_point_service_data_unit::MultiplexerAccessPointServiceDataUnit;

    fn request(multiplexer_access_point_service_data_unit: &[u8], multiplexer_access_point_identifier: u8) -> MultiplexerAccessPointAccessRequest<'_, TestParameters> {
        match MultiplexerAccessPointAccessRequest::new(MultiplexerAccessPointServiceDataUnit::new(multiplexer_access_point_service_data_unit), global_virtual_channel_identifier(0x2A, 1), multiplexer_access_point_identifier, 1, ServiceType::SequenceControlled) {
            Ok(request) => request,
            Err(service_error) => panic!("{:?}", service_error),
        }
    }

    #[test]
    fn segments_multiplexer_access_point_service_data_units() {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut virtual_channel_generation = virtual_channel_generation(&master_channels, &virtual_channels, &multiplexer_access_point_channels, &mut transfer_frame_buffer);
        let mut loopback = Loopback::new();

        assert_eq!(multiplexer_access_point_generation_function_sync(&mut virtual_channel_generation, &request(&[0x44; 15], 6), &mut loopback), Ok(()));
        assert_eq!(block_on(multiplexer_access_point_generation_function_async(&mut virtual_channel_generation, &request(&[0x55; 20], 6), &mut loopback)), Ok(()));
        assert_eq!(multiplexer_access_point_generation_function_sync(&mut virtual_channel_generation, &request(&[0x66; 65], 6), &mut loopback), Err(MultiplexerAccessPointGenerationFunctionError::InvalidMultiplexerAccessPointServiceDataUnitLength));
        assert_eq!(multiplexer_access_point_generation_function_sync(&mut virtual_channel_generation, &request(&[0x77; 4], 5), &mut loopback), Err(MultiplexerAccessPointGenerationFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(multiplexer_access_point_generation_function_sync(&mut virtual_channel_generation, &request(&[0x77; 4], 7), &mut loopback), Err(MultiplexerAccessPointGenerationFunctionError::UnmanagedServiceAccessPoint));

        let segment_headers = [SequenceFlags::NoSegmentation, SequenceFlags::FirstPortion, SequenceFlags::LastPortion];

        assert_eq!(transfer_frames(&mut loopback).count(), segment_headers.len());

        for (transfer_frame, sequence_flags) in transfer_frames(&mut loopback).zip(segment_headers) {
            assert_eq!(segment_header(transfer_frame), Some((sequence_flags, 6)));
        }
    }

    #[test]
    fn rejects_segmentation_when_prohibited() {
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let mut multiplexer_access_point_channels = multiplexer_access_point_channels();
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut loopback = Loopback::new();

        multiplexer_access_point_channels[1].segmentation = Segmentation::Prohibited;

        let mut virtual_channel_generation = virtual_channel_generation(&master_channels, &virtual_channels, &multiplexer_access_point_channels, &mut transfer_frame_buffer);

        assert_eq!(multiplexer_access_point_generation_function_sync(&mut virtual_channel_generation, &request(&[0x44; 15], 6), &mut loopback), Ok(()));
        assert_eq!(multiplexer_access_point_generation_function_sync(&mut virtual_channel_generation, &request(&[0x44; 16], 6), &mut loopback), Err(MultiplexerAccessPointGenerationFunctionError::SegmentationProhibited));
        assert_eq!(block_on(multiplexer_access_point_generation_function_async(&mut virtual_channel_generation, &request(&[0x44; 16], 6), &mut loopback)), Err(MultiplexerAccessPointGenerationFunctionError::SegmentationProhibited));
        assert_eq!(loopback.count, 1);
    }
}
