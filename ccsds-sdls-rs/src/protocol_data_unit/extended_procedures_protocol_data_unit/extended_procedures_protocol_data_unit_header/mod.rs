pub mod extended_procedures_tag;
pub mod extended_procedures_protocol_data_unit_header;
pub mod extended_procedures_protocol_data_unit_header_mut;

use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ExtendedProceduresTagError;

/// CCSDS 355.1-B-1 - 5.3.2.1.2 General
pub const EXTENDED_PROCEDURES_PROTOCOL_DATA_UNIT_HEADER_LENGTH: usize = 3;

/// CCSDS 355.1-B-1 - 5.3.2.2.1.1 General
pub const EXTENDED_PROCEDURES_DATA_FIELD_LENGTH_LENGTH: usize = 2;

/// CCSDS 355.1-B-1 - 5.3.2.3.2 Extended Procedures PDU Data Field Length
pub const EXTENDED_PROCEDURES_DATA_FIELD_LENGTH_ALIGNMENT: u16 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtendedProceduresProtocolDataUnitHeaderError {
    InvalidLength,
    InvalidExtendedProceduresDataFieldLength,
    ExtendedProceduresTagError(ExtendedProceduresTagError),
}
