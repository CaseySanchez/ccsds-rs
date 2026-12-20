pub mod receiving_end;

#[cfg(feature = "async")]
pub mod async_receiving_end;

#[cfg(feature = "async")]
use core::convert::Infallible;

use crate::function::de_encapsulation_function::DeEncapsulationFunctionError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceivingEndError {
    DeEncapsulationFunctionError(DeEncapsulationFunctionError),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncReceivingEndError<ReceiveError = Infallible> {
    ReceivingEndError(ReceivingEndError),
    ReceiveError(ReceiveError),
}
