pub mod configuration_server;
#[cfg(feature = "async")]
pub mod async_configuration_server;

#[cfg(feature = "async")]
use core::convert::Infallible;

use crate::function::MetaAmsProcedureError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigurationServerError<ManagementInformationBaseError> {
    MetaAmsProcedureError(MetaAmsProcedureError<ManagementInformationBaseError>),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncConfigurationServerError<ManagementInformationBaseError, LowerError = Infallible, UserError = Infallible> {
    ConfigurationServerError(ConfigurationServerError<ManagementInformationBaseError>),
    LowerError(LowerError),
    UserError(UserError),
}
