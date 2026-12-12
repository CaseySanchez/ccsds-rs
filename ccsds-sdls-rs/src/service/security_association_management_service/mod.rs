pub mod security_association;
pub mod security_association_data_base;
pub mod start_security_association;
pub mod stop_security_association;
pub mod rekey_security_association;
pub mod expire_security_association;
pub mod create_security_association;
pub mod delete_security_association;
pub mod set_anti_replay_sequence_number;
pub mod set_anti_replay_sequence_number_window;
pub mod security_association_status_request;
pub mod read_anti_replay_sequence_number;

use ccsds_skm_rs::service::SymmetricKeyManagementParameters;

use crate::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_LENGTH;
use crate::service::DataFieldReader;
use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::security_association_management_service::security_association::SecurityAssociationError;

/// CCSDS 355.0-B-2 - 6.2 Requirements
pub const SECURITY_PARAMETER_INDEX_MINIMUM: u16 = 1;

/// CCSDS 355.0-B-2 - 6.2 Requirements
pub const SECURITY_PARAMETER_INDEX_MAXIMUM: u16 = 65534;

/// CCSDS 355.0-B-2 - 6.2 Requirements
pub const LENGTH_INITIALIZATION_VECTOR_MINIMUM: usize = 1;

/// CCSDS 355.0-B-2 - 6.2 Requirements
pub const LENGTH_INITIALIZATION_VECTOR_MAXIMUM: usize = 32;

/// CCSDS 355.0-B-2 - 6.2 Requirements
pub const LENGTH_SEQUENCE_NUMBER_MINIMUM: usize = 2;

/// CCSDS 355.0-B-2 - 6.2 Requirements
pub const LENGTH_SEQUENCE_NUMBER_MAXIMUM: usize = 8;

/// CCSDS 355.0-B-2 - 6.2 Requirements
pub const LENGTH_PAD_LENGTH_MINIMUM: usize = 1;

/// CCSDS 355.0-B-2 - 6.2 Requirements
pub const LENGTH_PAD_LENGTH_MAXIMUM: usize = 2;

/// CCSDS 355.0-B-2 - 6.2 Requirements
pub const SEQUENCE_WINDOW_MINIMUM: u64 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityAssociationDataBaseError {
    PoolFull,
    DuplicateSecurityParameterIndex,
    UnknownSecurityParameterIndex,
    ConflictingActiveSecurityAssociation,
    InvalidSecurityAssociationState,
    InvalidSecurityAssociationServiceType,
    EmptySecurityAssociationContext,
    InvalidLength,
    SecurityAssociationError(SecurityAssociationError),
}

/// CCSDS 355.0-B-2 - 3.4.2 SA Management Service Parameters
pub trait SpaceDataLinkSecurityParameters: SymmetricKeyManagementParameters<KeyIdentifier: Into<u64> + TryFrom<u64>, Challenge: AsRef<[u8]> + for<'a> TryFrom<&'a [u8]>, ChallengeResponse: AsRef<[u8]> + for<'a> TryFrom<&'a [u8]>> + Sized {
    /// CCSDS 355.0-B-2 - 3.4.2.2.1 Global Virtual Channel ID
    type GlobalVirtualChannelIdentifier: Copy + PartialEq;

    /// CCSDS 355.0-B-2 - 3.4.2.2.2 Global Multiplexer Access Point Identifier
    type GlobalMultiplexerAccessPointIdentifier: Copy + PartialEq;

    /// CCSDS 355.0-B-2 - 3.4.2.3.1 SA_authentication_algorithm
    type AuthenticationAlgorithm;

    /// CCSDS 355.0-B-2 - 3.4.2.4.1 SA_encryption_algorithm
    type EncryptionAlgorithm;

    /// CCSDS 355.1-B-1 - 5.5.1.2.2.4 GVC ID/GMAP ID
    fn encode_security_association_context(security_association_context: &SecurityAssociationContext<Self>) -> u32;

    /// CCSDS 355.1-B-1 - 5.5.1.2.2.4 GVC ID/GMAP ID
    fn decode_security_association_context(security_association_context: u32) -> Option<SecurityAssociationContext<Self>>;

    /// CCSDS 355.1-B-1 - 5.5.1.6.2.12 Encryption cipher suite identifier
    fn encode_encryption_algorithm(encryption_algorithm: &Self::EncryptionAlgorithm, encryption_cipher_suite: &mut [u8]) -> Option<usize>;

    /// CCSDS 355.1-B-1 - 5.5.1.6.2.12 Encryption cipher suite identifier
    fn decode_encryption_algorithm(encryption_cipher_suite: &[u8]) -> Option<Self::EncryptionAlgorithm>;

    /// CCSDS 355.1-B-1 - 5.5.1.6.2.16 Authentication cipher suite identifier
    fn encode_authentication_algorithm(authentication_algorithm: &Self::AuthenticationAlgorithm, authentication_cipher_suite: &mut [u8]) -> Option<usize>;

    /// CCSDS 355.1-B-1 - 5.5.1.6.2.16 Authentication cipher suite identifier
    fn decode_authentication_algorithm(authentication_cipher_suite: &[u8]) -> Option<Self::AuthenticationAlgorithm>;
}

/// CCSDS 355.1-B-1 - 5.5.1.1 Overview
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityAssociationState {
    Null,
    Unkeyed,
    Keyed,
    Operational,
}

/// CCSDS 355.1-B-1 - 5.5.1.1 Overview
pub const SECURITY_ASSOCIATION_STATE_NULL: u8 = 0b00;

/// CCSDS 355.1-B-1 - 5.5.1.1 Overview
pub const SECURITY_ASSOCIATION_STATE_UNKEYED: u8 = 0b01;

/// CCSDS 355.1-B-1 - 5.5.1.1 Overview
pub const SECURITY_ASSOCIATION_STATE_KEYED: u8 = 0b10;

/// CCSDS 355.1-B-1 - 5.5.1.1 Overview
pub const SECURITY_ASSOCIATION_STATE_OPERATIONAL: u8 = 0b11;

impl From<SecurityAssociationState> for u8 {
    /// CCSDS 355.1-B-1 - 5.5.1.1 Overview
    fn from(security_association_state: SecurityAssociationState) -> Self {
        match security_association_state {
            SecurityAssociationState::Null => SECURITY_ASSOCIATION_STATE_NULL,
            SecurityAssociationState::Unkeyed => SECURITY_ASSOCIATION_STATE_UNKEYED,
            SecurityAssociationState::Keyed => SECURITY_ASSOCIATION_STATE_KEYED,
            SecurityAssociationState::Operational => SECURITY_ASSOCIATION_STATE_OPERATIONAL,
        }
    }
}

/// CCSDS 355.0-B-2 - 3.4.2.2.4 SA_service_type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityAssociationServiceType {
    Authentication,
    Encryption,
    AuthenticatedEncryption,
}

impl SecurityAssociationServiceType {
    /// CCSDS 355.0-B-2 - 3.4.2.3 Security Association Parameters Specific to Authentication
    pub fn authentication(&self) -> bool {
        matches!(self, SecurityAssociationServiceType::Authentication | SecurityAssociationServiceType::AuthenticatedEncryption)
    }

    /// CCSDS 355.0-B-2 - 3.4.2.4 Security Association Parameters Specific to Encryption
    pub fn encryption(&self) -> bool {
        matches!(self, SecurityAssociationServiceType::Encryption | SecurityAssociationServiceType::AuthenticatedEncryption)
    }
}

/// CCSDS 355.0-B-2 - 4.2.2.2 Security Association Context
pub enum SecurityAssociationContext<Parameters: SpaceDataLinkSecurityParameters> {
    GlobalVirtualChannelIdentifier(Parameters::GlobalVirtualChannelIdentifier),
    GlobalMultiplexerAccessPointIdentifier(Parameters::GlobalMultiplexerAccessPointIdentifier),
}

impl<Parameters: SpaceDataLinkSecurityParameters> Clone for SecurityAssociationContext<Parameters> {
    /// CCSDS 355.0-B-2 - 4.2.2.2 Security Association Context
    fn clone(&self) -> Self {
        *self
    }
}

impl<Parameters: SpaceDataLinkSecurityParameters> Copy for SecurityAssociationContext<Parameters> {}

impl<Parameters: SpaceDataLinkSecurityParameters> PartialEq for SecurityAssociationContext<Parameters> {
    /// CCSDS 355.0-B-2 - 4.2.2.2 Security Association Context
    fn eq(&self, other: &Self) -> bool {
        self.overlaps(other)
    }
}

impl<Parameters: SpaceDataLinkSecurityParameters> core::fmt::Debug for SecurityAssociationContext<Parameters> {
    /// CCSDS 355.0-B-2 - 4.2.2.2 Security Association Context
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            SecurityAssociationContext::GlobalVirtualChannelIdentifier(_) => formatter.write_str("GlobalVirtualChannelIdentifier"),
            SecurityAssociationContext::GlobalMultiplexerAccessPointIdentifier(_) => formatter.write_str("GlobalMultiplexerAccessPointIdentifier"),
        }
    }
}

impl<Parameters: SpaceDataLinkSecurityParameters> SecurityAssociationContext<Parameters> {
    /// CCSDS 355.0-B-2 - 4.2.2.2 Security Association Context
    pub fn matches(&self, global_virtual_channel_identifier: &Parameters::GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&Parameters::GlobalMultiplexerAccessPointIdentifier>) -> bool {
        match (self, global_multiplexer_access_point_identifier) {
            (SecurityAssociationContext::GlobalMultiplexerAccessPointIdentifier(context), Some(global_multiplexer_access_point_identifier)) => context == global_multiplexer_access_point_identifier,
            (SecurityAssociationContext::GlobalVirtualChannelIdentifier(context), None) => context == global_virtual_channel_identifier,
            (SecurityAssociationContext::GlobalMultiplexerAccessPointIdentifier(_), None) => false,
            (SecurityAssociationContext::GlobalVirtualChannelIdentifier(_), Some(_)) => false,
        }
    }

    /// CCSDS 355.0-B-2 - 4.2.2.2.2 SA Uniqueness on Virtual Channels and MAPs
    pub fn overlaps(&self, other: &SecurityAssociationContext<Parameters>) -> bool {
        match (self, other) {
            (SecurityAssociationContext::GlobalVirtualChannelIdentifier(context), SecurityAssociationContext::GlobalVirtualChannelIdentifier(other)) => context == other,
            (SecurityAssociationContext::GlobalMultiplexerAccessPointIdentifier(context), SecurityAssociationContext::GlobalMultiplexerAccessPointIdentifier(other)) => context == other,
            (SecurityAssociationContext::GlobalVirtualChannelIdentifier(_), SecurityAssociationContext::GlobalMultiplexerAccessPointIdentifier(_)) => false,
            (SecurityAssociationContext::GlobalMultiplexerAccessPointIdentifier(_), SecurityAssociationContext::GlobalVirtualChannelIdentifier(_)) => false,
        }
    }
}

/// CCSDS 355.1-B-1 - 5.5.1.10.3.2 SA Status Request Reply PDU
pub const STATE_TRANSITION_DIRECTIVE_LENGTH: usize = 1;

/// CCSDS 355.1-B-1 - 5.5.1.2.2.2 Start SA PDU
pub const SECURITY_ASSOCIATION_CONTEXT_LENGTH: usize = 4;

/// CCSDS 355.1-B-1 - 5.5.1.3.2.2 Stop SA PDU
pub(crate) fn decode_security_parameter_index(data_field_reader: &mut DataFieldReader<'_>) -> Result<u16, ExtendedProceduresDataFieldError> {
    match data_field_reader.take_unsigned(SECURITY_PARAMETER_INDEX_LENGTH) {
        Ok(security_parameter_index) => match u16::try_from(security_parameter_index) {
            Ok(security_parameter_index) => Ok(security_parameter_index),
            Err(_) => unreachable!(),
        },
        Err(extended_procedures_data_field_error) => Err(extended_procedures_data_field_error),
    }
}

/// CCSDS 355.1-B-1 - 5.5.1.3.2.2 Stop SA PDU
pub(crate) fn encode_security_parameter_index(security_parameter_index: u16, data_field_writer: &mut DataFieldWriter<'_>) -> Result<(), ExtendedProceduresDataFieldError> {
    data_field_writer.put(&security_parameter_index.to_be_bytes())
}

#[cfg(test)]
pub(crate) mod test {
    use ccsds_skm_rs::service::SymmetricKeyManagementParameters;

    use crate::service::security_association_management_service::SecurityAssociationContext;
    use crate::service::security_association_management_service::SecurityAssociationState;
    use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) struct TestParameters;

    impl SymmetricKeyManagementParameters for TestParameters {
        type KeyIdentifier = u16;
        type Challenge = [u8; 4];
        type ChallengeResponse = [u8; 12];
    }

    impl SpaceDataLinkSecurityParameters for TestParameters {
        type GlobalVirtualChannelIdentifier = u16;
        type GlobalMultiplexerAccessPointIdentifier = (u16, u8);
        type AuthenticationAlgorithm = ();
        type EncryptionAlgorithm = ();

        fn encode_security_association_context(security_association_context: &SecurityAssociationContext<Self>) -> u32 {
            match security_association_context {
                SecurityAssociationContext::GlobalVirtualChannelIdentifier(global_virtual_channel_identifier) => u32::from(*global_virtual_channel_identifier),
                SecurityAssociationContext::GlobalMultiplexerAccessPointIdentifier((global_virtual_channel_identifier, multiplexer_access_point_identifier)) => (1 << 31) | (u32::from(*global_virtual_channel_identifier) << 8) | u32::from(*multiplexer_access_point_identifier),
            }
        }

        fn decode_security_association_context(security_association_context: u32) -> Option<SecurityAssociationContext<Self>> {
            let global_virtual_channel_identifier_value = (security_association_context >> 8) & 0xFFFF;
            let multiplexer_access_point_identifier_value = security_association_context & 0xFF;
            let global_virtual_channel_identifier = u16::try_from(global_virtual_channel_identifier_value).unwrap();
            let multiplexer_access_point_identifier = u8::try_from(multiplexer_access_point_identifier_value).unwrap();

            if security_association_context & (1 << 31) == 0 {
                let global_virtual_channel_identifier_value = security_association_context & 0xFFFF;

                return Some(SecurityAssociationContext::GlobalVirtualChannelIdentifier(u16::try_from(global_virtual_channel_identifier_value).unwrap()));
            }

            Some(SecurityAssociationContext::GlobalMultiplexerAccessPointIdentifier((global_virtual_channel_identifier, multiplexer_access_point_identifier)))
        }

        fn encode_encryption_algorithm(_encryption_algorithm: &Self::EncryptionAlgorithm, encryption_cipher_suite: &mut [u8]) -> Option<usize> {
            match encryption_cipher_suite.first_mut() {
                Some(octet) => {
                    *octet = TEST_ENCRYPTION_CIPHER_SUITE;

                    Some(1)
                },
                None => None,
            }
        }

        fn decode_encryption_algorithm(encryption_cipher_suite: &[u8]) -> Option<Self::EncryptionAlgorithm> {
            if encryption_cipher_suite == [TEST_ENCRYPTION_CIPHER_SUITE] {
                return Some(());
            }

            None
        }

        fn encode_authentication_algorithm(_authentication_algorithm: &Self::AuthenticationAlgorithm, authentication_cipher_suite: &mut [u8]) -> Option<usize> {
            match authentication_cipher_suite.first_mut() {
                Some(octet) => {
                    *octet = TEST_AUTHENTICATION_CIPHER_SUITE;

                    Some(1)
                },
                None => None,
            }
        }

        fn decode_authentication_algorithm(authentication_cipher_suite: &[u8]) -> Option<Self::AuthenticationAlgorithm> {
            if authentication_cipher_suite == [TEST_AUTHENTICATION_CIPHER_SUITE] {
                return Some(());
            }

            None
        }
    }

    pub(crate) const TEST_ENCRYPTION_CIPHER_SUITE: u8 = 0xE1;
    pub(crate) const TEST_AUTHENTICATION_CIPHER_SUITE: u8 = 0xA1;

    #[test]
    fn encodes_security_association_states() {
        assert_eq!(u8::from(SecurityAssociationState::Null), 0b00);
        assert_eq!(u8::from(SecurityAssociationState::Unkeyed), 0b01);
        assert_eq!(u8::from(SecurityAssociationState::Keyed), 0b10);
        assert_eq!(u8::from(SecurityAssociationState::Operational), 0b11);
    }

    #[test]
    fn matches_global_virtual_channel_identifier_or_global_multiplexer_access_point_identifier() {
        let global_virtual_channel: SecurityAssociationContext<TestParameters> = SecurityAssociationContext::GlobalVirtualChannelIdentifier(7);
        let global_multiplexer_access_point: SecurityAssociationContext<TestParameters> = SecurityAssociationContext::GlobalMultiplexerAccessPointIdentifier((7, 1));

        assert!(global_virtual_channel.matches(&7, None));
        assert!(!global_virtual_channel.matches(&8, None));
        assert!(!global_virtual_channel.matches(&7, Some(&(7, 1))));
        assert!(global_multiplexer_access_point.matches(&7, Some(&(7, 1))));
        assert!(!global_multiplexer_access_point.matches(&7, Some(&(7, 2))));
        assert!(!global_multiplexer_access_point.matches(&7, None));
        assert!(global_virtual_channel.overlaps(&SecurityAssociationContext::GlobalVirtualChannelIdentifier(7)));
        assert!(!global_virtual_channel.overlaps(&global_multiplexer_access_point));
    }
}
