pub mod multiplexer_access_point_reception_function;

use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointReceptionFunctionError {
    ManagedParametersError(ManagedParametersError),
    InvalidDataFieldContent,
    UnmanagedServiceAccessPoint,
    InvalidMultiplexerAccessPointServiceDataUnitLength,
}
