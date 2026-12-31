pub mod protocol_data_unit_header;
pub mod file_directive;
pub mod file_data;

pub mod cfdp_protocol_data_unit;
pub mod cfdp_protocol_data_unit_mut;

#[cfg(feature = "async")]
pub mod cfdp_protocol_data_unit_framing;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::FileDataError;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::file_data::FileData;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::file_data_mut::FileDataMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::FileDirectiveError;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::file_directive::FileDirective;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::file_directive_mut::FileDirectiveMut;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::PROTOCOL_DATA_UNIT_HEADER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::ProtocolDataUnitHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CfdpProtocolDataUnitError {
    InvalidLength,
    LengthMismatch,
    AbsentCyclicRedundancyCheck,
    ProtocolDataUnitHeaderError(ProtocolDataUnitHeaderError),
    FileDirectiveError(FileDirectiveError),
    FileDataError(FileDataError),
}

pub const CYCLIC_REDUNDANCY_CHECK_LENGTH: usize = 2;
pub const CFDP_PROTOCOL_DATA_UNIT_MINIMUM_LENGTH: usize = PROTOCOL_DATA_UNIT_HEADER_MINIMUM_LENGTH + 1;
pub const CFDP_PROTOCOL_DATA_UNIT_MAXIMUM_LENGTH: usize = PROTOCOL_DATA_UNIT_HEADER_MAXIMUM_LENGTH + 65535;

/// CCSDS 727.0-B-5 - 5.1.6 PDU Types
pub enum ProtocolDataUnitDataField<'a> {
    FileDirective(FileDirective<'a>),
    FileData(FileData<'a>),
}

/// CCSDS 727.0-B-5 - 5.1.6 PDU Types
pub enum ProtocolDataUnitDataFieldMut<'a> {
    FileDirective(FileDirectiveMut<'a>),
    FileData(FileDataMut<'a>),
}
