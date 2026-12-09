pub mod multiplexer_access_point_packet_service;
pub mod virtual_channel_packet_service;
pub mod multiplexer_access_point_access_service;
pub mod virtual_channel_access_service;
pub mod virtual_channel_frame_service;
pub mod master_channel_frame_service;
pub mod communications_operation_procedure_management_service;

use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::BypassFlag;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::SPACECRAFT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceError {
    InvalidTransferFrameVersionNumber,
    InvalidSpacecraftIdentifier,
    InvalidVirtualChannelIdentifier,
    InvalidMultiplexerAccessPointIdentifier,
}

/// CCSDS 232.0-B-4 - 3.1 Overview
pub trait TcSpaceDataLinkProtocolParameters {
    /// CCSDS 232.0-B-4 - 3.3.2.6 SDU ID
    type ServiceDataUnitIdentifier;

    /// CCSDS 232.0-B-4 - 3.3.2.8 Notification Type
    type NotificationType;

    /// CCSDS 232.0-B-4 - 3.9.2.3 Directive ID
    type DirectiveIdentifier;

    /// CCSDS 232.0-B-4 - 3.9.2.4 Directive Type
    type DirectiveType;

    /// CCSDS 232.0-B-4 - 3.9.2.5 Directive Qualifier
    type DirectiveQualifier;

    /// CCSDS 232.0-B-4 - 3.9.2.7 Notification Qualifier
    type NotificationQualifier;
}

/// CCSDS 232.0-B-4 - 2.1.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelIdentifier {
    pub transfer_frame_version_number: u8,
    pub spacecraft_identifier: u16,
}

impl MasterChannelIdentifier {
    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn new(transfer_frame_version_number: u8, spacecraft_identifier: u16) -> Result<Self, ServiceError> {
        if transfer_frame_version_number != TRANSFER_FRAME_VERSION_NUMBER_VERSION_1 {
            return Err(ServiceError::InvalidTransferFrameVersionNumber);
        }

        if spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidSpacecraftIdentifier);
        }

        Ok(Self { transfer_frame_version_number, spacecraft_identifier })
    }
}

/// CCSDS 232.0-B-4 - 2.1.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalVirtualChannelIdentifier {
    pub master_channel_identifier: MasterChannelIdentifier,
    pub virtual_channel_identifier: u8,
}

impl GlobalVirtualChannelIdentifier {
    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn new(master_channel_identifier: MasterChannelIdentifier, virtual_channel_identifier: u8) -> Result<Self, ServiceError> {
        if virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidVirtualChannelIdentifier);
        }

        Ok(Self { master_channel_identifier, virtual_channel_identifier })
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn from_transfer_frame_primary_header(transfer_frame_primary_header: &TransferFramePrimaryHeader<'_>) -> Self {
        Self {
            master_channel_identifier: MasterChannelIdentifier {
                transfer_frame_version_number: transfer_frame_primary_header.transfer_frame_version_number(),
                spacecraft_identifier: transfer_frame_primary_header.spacecraft_identifier(),
            },
            virtual_channel_identifier: transfer_frame_primary_header.virtual_channel_identifier(),
        }
    }
}

/// CCSDS 232.0-B-4 - 2.1.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalMultiplexerAccessPointIdentifier {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub multiplexer_access_point_identifier: u8,
}

impl GlobalMultiplexerAccessPointIdentifier {
    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, multiplexer_access_point_identifier: u8) -> Result<Self, ServiceError> {
        if multiplexer_access_point_identifier > MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidMultiplexerAccessPointIdentifier);
        }

        Ok(Self { global_virtual_channel_identifier, multiplexer_access_point_identifier })
    }
}

/// CCSDS 232.0-B-4 - 2.2.2 Service Types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceType {
    SequenceControlled,
    Expedited,
}

impl From<ServiceType> for BypassFlag {
    /// CCSDS 232.0-B-4 - 4.1.2.3.1 Bypass Flag
    fn from(service_type: ServiceType) -> BypassFlag {
        match service_type {
            ServiceType::SequenceControlled => BypassFlag::TypeA,
            ServiceType::Expedited => BypassFlag::TypeB,
        }
    }
}

impl From<BypassFlag> for ServiceType {
    /// CCSDS 232.0-B-4 - 4.1.2.3.1 Bypass Flag
    fn from(bypass_flag: BypassFlag) -> ServiceType {
        match bypass_flag {
            BypassFlag::TypeA => ServiceType::SequenceControlled,
            BypassFlag::TypeB => ServiceType::Expedited,
        }
    }
}

/// CCSDS 232.0-B-4 - 3.3.2.9 Packet Quality Indicator
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketQualityIndicator {
    Complete,
    Partial,
}

/// CCSDS 232.0-B-4 - 3.3.2.10 Verification Status Code
pub use ccsds_sdls_rs::function::process_security_function::VerificationStatusCode;

#[cfg(test)]
pub(crate) mod test {
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::BypassFlag;
    use crate::service::GlobalMultiplexerAccessPointIdentifier;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::MasterChannelIdentifier;
    use crate::service::ServiceError;
    use crate::service::ServiceType;
    use crate::service::TcSpaceDataLinkProtocolParameters;

    pub(crate) struct TestParameters;

    impl TcSpaceDataLinkProtocolParameters for TestParameters {
        type ServiceDataUnitIdentifier = u32;
        type NotificationType = u8;
        type DirectiveIdentifier = u32;
        type DirectiveType = u8;
        type DirectiveQualifier = u8;
        type NotificationQualifier = u8;
    }

    pub(crate) fn global_virtual_channel_identifier(spacecraft_identifier: u16, virtual_channel_identifier: u8) -> GlobalVirtualChannelIdentifier {
        let master_channel_identifier = match MasterChannelIdentifier::new(0, spacecraft_identifier) {
            Ok(master_channel_identifier) => master_channel_identifier,
            Err(_) => panic!("invalid master channel identifier"),
        };

        match GlobalVirtualChannelIdentifier::new(master_channel_identifier, virtual_channel_identifier) {
            Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
            Err(_) => panic!("invalid global virtual channel identifier"),
        }
    }

    #[test]
    fn validates_identifiers() {
        assert_eq!(MasterChannelIdentifier::new(1, 0), Err(ServiceError::InvalidTransferFrameVersionNumber));
        assert_eq!(MasterChannelIdentifier::new(0, 0x400), Err(ServiceError::InvalidSpacecraftIdentifier));

        let master_channel_identifier = MasterChannelIdentifier { transfer_frame_version_number: 0, spacecraft_identifier: 1 };

        assert_eq!(GlobalVirtualChannelIdentifier::new(master_channel_identifier, 64), Err(ServiceError::InvalidVirtualChannelIdentifier));
        assert_eq!(GlobalMultiplexerAccessPointIdentifier::new(global_virtual_channel_identifier(1, 2), 64), Err(ServiceError::InvalidMultiplexerAccessPointIdentifier));
        assert!(GlobalMultiplexerAccessPointIdentifier::new(global_virtual_channel_identifier(1, 2), 63).is_ok());
    }

    #[test]
    fn maps_service_type_to_bypass_flag() {
        assert_eq!(BypassFlag::from(ServiceType::SequenceControlled), BypassFlag::TypeA);
        assert_eq!(BypassFlag::from(ServiceType::Expedited), BypassFlag::TypeB);
        assert_eq!(ServiceType::from(BypassFlag::TypeA), ServiceType::SequenceControlled);
        assert_eq!(ServiceType::from(BypassFlag::TypeB), ServiceType::Expedited);
    }
}
