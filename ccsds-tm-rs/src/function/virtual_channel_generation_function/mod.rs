pub mod virtual_channel_generation_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::MasterChannelIdentifierError;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameDataFieldStatusError;
use crate::service::VirtualChannelAccessStatusFields;
use crate::service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnitError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelGenerationFunctionError<ApplySecurityError> {
    InvalidTransferFrameBufferLength,
    InvalidVirtualChannelIdentifier,
    InvalidDataFieldContent,
    InvalidTransferFrameDataFieldLength,
    InvalidVirtualChannelAccessServiceDataUnitLength,
    InvalidFrameSecondaryHeaderServiceDataUnit,
    InvalidOperationalControlFieldServiceDataUnit,
    MissingFrameSecondaryHeaderServiceDataUnit,
    MissingOperationalControlFieldServiceDataUnit,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    MasterChannelIdentifierError(MasterChannelIdentifierError),
    TransferFrameDataFieldStatusError(TransferFrameDataFieldStatusError),
    FrameSecondaryHeaderServiceDataUnitError(FrameSecondaryHeaderServiceDataUnitError),
    ApplySecurityError(ApplySecurityError),
}

/// CCSDS 132.0-B-3 - 4.2.3 Virtual Channel Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelGenerationFunctionInput<'a> {
    TransferFrameDataField { transfer_frame_data_field: &'a [u8], first_header_pointer: u16 },
    VirtualChannelAccessServiceDataUnit { virtual_channel_access_service_data_unit: &'a [u8], virtual_channel_access_status_fields: VirtualChannelAccessStatusFields },
    FrameSecondaryHeaderServiceDataUnit(&'a [u8]),
    OperationalControlFieldServiceDataUnit(&'a [u8]),
}
