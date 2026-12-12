pub mod virtual_channel_packet_extraction_function;

use crate::function::TransferFrameDataFieldExtractionError;
use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelPacketExtractionFunctionError {
    UnmanagedVirtualChannel,
    ManagedParametersError(ManagedParametersError),
    TransferFrameDataFieldExtractionError(TransferFrameDataFieldExtractionError),
}
