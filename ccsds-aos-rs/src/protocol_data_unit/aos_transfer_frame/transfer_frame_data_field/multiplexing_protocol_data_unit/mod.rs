pub mod multiplexing_protocol_data_unit_header;
pub mod multiplexing_protocol_data_unit;
pub mod multiplexing_protocol_data_unit_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexingProtocolDataUnitError {
    InvalidLength,
}
