pub mod virtual_channel_multiplexing_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelMultiplexingFunctionError {
    ManagedParametersError(ManagedParametersError),
    UnmanagedServiceAccessPoint,
    InvalidTransferFrameLength,
    TcTransferFrameError(TcTransferFrameError),
}
