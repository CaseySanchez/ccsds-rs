pub mod registrar;
#[cfg(feature = "async")]
pub mod async_registrar;

#[cfg(feature = "async")]
use core::convert::Infallible;

use crate::function::MetaAmsProcedureError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrarError<ManagementInformationBaseError> {
    MetaAmsProcedureError(MetaAmsProcedureError<ManagementInformationBaseError>),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncRegistrarError<ManagementInformationBaseError, LowerError = Infallible, UserError = Infallible> {
    RegistrarError(RegistrarError<ManagementInformationBaseError>),
    LowerError(LowerError),
    UserError(UserError),
}
