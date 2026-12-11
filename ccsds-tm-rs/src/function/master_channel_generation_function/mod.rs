pub mod master_channel_generation_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnitError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterChannelGenerationFunctionError {
    InvalidTransferFrameLength,
    InvalidTransferFrameBufferLength,
    InvalidMasterChannelIdentifier,
    InvalidFrameSecondaryHeaderServiceDataUnit,
    InvalidOperationalControlFieldServiceDataUnit,
    MissingFrameSecondaryHeaderServiceDataUnit,
    MissingOperationalControlFieldServiceDataUnit,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    FrameSecondaryHeaderServiceDataUnitError(FrameSecondaryHeaderServiceDataUnitError),
}

/// CCSDS 132.0-B-3 - 4.2.5 Master Channel Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterChannelGenerationFunctionInput<'a> {
    TransferFrame(&'a [u8]),
    FrameSecondaryHeaderServiceDataUnit(&'a [u8]),
    OperationalControlFieldServiceDataUnit(&'a [u8]),
}
