pub mod virtual_channel_multiplexing_function;

use core::convert::Infallible;

use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;
use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelMultiplexingFunctionError<SenderError = Infallible> {
    ManagedParametersError(ManagedParametersError),
    TransferFrameBufferTooSmall,
    UnmanagedServiceAccessPoint,
    InvalidTransferFrameLength,
    TcTransferFrameError(TcTransferFrameError),
    AllFramesGenerationFunctionError(AllFramesGenerationFunctionError<SenderError>),
}
