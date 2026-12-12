use core::convert::Infallible;
use core::time::Duration;

use crate::function::ProcedureError;

pub mod engine;

/// RFC 5326 - 6.2 Start Checkpoint Timer
pub trait Clock {
    /// RFC 5326 - 6.2 Start Checkpoint Timer
    fn now(&self) -> Duration;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineError<UserError = Infallible, LowerLayerError = Infallible> {
    ProcedureError(ProcedureError),
    UserError(UserError),
    LowerLayerError(LowerLayerError),
}
