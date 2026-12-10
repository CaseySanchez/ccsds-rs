use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::ChannelCodingRequest;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

pub use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;

/// CCSDS 232.0-B-4 - 4.3.8 All Frames Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllFramesGenerationFunction<'c> {
    pub physical_channel: PhysicalChannelManagedParameters<'c>,
}

impl<'c> AllFramesGenerationFunction<'c> {
    /// CCSDS 232.0-B-4 - 4.3.8 All Frames Generation Function
    pub fn new<SenderError>(physical_channel: PhysicalChannelManagedParameters<'c>) -> Result<Self, AllFramesGenerationFunctionError<SenderError>> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(AllFramesGenerationFunctionError::ManagedParametersError(managed_parameters_error));
        }

        Ok(Self { physical_channel })
    }

    /// CCSDS 232.0-B-4 - 4.3.8 All Frames Generation Function
    pub fn all_frames_generation_sync<Sender, SenderError>(&self, transfer_frame: &mut [u8], repetitions: Option<u32>, sender: &mut Sender) -> Result<(), AllFramesGenerationFunctionError<SenderError>>
    where
        Sender: for<'a> SyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        if let Err(all_frames_generation_function_error) = self.error_control_encoding(transfer_frame, repetitions) {
            return Err(all_frames_generation_function_error);
        }

        let channel_coding_request = ChannelCodingRequest { data_unit: transfer_frame, repetitions };

        match sender.send(&channel_coding_request) {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(AllFramesGenerationFunctionError::SenderError(sender_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.8 All Frames Generation Function
    pub async fn all_frames_generation_async<Sender, SenderError>(&self, transfer_frame: &mut [u8], repetitions: Option<u32>, sender: &mut Sender) -> Result<(), AllFramesGenerationFunctionError<SenderError>>
    where
        Sender: for<'a> AsyncSender<ChannelCodingRequest<'a>, Error = SenderError>,
    {
        if let Err(all_frames_generation_function_error) = self.error_control_encoding(transfer_frame, repetitions) {
            return Err(all_frames_generation_function_error);
        }

        let channel_coding_request = ChannelCodingRequest { data_unit: transfer_frame, repetitions };

        match sender.send(&channel_coding_request).await {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(AllFramesGenerationFunctionError::SenderError(sender_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3.8.2 Frame Error Control Field
    fn error_control_encoding<SenderError>(&self, transfer_frame: &mut [u8], repetitions: Option<u32>) -> Result<(), AllFramesGenerationFunctionError<SenderError>> {
        let frame_error_control_field_length = if self.physical_channel.presence_of_frame_error_control { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 };

        if transfer_frame.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + frame_error_control_field_length || transfer_frame.len() > self.physical_channel.maximum_transfer_frame_length || transfer_frame.len() > self.physical_channel.maximum_length_of_data_unit_given_to_the_coding_sublayer {
            return Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength);
        }

        if let Some(repetitions) = repetitions
            && repetitions > self.physical_channel.maximum_value_for_the_repetitions_parameter_to_the_coding_sublayer
        {
            return Err(AllFramesGenerationFunctionError::InvalidRepetitions);
        }

        if self.physical_channel.presence_of_frame_error_control {
            let frame_error_control_field_start = transfer_frame.len() - FRAME_ERROR_CONTROL_FIELD_LENGTH;

            let (encoded, frame_error_control_field) = match transfer_frame.split_at_mut_checked(frame_error_control_field_start) {
                Some(buffers) => buffers,
                None => return Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength),
            };

            let mut frame_error_control_field = match FrameErrorControlFieldMut::new(frame_error_control_field) {
                Ok(frame_error_control_field) => frame_error_control_field,
                Err(_) => return Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength),
            };

            frame_error_control_field.frame_error_control_field_encoding_procedure(encoded);
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use core::convert::Infallible;
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;

    use ccsds_io_rs::async_sender::AsyncSender;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::function::ChannelCodingRequest;
    use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
    use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunctionError;
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;

    fn frame_error_control_field_decoding_procedure(transfer_frame: &[u8]) -> u16 {
        match TcTransferFrame::new(transfer_frame, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame.frame_error_control_field_decoding_procedure(),
            Err(_) => panic!("invalid tc transfer frame"),
        }
    }

    #[derive(Default)]
    struct RecordingSender {
        data_unit: [u8; 16],
        length: usize,
        repetitions: Option<u32>,
    }

    impl RecordingSender {
        fn store(&mut self, channel_coding_request: &ChannelCodingRequest<'_>) {
            let data_unit_start = 0usize;
            let data_unit_end = data_unit_start + channel_coding_request.data_unit.len();

            self.data_unit[data_unit_start..data_unit_end].copy_from_slice(channel_coding_request.data_unit);
            self.length = channel_coding_request.data_unit.len();
            self.repetitions = channel_coding_request.repetitions;
        }
    }

    impl<'a> SyncSender<ChannelCodingRequest<'a>> for RecordingSender {
        type Error = Infallible;

        fn send(&mut self, channel_coding_request: &ChannelCodingRequest<'a>) -> Result<(), Self::Error> {
            self.store(channel_coding_request);

            Ok(())
        }
    }

    impl<'a> AsyncSender<ChannelCodingRequest<'a>> for RecordingSender {
        type Error = Infallible;

        fn send(&mut self, channel_coding_request: &ChannelCodingRequest<'a>) -> impl Future<Output = Result<(), Self::Error>> {
            self.store(channel_coding_request);

            async { Ok(()) }
        }
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        let mut context = Context::from_waker(Waker::noop());

        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
                return output;
            }
        }
    }

    fn all_frames_generation_function(presence_of_frame_error_control: bool) -> AllFramesGenerationFunction<'static> {
        match AllFramesGenerationFunction::new::<Infallible>(physical_channel(presence_of_frame_error_control)) {
            Ok(all_frames_generation_function) => all_frames_generation_function,
            Err(_) => panic!("invalid physical channel"),
        }
    }

    #[test]
    fn encodes_frame_error_control_field_and_delivers_sync() {
        let all_frames_generation_function = all_frames_generation_function(true);
        let mut sender = RecordingSender::default();
        let mut transfer_frame = [0x00, 0x2A, 0x04, 0x07, 0x00, 0xAB, 0x00, 0x00];

        assert_eq!(all_frames_generation_function.all_frames_generation_sync(&mut transfer_frame, Some(2), &mut sender), Ok(()));
        assert_eq!(sender.length, 8);
        assert_eq!(sender.repetitions, Some(2));
        assert_eq!(frame_error_control_field_decoding_procedure(&transfer_frame), 0);
    }

    #[test]
    fn delivers_without_frame_error_control_field_async() {
        let all_frames_generation_function = all_frames_generation_function(false);
        let mut sender = RecordingSender::default();
        let mut transfer_frame = [0x00, 0x2A, 0x04, 0x05, 0x00, 0xAB];

        assert_eq!(block_on(all_frames_generation_function.all_frames_generation_async(&mut transfer_frame, None, &mut sender)), Ok(()));
        assert_eq!(sender.length, 6);
        assert_eq!(sender.data_unit[5], 0xAB);
        assert_eq!(sender.repetitions, None);
    }

    #[test]
    fn rejects_invalid_requests() {
        let all_frames_generation_function = all_frames_generation_function(true);
        let mut sender = RecordingSender::default();
        let mut transfer_frame = [0x00, 0x2A, 0x04, 0x07, 0x00, 0xAB, 0x00, 0x00];
        let mut short_transfer_frame = [0u8; 6];

        assert_eq!(all_frames_generation_function.all_frames_generation_sync(&mut transfer_frame, Some(4), &mut sender), Err(AllFramesGenerationFunctionError::InvalidRepetitions));
        assert_eq!(all_frames_generation_function.all_frames_generation_sync(&mut short_transfer_frame, None, &mut sender), Err(AllFramesGenerationFunctionError::InvalidTransferFrameLength));

        let mut invalid_physical_channel = physical_channel(true);

        invalid_physical_channel.transfer_frame_version_number = 1;

        assert_eq!(AllFramesGenerationFunction::new::<Infallible>(invalid_physical_channel), Err(AllFramesGenerationFunctionError::ManagedParametersError(ManagedParametersError::InvalidTransferFrameVersionNumber)));
    }
}
