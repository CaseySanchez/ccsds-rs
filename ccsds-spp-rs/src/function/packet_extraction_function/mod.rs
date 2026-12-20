pub mod packet_extraction_function;

use crate::service::octet_string_service::OctetStringServiceError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketExtractionFunctionError {
    InvalidApplicationProcessIdentifier,
    OctetStringServiceError(OctetStringServiceError),
}
