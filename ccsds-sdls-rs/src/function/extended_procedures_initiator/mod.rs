pub mod extended_procedures_initiator;

use core::convert::Infallible;

use ccsds_skm_rs::function::key_store::KeyStoreError;

use crate::protocol_data_unit::extended_procedures_protocol_data_unit::ExtendedProceduresProtocolDataUnitError;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::security_association_management_service::SecurityAssociationDataBaseError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtendedProceduresInitiatorError<CryptographyError> {
    KeyStoreUnavailable,
    InvalidServiceGroup,
    UnauthorizedSecurityAssociationContext,
    UnsupportedAlgorithm,
    UnexpectedReply,
    ExtendedProceduresProtocolDataUnitError(ExtendedProceduresProtocolDataUnitError),
    ExtendedProceduresDataFieldError(ExtendedProceduresDataFieldError),
    KeyStoreError(KeyStoreError<CryptographyError>),
    SecurityAssociationDataBaseError(SecurityAssociationDataBaseError),
}

impl<CryptographyError> From<KeyStoreError<Infallible>> for ExtendedProceduresInitiatorError<CryptographyError> {
    /// CCSDS 355.1-B-1 - 3.2.3 Service Procedures
    fn from(key_store_error: KeyStoreError<Infallible>) -> Self {
        let key_store_error = match key_store_error {
            KeyStoreError::DuplicateKeyIdentifier => KeyStoreError::DuplicateKeyIdentifier,
            KeyStoreError::UnknownKeyIdentifier => KeyStoreError::UnknownKeyIdentifier,
            KeyStoreError::TooManyKeyIdentifiers => KeyStoreError::TooManyKeyIdentifiers,
            KeyStoreError::InvalidKeyType => KeyStoreError::InvalidKeyType,
            KeyStoreError::InvalidKeyState => KeyStoreError::InvalidKeyState,
            KeyStoreError::InvalidKeyLength => KeyStoreError::InvalidKeyLength,
            KeyStoreError::SuspendedStateNotUsed => KeyStoreError::SuspendedStateNotUsed,
            KeyStoreError::InsufficientBufferLength => KeyStoreError::InsufficientBufferLength,
            KeyStoreError::MismatchedKeyIdentifiers => KeyStoreError::MismatchedKeyIdentifiers,
            KeyStoreError::KeyError(key_error) => KeyStoreError::KeyError(key_error),
            KeyStoreError::KeyVerificationError(key_verification_error) => KeyStoreError::KeyVerificationError(key_verification_error),
            KeyStoreError::CryptographyError(infallible) => match infallible {},
        };

        ExtendedProceduresInitiatorError::KeyStoreError(key_store_error)
    }
}

impl<CryptographyError> From<ExtendedProceduresProtocolDataUnitError> for ExtendedProceduresInitiatorError<CryptographyError> {
    /// CCSDS 355.1-B-1 - 5.3.2 Extended Procedures PDU
    fn from(extended_procedures_protocol_data_unit_error: ExtendedProceduresProtocolDataUnitError) -> Self {
        ExtendedProceduresInitiatorError::ExtendedProceduresProtocolDataUnitError(extended_procedures_protocol_data_unit_error)
    }
}

impl<CryptographyError> From<ExtendedProceduresDataFieldError> for ExtendedProceduresInitiatorError<CryptographyError> {
    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    fn from(extended_procedures_data_field_error: ExtendedProceduresDataFieldError) -> Self {
        ExtendedProceduresInitiatorError::ExtendedProceduresDataFieldError(extended_procedures_data_field_error)
    }
}

impl<CryptographyError> From<SecurityAssociationDataBaseError> for ExtendedProceduresInitiatorError<CryptographyError> {
    /// CCSDS 355.1-B-1 - 5.5.1 SA Management Procedures
    fn from(security_association_data_base_error: SecurityAssociationDataBaseError) -> Self {
        ExtendedProceduresInitiatorError::SecurityAssociationDataBaseError(security_association_data_base_error)
    }
}
