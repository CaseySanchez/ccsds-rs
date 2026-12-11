pub mod virtual_channel_generation_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelGenerationFunctionError<ApplySecurityError> {
    InvalidTransferFrameBufferLength,
    InvalidVirtualChannelIdentifier,
    InvalidDataFieldContent,
    InvalidTransferFrameDataFieldLength,
    InvalidOperationalControlFieldServiceDataUnit,
    MissingOperationalControlFieldServiceDataUnit,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    ApplySecurityError(ApplySecurityError),
}

/// CCSDS 732.0-B-5 - 4.2.4 Virtual Channel Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelGenerationFunctionInput<'a> {
    MultiplexingProtocolDataUnit(&'a [u8]),
    BitstreamProtocolDataUnit(&'a [u8]),
    VirtualChannelAccessServiceDataUnit(&'a [u8]),
    IdleData,
    OperationalControlFieldServiceDataUnit(&'a [u8]),
}
