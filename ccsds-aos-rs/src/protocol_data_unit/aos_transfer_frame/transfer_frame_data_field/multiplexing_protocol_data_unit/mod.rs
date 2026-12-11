pub mod multiplexing_protocol_data_unit_header;
pub mod multiplexing_protocol_data_unit;
pub mod multiplexing_protocol_data_unit_mut;

use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MultiplexingProtocolDataUnitHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexingProtocolDataUnitError {
    InvalidLength,
    MultiplexingProtocolDataUnitHeaderError(MultiplexingProtocolDataUnitHeaderError),
}
