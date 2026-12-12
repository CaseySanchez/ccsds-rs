pub mod master_channel_generation_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterChannelGenerationFunctionError {
    InvalidTransferFrameLength,
    InvalidTransferFrameBufferLength,
    InvalidMasterChannelIdentifier,
    InvalidGlobalVirtualChannelIdentifier,
    InvalidOperationalControlFieldServiceDataUnitLength,
    OperationalControlFieldNotAllowed,
    MissingOperationalControlFieldServiceDataUnit,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
}

/// CCSDS 732.1-B-3 - 4.2.9 Master Channel Generation Function
pub enum MasterChannelGenerationFunctionInput<'a> {
    TransferFrame(&'a [u8]),
    OperationalControlFieldServiceDataUnit { operational_control_field_service_data_unit: OperationalControlFieldServiceDataUnit<'a>, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier },
}
