pub mod extended_procedures_protocol_data_unit_header;
pub mod extended_procedures_protocol_data_unit;
pub mod extended_procedures_protocol_data_unit_mut;

use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::ExtendedProceduresProtocolDataUnitHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtendedProceduresProtocolDataUnitError {
    InvalidLength,
    MismatchedExtendedProceduresDataFieldLength,
    ExtendedProceduresProtocolDataUnitHeaderError(ExtendedProceduresProtocolDataUnitHeaderError),
}
