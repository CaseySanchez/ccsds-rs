pub mod de_encapsulation_function;

use core::convert::Infallible;

use crate::protocol_data_unit::encapsulation_packet::EncapsulationPacketError;
use crate::service::encapsulation_service::EncapsulationServiceError;
use crate::service_data_unit::data_unit::DataUnitError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeEncapsulationFunctionError<ReceiverError = Infallible, UserError = Infallible> {
    UnmanagedServiceAccessPoint,
    InvalidReceivedLength,
    EncapsulationPacketError(EncapsulationPacketError),
    DataUnitError(DataUnitError),
    EncapsulationServiceError(EncapsulationServiceError),
    ReceiverError(ReceiverError),
    UserError(UserError),
}
