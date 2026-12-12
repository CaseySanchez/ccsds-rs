pub mod virtual_channel_packet_processing_function;

use crate::function::TransferFrameDataFieldConstructionError;
use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelPacketProcessingFunctionError {
    UnmanagedVirtualChannel,
    ManagedParametersError(ManagedParametersError),
    TransferFrameDataFieldConstructionError(TransferFrameDataFieldConstructionError),
}
