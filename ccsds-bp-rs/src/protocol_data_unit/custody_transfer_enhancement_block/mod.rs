use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

pub mod custody_transfer_enhancement_block;

/// CCSDS 734.2-B-1 - D3.3 Custody Transfer Enhancement Block
pub const BLOCK_TYPE_CODE_CUSTODY_TRANSFER_ENHANCEMENT_BLOCK: u8 = 0x0a;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustodyTransferEnhancementBlockError {
    InvalidLength,
    EndpointIdentifierError(EndpointIdentifierError),
    SelfDelimitingNumericValueError(SelfDelimitingNumericValueError),
}
