pub mod registrar;

use core::convert::Infallible;

use crate::function::MetaAmsProcedureError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrarError<ManagementInformationBaseError, UserError = Infallible> {
    MetaAmsProcedureError(MetaAmsProcedureError<ManagementInformationBaseError>),
    UserError(UserError),
}
