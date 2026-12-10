use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::ChannelCodingRequest;
use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::service::MasterChannelIdentifier;
use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;

pub use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;

/// CCSDS 232.0-B-4 - 4.3.7 Master Channel Multiplexing Function
pub struct MasterChannelMultiplexingFunction<'c, 'b> {
    pub all_frames_generation: AllFramesGenerationFunction<'c>,
    transfer_frame_buffer: &'b mut [u8],
}

impl<'c, 'b> MasterChannelMultiplexingFunction<'c, 'b> {
    /// CCSDS 232.0-B-4 - 4.3.7 Master Channel Multiplexing Function
    pub fn new<SenderError>(all_frames_generation: AllFramesGenerationFunction<'c>, transfer_frame_buffer: &'b mut [u8]) -> Result<Self, MasterChannelMultiplexingFunctionError<SenderError>> {
        if let Err(managed_parameters_error) = all_frames_generation.physical_channel.validate() {
            return Err(MasterChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if transfer_frame_buffer.len() < all_frames_generation.physical_channel.maximum_transfer_frame_length {
            return Err(MasterChannelMultiplexingFunctionError::TransferFrameBufferTooSmall);
        }

        Ok(Self { all_frames_generation, transfer_frame_buffer })
    }

    /// CCSDS 232.0-B-4 - 3.8.3.2 MCF.request
    pub fn master_channel_frame_request_sync<Sender, SenderError>(&mut self, master_channel_frame_request: &MasterChannelFrameRequest<'_>, sender: &mut Sender) -> Result<(), MasterChannelMultiplexingFunctionError<SenderError>>
    where
        Sender: for<'a> SyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        let transfer_frame_length = match self.master_channel_multiplexing(master_channel_frame_request) {
            Ok(transfer_frame_length) => transfer_frame_length,
            Err(master_channel_multiplexing_function_error) => return Err(master_channel_multiplexing_function_error),
        };

        let transfer_frame_start = 0usize;
        let transfer_frame_end = transfer_frame_length;

        match self.all_frames_generation.all_frames_generation_sync(&mut self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end], None, sender) {
            Ok(()) => Ok(()),
            Err(all_frames_generation_function_error) => Err(MasterChannelMultiplexingFunctionError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 3.8.3.2 MCF.request
    pub async fn master_channel_frame_request_async<Sender, SenderError>(&mut self, master_channel_frame_request: &MasterChannelFrameRequest<'_>, sender: &mut Sender) -> Result<(), MasterChannelMultiplexingFunctionError<SenderError>>
    where
        Sender: for<'a> AsyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        let transfer_frame_length = match self.master_channel_multiplexing(master_channel_frame_request) {
            Ok(transfer_frame_length) => transfer_frame_length,
            Err(master_channel_multiplexing_function_error) => return Err(master_channel_multiplexing_function_error),
        };

        let transfer_frame_start = 0usize;
        let transfer_frame_end = transfer_frame_length;

        match self.all_frames_generation.all_frames_generation_async(&mut self.transfer_frame_buffer[transfer_frame_start..transfer_frame_end], None, sender).await {
            Ok(()) => Ok(()),
            Err(all_frames_generation_function_error) => Err(MasterChannelMultiplexingFunctionError::AllFramesGenerationFunctionError(all_frames_generation_function_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.7.2 Master Channel Multiplexing Function
    fn master_channel_multiplexing<SenderError>(&mut self, master_channel_frame_request: &MasterChannelFrameRequest<'_>) -> Result<usize, MasterChannelMultiplexingFunctionError<SenderError>> {
        let transfer_frame = master_channel_frame_request.frame.buffer;
        let physical_channel = &self.all_frames_generation.physical_channel;

        let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, physical_channel.presence_of_frame_error_control) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(tc_transfer_frame_error) => return Err(MasterChannelMultiplexingFunctionError::TcTransferFrameError(tc_transfer_frame_error)),
        };

        if let Err(tc_transfer_frame_error) = tc_transfer_frame.validate() {
            return Err(MasterChannelMultiplexingFunctionError::TcTransferFrameError(tc_transfer_frame_error));
        }

        let master_channel_identifier = MasterChannelIdentifier {
            transfer_frame_version_number: tc_transfer_frame.transfer_frame_primary_header.transfer_frame_version_number(),
            spacecraft_identifier: tc_transfer_frame.transfer_frame_primary_header.spacecraft_identifier(),
        };

        if master_channel_identifier != master_channel_frame_request.master_channel_identifier || master_channel_identifier.transfer_frame_version_number != physical_channel.transfer_frame_version_number || !physical_channel.valid_spacecraft_identifiers.contains(&master_channel_identifier.spacecraft_identifier) {
            return Err(MasterChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint);
        }

        if transfer_frame.len() > self.transfer_frame_buffer.len() {
            return Err(MasterChannelMultiplexingFunctionError::InvalidTransferFrameLength);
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
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;
    use crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction;
    use crate::function::test::Loopback;
    use crate::function::test::block_on;
    use crate::function::test::transfer_frames;
    use crate::function::test::virtual_channel_frame;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
    use crate::service::MasterChannelIdentifier;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;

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

    fn request(transfer_frame: &[u8], spacecraft_identifier: u16) -> MasterChannelFrameRequest<'_> {
        match TcTransferFrame::new(transfer_frame, true) {
            Ok(frame) => MasterChannelFrameRequest { frame, master_channel_identifier: MasterChannelIdentifier { transfer_frame_version_number: 0, spacecraft_identifier } },
            Err(tc_transfer_frame_error) => panic!("{:?}", tc_transfer_frame_error),
        }
    }

    #[test]
    fn multiplexes_master_channel_frames() {
        let mut short_buffer = [0u8; 16];
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut loopback = Loopback::new();
        let transfer_frame = virtual_channel_frame(1);
        let mut unmanaged_transfer_frame = transfer_frame;

        unmanaged_transfer_frame[1] = 0x2B;

        assert_eq!(MasterChannelMultiplexingFunction::new::<Infallible>(all_frames_generation(), &mut short_buffer).err(), Some(MasterChannelMultiplexingFunctionError::TransferFrameBufferTooSmall));

        let mut master_channel_multiplexing = match MasterChannelMultiplexingFunction::new::<Infallible>(all_frames_generation(), &mut transfer_frame_buffer) {
            Ok(master_channel_multiplexing) => master_channel_multiplexing,
            Err(master_channel_multiplexing_function_error) => panic!("{:?}", master_channel_multiplexing_function_error),
        };

        assert_eq!(master_channel_multiplexing.master_channel_frame_request_sync(&request(&transfer_frame, 0x2A), &mut loopback), Ok(()));
        assert_eq!(block_on(master_channel_multiplexing.master_channel_frame_request_async(&request(&transfer_frame, 0x2A), &mut loopback)), Ok(()));
        assert_eq!(master_channel_multiplexing.master_channel_frame_request_sync(&request(&transfer_frame, 0x2B), &mut loopback), Err(MasterChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(master_channel_multiplexing.master_channel_frame_request_sync(&request(&unmanaged_transfer_frame, 0x2B), &mut loopback), Err(MasterChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(transfer_frames(&mut loopback).count(), 2);

        for transfer_frame in transfer_frames(&mut loopback) {
            assert_eq!(frame_error_control_field_decoding_procedure(transfer_frame), 0);
        }
    }
}
