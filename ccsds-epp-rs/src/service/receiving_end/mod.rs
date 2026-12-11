pub mod receiving_end;

use core::convert::Infallible;

use crate::function::de_encapsulation_function::DeEncapsulationFunctionError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceivingEndError<UserError = Infallible, ReceiverError = Infallible> {
    InvalidReceivedLength,
    DeEncapsulationFunctionError(DeEncapsulationFunctionError),
    ReceiverError(ReceiverError),
    UserError(UserError),
}
