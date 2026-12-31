pub mod registrar;
#[cfg(feature = "async")]
pub mod async_registrar;

#[cfg(feature = "async")]
use core::convert::Infallible;

#[cfg(feature = "async")]
use ccsds_io_rs::provider_error::UnhandledError;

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

#[cfg(feature = "async")]
impl<ManagementInformationBaseError, LowerError, UserError> From<UnhandledError<RegistrarError<ManagementInformationBaseError>, UserError>> for AsyncRegistrarError<ManagementInformationBaseError, LowerError, UserError> {
    fn from(unhandled_error: UnhandledError<RegistrarError<ManagementInformationBaseError>, UserError>) -> Self {
        match unhandled_error {
            UnhandledError::ProviderError(registrar_error) => AsyncRegistrarError::RegistrarError(registrar_error),
            UnhandledError::UserError(user_error) => AsyncRegistrarError::UserError(user_error),
        }
    }
}
