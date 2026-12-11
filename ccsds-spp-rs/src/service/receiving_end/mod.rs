pub mod receiving_end;

use core::convert::Infallible;

use crate::function::packet_extraction_function::PacketExtractionFunctionError;
use crate::function::packet_reception_function::PacketReceptionFunctionError;
use crate::service::packet_service::PacketServiceError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceivingEndError<ReceiverError = Infallible, UserError = Infallible> {
    InvalidReceivedLength,
    MissingPacketExtractionFunction(u16),
    PacketReceptionFunctionError(PacketReceptionFunctionError),
    PacketExtractionFunctionError(PacketExtractionFunctionError),
    PacketServiceError(PacketServiceError),
    ReceiverError(ReceiverError),
    UserError(UserError),
}
