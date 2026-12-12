pub mod master_channel_multiplexing_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterChannelMultiplexingFunctionError {
    InvalidTransferFrameLength,
    InvalidTransferFrameBufferLength,
    InvalidMasterChannelIdentifier,
    InvalidOnlyIdleDataMasterChannel,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
}
