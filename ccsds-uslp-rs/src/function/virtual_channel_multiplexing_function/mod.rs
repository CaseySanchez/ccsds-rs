pub mod virtual_channel_multiplexing_function;

use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelMultiplexingFunctionError {
    InvalidTransferFrameLength,
    InvalidMasterChannelIdentifier,
    InvalidVirtualChannelIdentifier,
    ManagedParametersError(ManagedParametersError),
}
