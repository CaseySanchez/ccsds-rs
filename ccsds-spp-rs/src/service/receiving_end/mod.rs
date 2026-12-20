pub mod receiving_end;
#[cfg(feature = "async")]
pub mod async_receiving_end;

#[cfg(feature = "async")]
use core::convert::Infallible;

use crate::function::packet_extraction_function::PacketExtractionFunctionError;
use crate::function::packet_reception_function::PacketReceptionFunctionError;
use crate::service::octet_string_service::octet_string_indication::OctetStringIndication;
use crate::service::packet_service::PacketServiceError;
use crate::service::packet_service::packet_indication::PacketIndication;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceivingEndError {
    MissingPacketExtractionFunction(u16),
    PacketReceptionFunctionError(PacketReceptionFunctionError),
    PacketExtractionFunctionError(PacketExtractionFunctionError),
    PacketServiceError(PacketServiceError),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncReceivingEndError<ReceiveError = Infallible> {
    ReceivingEndError(ReceivingEndError),
    ReceiveError(ReceiveError),
}

/// CCSDS 133.0-B-2 - 2.2.2 Summary of Services
pub enum Indication<Buffer> {
    PacketIndication(PacketIndication<Buffer>),
    OctetStringIndication(OctetStringIndication<Buffer>),
}
