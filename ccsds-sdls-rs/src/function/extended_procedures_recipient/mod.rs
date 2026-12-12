pub mod extended_procedures_recipient;

use core::convert::Infallible;

use ccsds_skm_rs::function::key_store::KeyStoreError;

use crate::protocol_data_unit::extended_procedures_protocol_data_unit::ExtendedProceduresProtocolDataUnitError;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::monitoring_and_control_service::SelfTestResult;
use crate::service::security_association_management_service::SecurityAssociationContext;
use crate::service::security_association_management_service::SecurityAssociationDataBaseError;
use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;

/// CCSDS 355.1-B-1 - 4.3.1.2 Transfer of EP Service PDUs
pub const SECURITY_PARAMETER_INDEX_RESERVED_ALL_ZEROS: u16 = 0;

/// CCSDS 355.1-B-1 - 4.3.1.2 Transfer of EP Service PDUs
pub const SECURITY_PARAMETER_INDEX_RESERVED_ALL_ONES: u16 = 65535;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtendedProceduresRecipientError<CryptographyError> {
    UnauthenticatedSecurityAssociation,
    InvalidProcedureType,
    KeyStoreUnavailable,
    UnauthorizedSecurityAssociationContext,
    InvalidSecurityAssociationServiceType,
    UnsupportedAlgorithm,
    AuthenticationBitMaskStorageUnavailable,
    InvalidLength,
    ExtendedProceduresProtocolDataUnitError(ExtendedProceduresProtocolDataUnitError),
    ExtendedProceduresDataFieldError(ExtendedProceduresDataFieldError),
    KeyStoreError(KeyStoreError<CryptographyError>),
    SecurityAssociationDataBaseError(SecurityAssociationDataBaseError),
}

impl<CryptographyError> From<KeyStoreError<Infallible>> for ExtendedProceduresRecipientError<CryptographyError> {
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

        ExtendedProceduresRecipientError::KeyStoreError(key_store_error)
    }
}

impl<CryptographyError> From<ExtendedProceduresProtocolDataUnitError> for ExtendedProceduresRecipientError<CryptographyError> {
    /// CCSDS 355.1-B-1 - 5.3.2 Extended Procedures PDU
    fn from(extended_procedures_protocol_data_unit_error: ExtendedProceduresProtocolDataUnitError) -> Self {
        ExtendedProceduresRecipientError::ExtendedProceduresProtocolDataUnitError(extended_procedures_protocol_data_unit_error)
    }
}

impl<CryptographyError> From<ExtendedProceduresDataFieldError> for ExtendedProceduresRecipientError<CryptographyError> {
    /// CCSDS 355.1-B-1 - 5.3.2.4 Extended Procedures PDU Data Field
    fn from(extended_procedures_data_field_error: ExtendedProceduresDataFieldError) -> Self {
        ExtendedProceduresRecipientError::ExtendedProceduresDataFieldError(extended_procedures_data_field_error)
    }
}

impl<CryptographyError> From<SecurityAssociationDataBaseError> for ExtendedProceduresRecipientError<CryptographyError> {
    /// CCSDS 355.1-B-1 - 5.5.1 SA Management Procedures
    fn from(security_association_data_base_error: SecurityAssociationDataBaseError) -> Self {
        ExtendedProceduresRecipientError::SecurityAssociationDataBaseError(security_association_data_base_error)
    }
}

/// CCSDS 355.1-B-1 - 5.3.2.2.2.2 User Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtendedProceduresRecipientOutcome<'r, 'u> {
    Executed,
    Reply(&'r [u8]),
    Undecoded(&'u [u8]),
}

/// CCSDS 355.1-B-1 - 3.3.3.1.3.4 Execution of Start SA
pub trait SecurityAssociationAuthorization<Parameters: SpaceDataLinkSecurityParameters> {
    /// CCSDS 355.1-B-1 - 3.3.3.1.3.4 Execution of Start SA
    fn authorized(&mut self, security_parameter_index: u16, security_association_context: &SecurityAssociationContext<Parameters>) -> bool;
}

/// CCSDS 355.1-B-1 - 3.4.3.5 Self-Test
pub trait SelfTest {
    /// CCSDS 355.1-B-1 - 3.4.3.5 Self-Test
    fn self_test(&mut self) -> SelfTestResult;
}

/// CCSDS 355.1-B-1 - 3.3.3.5.3.4 Execution of Create SA
pub trait AuthenticationBitMaskStorage<'c> {
    /// CCSDS 355.1-B-1 - 3.3.3.5.3.4 Execution of Create SA
    fn store(&mut self, authentication_bit_mask: &[u8]) -> Option<&'c [u8]>;

    /// CCSDS 355.1-B-1 - 3.3.3.6.3.4 Execution of Delete SA
    fn release(&mut self, authentication_bit_mask: &'c [u8]);
}
