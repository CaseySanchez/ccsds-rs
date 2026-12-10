use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::ChannelCodingRequest;
use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;

pub use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;

/// CCSDS 232.0-B-4 - 4.3.6 Virtual Channel Multiplexing Function
pub struct VirtualChannelMultiplexingFunction<'c, 'b> {
    pub master_channels: &'c [MasterChannelManagedParameters<'c>],
    pub all_frames_generation: AllFramesGenerationFunction<'c>,
    transfer_frame_buffer: &'b mut [u8],
}

impl<'c, 'b> VirtualChannelMultiplexingFunction<'c, 'b> {
    /// CCSDS 232.0-B-4 - 4.3.6 Virtual Channel Multiplexing Function
    pub fn new<SenderError>(all_frames_generation: AllFramesGenerationFunction<'c>, master_channels: &'c [MasterChannelManagedParameters<'c>], transfer_frame_buffer: &'b mut [u8]) -> Result<Self, VirtualChannelMultiplexingFunctionError<SenderError>> {
        for master_channel in master_channels {
            if let Err(managed_parameters_error) = master_channel.validate() {
                return Err(VirtualChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        if transfer_frame_buffer.len() < all_frames_generation.physical_channel.maximum_transfer_frame_length {
            return Err(VirtualChannelMultiplexingFunctionError::TransferFrameBufferTooSmall);
        }

        Ok(Self { master_channels, all_frames_generation, transfer_frame_buffer })
    }

    /// CCSDS 232.0-B-4 - 3.7.3.2 VCF.request
    pub fn virtual_channel_frame_request_sync<Sender, SenderError>(&mut self, virtual_channel_frame_request: &VirtualChannelFrameRequest<'_>, sender: &mut Sender) -> Result<(), VirtualChannelMultiplexingFunctionError<SenderError>>
    where
        Sender: for<'a> SyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        let transfer_frame_length = match self.virtual_channel_multiplexing(virtual_channel_frame_request) {
            Ok(transfer_frame_length) => transfer_frame_length,
            Err(virtual_channel_multiplexing_function_error) => return Err(virtual_channel_multiplexing_function_error),
        };

        let transfer_frame_start = 0usize;
        let transfer_frame_end = transfer_frame_length;

        match self.all_frames_generation.all_frames_generation_sync(&mut self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end], None, sender) {
            Ok(()) => Ok(()),
            Err(all_frames_generation_function_error) => Err(VirtualChannelMultiplexingFunctionError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 3.7.3.2 VCF.request
    pub async fn virtual_channel_frame_request_async<Sender, SenderError>(&mut self, virtual_channel_frame_request: &VirtualChannelFrameRequest<'_>, sender: &mut Sender) -> Result<(), VirtualChannelMultiplexingFunctionError<SenderError>>
    where
        Sender: for<'a> AsyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        let transfer_frame_length = match self.virtual_channel_multiplexing(virtual_channel_frame_request) {
            Ok(transfer_frame_length) => transfer_frame_length,
            Err(virtual_channel_multiplexing_function_error) => return Err(virtual_channel_multiplexing_function_error),
        };

        let transfer_frame_start = 0usize;
        let transfer_frame_end = transfer_frame_length;

        match self.all_frames_generation.all_frames_generation_async(&mut self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end], None, sender).await {
            Ok(()) => Ok(()),
            Err(all_frames_generation_function_error) => Err(VirtualChannelMultiplexingFunctionError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.6.2 Virtual Channel Multiplexing Function
    fn virtual_channel_multiplexing<SenderError>(&mut self, virtual_channel_frame_request: &VirtualChannelFrameRequest<'_>) -> Result<usize, VirtualChannelMultiplexingFunctionError<SenderError>> {
        let transfer_frame = virtual_channel_frame_request.frame.buffer;

        let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, self.all_frames_generation.physical_channel.presence_of_frame_error_control) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(tc_transfer_frame_error) => return Err(VirtualChannelMultiplexingFunctionError::TcTransferFrameError(tc_transfer_frame_error)),
        };

        if let Err(tc_transfer_frame_error) = tc_transfer_frame.validate() {
            return Err(VirtualChannelMultiplexingFunctionError::TcTransferFrameError(tc_transfer_frame_error));
        }

        let global_virtual_channel_identifier = virtual_channel_frame_request.global_virtual_channel_identifier;

        if GlobalVirtualChannelIdentifier::from_transfer_frame_primary_header(&tc_transfer_frame.transfer_frame_primary_header) != global_virtual_channel_identifier || global_virtual_channel_identifier.master_channel_identifier.transfer_frame_version_number != self.all_frames_generation.physical_channel.transfer_frame_version_number {
            return Err(VirtualChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint);
        }

        let master_channel = match self.master_channels.iter().find(|master_channel| master_channel.matches(&global_virtual_channel_identifier.master_channel_identifier) && master_channel.valid_virtual_channel_identifiers.contains(&global_virtual_channel_identifier.virtual_channel_identifier)) {
            Some(master_channel) => master_channel,
            None => return Err(VirtualChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint),
        };

        if transfer_frame.len() > master_channel.maximum_transfer_frame_length || transfer_frame.len() > self.transfer_frame_buffer.len() {
            return Err(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength);
        }

        let transfer_frame_start = 0usize;
        let transfer_frame_end = transfer_frame.len();

        self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end].copy_from_slice(transfer_frame);

        Ok(transfer_frame_end)
    }
}

#[cfg(test)]
mod test {
    use core::convert::Infallible;

    use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::test::Loopback;
    use crate::function::test::block_on;
    use crate::function::test::transfer_frames;
    use crate::function::test::virtual_channel_frame;
    use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
    use crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;

    fn frame_error_control_field_decoding_procedure(transfer_frame: &[u8]) -> u16 {
        match TcTransferFrame::new(transfer_frame, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame.frame_error_control_field_decoding_procedure(),
            Err(_) => panic!("invalid tc transfer frame"),
        }
    }

    fn all_frames_generation() -> AllFramesGenerationFunction<'static> {
        match AllFramesGenerationFunction::new::<Infallible>(physical_channel(true)) {
            Ok(all_frames_generation) => all_frames_generation,
            Err(all_frames_generation_function_error) => panic!("{:?}", all_frames_generation_function_error),
        }
    }

    fn request(transfer_frame: &[u8], virtual_channel_identifier: u8) -> VirtualChannelFrameRequest<'_> {
        match TcTransferFrame::new(transfer_frame, true) {
            Ok(frame) => VirtualChannelFrameRequest { frame, global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, virtual_channel_identifier) },
            Err(tc_transfer_frame_error) => panic!("{:?}", tc_transfer_frame_error),
        }
    }

    #[test]
    fn multiplexes_virtual_channel_frames() {
        let master_channels = [master_channel()];
        let mut short_buffer = [0u8; 16];
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut loopback = Loopback::new();
        let managed_transfer_frame = virtual_channel_frame(4);
        let unmanaged_transfer_frame = virtual_channel_frame(9);

        assert_eq!(VirtualChannelMultiplexingFunction::new::<Infallible>(all_frames_generation(), &master_channels, &mut short_buffer).err(), Some(VirtualChannelMultiplexingFunctionError::TransferFrameBufferTooSmall));

        let mut virtual_channel_multiplexing = match VirtualChannelMultiplexingFunction::new::<Infallible>(all_frames_generation(), &master_channels, &mut transfer_frame_buffer) {
            Ok(virtual_channel_multiplexing) => virtual_channel_multiplexing,
            Err(virtual_channel_multiplexing_function_error) => panic!("{:?}", virtual_channel_multiplexing_function_error),
        };

        assert_eq!(virtual_channel_multiplexing.virtual_channel_frame_request_sync(&request(&managed_transfer_frame, 4), &mut loopback), Ok(()));
        assert_eq!(block_on(virtual_channel_multiplexing.virtual_channel_frame_request_async(&request(&managed_transfer_frame, 4), &mut loopback)), Ok(()));
        assert_eq!(virtual_channel_multiplexing.virtual_channel_frame_request_sync(&request(&managed_transfer_frame, 3), &mut loopback), Err(VirtualChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(virtual_channel_multiplexing.virtual_channel_frame_request_sync(&request(&unmanaged_transfer_frame, 9), &mut loopback), Err(VirtualChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(loopback.repetitions[0], None);

        for transfer_frame in transfer_frames(&mut loopback) {
            assert_eq!(frame_error_control_field_decoding_procedure(transfer_frame), 0);
        }
    }
}
