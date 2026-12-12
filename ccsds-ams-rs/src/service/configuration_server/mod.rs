pub mod configuration_server;

use core::convert::Infallible;

use crate::function::MetaAmsProcedureError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigurationServerError<ManagementInformationBaseError, UserError = Infallible> {
    MetaAmsProcedureError(MetaAmsProcedureError<ManagementInformationBaseError>),
    UserError(UserError),
}
