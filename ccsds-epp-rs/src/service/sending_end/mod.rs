pub mod sending_end;

#[cfg(feature = "async")]
pub mod async_sending_end;

#[cfg(feature = "async")]
use core::convert::Infallible;

use crate::function::encapsulation_function::EncapsulationFunctionError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendingEndError {
    EncapsulationFunctionError(EncapsulationFunctionError),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncSendingEndError<DeliverError = Infallible> {
    SendingEndError(SendingEndError),
    DeliverError(DeliverError),
}
