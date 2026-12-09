pub mod security_association;
pub mod security_association_data_base;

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
    SecurityAssociationError(SecurityAssociationError),
}

/// CCSDS 355.0-B-2 - 3.4.2 SA Management Service Parameters
pub trait SpaceDataLinkSecurityParameters {
    /// CCSDS 355.0-B-2 - 3.4.2.2.1 Global Virtual Channel ID
    type GlobalVirtualChannelIdentifier: PartialEq;

    /// CCSDS 355.0-B-2 - 3.4.2.2.2 Global Multiplexer Access Point Identifier
    type GlobalMultiplexerAccessPointIdentifier: PartialEq;

    /// CCSDS 355.0-B-2 - 3.4.2.3.1 SA_authentication_algorithm
    type AuthenticationAlgorithm;

    /// CCSDS 355.0-B-2 - 3.4.2.3.2 SA_authentication_key
    type AuthenticationKey;

    /// CCSDS 355.0-B-2 - 3.4.2.4.1 SA_encryption_algorithm
    type EncryptionAlgorithm;

    /// CCSDS 355.0-B-2 - 3.4.2.4.2 SA_encryption_key
    type EncryptionKey;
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

#[cfg(test)]
pub(crate) mod test {
    use crate::service::security_association_management_service::SecurityAssociationContext;
    use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;

    pub(crate) struct TestParameters;

    impl SpaceDataLinkSecurityParameters for TestParameters {
        type GlobalVirtualChannelIdentifier = u16;
        type GlobalMultiplexerAccessPointIdentifier = (u16, u8);
        type AuthenticationAlgorithm = ();
        type AuthenticationKey = u8;
        type EncryptionAlgorithm = ();
        type EncryptionKey = u8;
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
