pub mod packet_extraction_function;

use crate::service::octet_string_service::OctetStringServiceError;
use crate::service_data_unit::octet_string::OctetStringError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketExtractionFunctionError {
    InvalidApplicationProcessIdentifier,
    OctetStringError(OctetStringError),
    OctetStringServiceError(OctetStringServiceError),
}
