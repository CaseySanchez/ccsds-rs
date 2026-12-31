pub mod configuration_server;
#[cfg(feature = "async")]
pub mod async_configuration_server;

#[cfg(feature = "async")]
use core::convert::Infallible;

#[cfg(feature = "async")]
use ccsds_io_rs::provider_error::UnhandledError;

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

#[cfg(feature = "async")]
impl<ManagementInformationBaseError, LowerError, UserError> From<UnhandledError<ConfigurationServerError<ManagementInformationBaseError>, UserError>> for AsyncConfigurationServerError<ManagementInformationBaseError, LowerError, UserError> {
    fn from(unhandled_error: UnhandledError<ConfigurationServerError<ManagementInformationBaseError>, UserError>) -> Self {
        match unhandled_error {
            UnhandledError::ProviderError(configuration_server_error) => AsyncConfigurationServerError::ConfigurationServerError(configuration_server_error),
            UnhandledError::UserError(user_error) => AsyncConfigurationServerError::UserError(user_error),
        }
    }
}
