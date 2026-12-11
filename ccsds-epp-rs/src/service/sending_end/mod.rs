pub mod sending_end;

use core::convert::Infallible;

use crate::function::encapsulation_function::EncapsulationFunctionError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendingEndError<SenderError = Infallible> {
    EncapsulationFunctionError(EncapsulationFunctionError),
    SenderError(SenderError),
}
