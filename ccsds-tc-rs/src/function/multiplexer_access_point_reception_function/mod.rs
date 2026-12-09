pub mod multiplexer_access_point_reception_function;

use core::convert::Infallible;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointReceptionFunctionError<UserError = Infallible> {
    ReassemblyBufferUnavailable,
    InvalidMultiplexerAccessPointServiceDataUnitLength,
    UserError(UserError),
}
