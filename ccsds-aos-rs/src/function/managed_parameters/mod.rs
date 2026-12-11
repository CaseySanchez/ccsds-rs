use ccsds_sdls_rs::protocol_data_unit::security_header::SECURITY_HEADER_MAXIMUM_LENGTH;
use ccsds_sdls_rs::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_LENGTH;
use ccsds_sdls_rs::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH;
use ccsds_sdls_rs::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH;

use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::BITSTREAM_DATA_ZONE_LENGTH_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::FIRST_HEADER_POINTER_ONLY_IDLE_DATA;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::SPACECRAFT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_2;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FRAME_HEADER_ERROR_CONTROL_LENGTH;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;

/// CCSDS 732.0-B-5 - 3.2.2 Packet
pub const PACKET_VERSION_NUMBER_MAXIMUM: u8 = 0b111;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagedParametersError {
    InvalidTransferFrameLength,
    InvalidTransferFrameVersionNumber,
    InvalidSpacecraftIdentifier,
    InvalidVirtualChannelIdentifier,
    InvalidInsertZoneLength,
    InvalidPacketVersionNumber,
    InvalidMaximumPacketLength,
    InvalidIdlePattern,
    InvalidLengthOfSpaceDataLinkSecurityHeader,
    InvalidLengthOfSpaceDataLinkSecurityTrailer,
}

/// CCSDS 732.0-B-5 - 5.2 Managed Parameters for a Physical Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalChannelManagedParameters<'c> {
    pub physical_channel_name: &'c str,
    pub transfer_frame_length: usize,
    pub transfer_frame_version_number: u8,
    pub valid_spacecraft_identifiers: &'c [u16],
    pub presence_of_frame_header_error_control: bool,
    pub presence_of_insert_zone: bool,
    pub insert_zone_length: usize,
    pub presence_of_frame_error_control: bool,
}

impl PhysicalChannelManagedParameters<'_> {
    /// CCSDS 732.0-B-5 - 5.2 Managed Parameters for a Physical Channel
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        if self.transfer_frame_version_number != TRANSFER_FRAME_VERSION_NUMBER_VERSION_2 {
            return Err(ManagedParametersError::InvalidTransferFrameVersionNumber);
        }

        if self.valid_spacecraft_identifiers.iter().any(|spacecraft_identifier| *spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM) {
            return Err(ManagedParametersError::InvalidSpacecraftIdentifier);
        }

        if self.presence_of_insert_zone && self.insert_zone_length == 0 {
            return Err(ManagedParametersError::InvalidInsertZoneLength);
        }

        if self.transfer_frame_length < self.transfer_frame_primary_header_length() + self.transfer_frame_insert_zone_length() + self.frame_error_control_field_length() {
            return Err(ManagedParametersError::InvalidTransferFrameLength);
        }

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn transfer_frame_primary_header_length(&self) -> usize {
        if self.presence_of_frame_header_error_control { TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + FRAME_HEADER_ERROR_CONTROL_LENGTH } else { TRANSFER_FRAME_PRIMARY_HEADER_LENGTH }
    }

    /// CCSDS 732.0-B-5 - 4.1.3 Transfer Frame Insert Zone
    pub fn insert_zone_length(&self) -> Option<usize> {
        if self.presence_of_insert_zone { Some(self.insert_zone_length) } else { None }
    }

    /// CCSDS 732.0-B-5 - 4.1.3 Transfer Frame Insert Zone
    pub fn transfer_frame_insert_zone_length(&self) -> usize {
        self.insert_zone_length().unwrap_or(0)
    }

    /// CCSDS 732.0-B-5 - 4.1.6.1 General
    pub fn frame_error_control_field_length(&self) -> usize {
        if self.presence_of_frame_error_control { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 }
    }

    /// CCSDS 732.0-B-5 - 4.3.6 Master Channel Demultiplexing Function
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        master_channel_identifier.transfer_frame_version_number == self.transfer_frame_version_number && self.valid_spacecraft_identifiers.contains(&master_channel_identifier.spacecraft_identifier)
    }
}

/// CCSDS 732.0-B-5 - 5.3 Managed Parameters for a Master Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelManagedParameters<'c> {
    pub spacecraft_identifier: u16,
    pub valid_virtual_channel_identifiers: &'c [u8],
}

impl MasterChannelManagedParameters<'_> {
    /// CCSDS 732.0-B-5 - 5.3 Managed Parameters for a Master Channel
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        if self.spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM {
            return Err(ManagedParametersError::InvalidSpacecraftIdentifier);
        }

        if self.valid_virtual_channel_identifiers.iter().any(|virtual_channel_identifier| *virtual_channel_identifier >= VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA) {
            return Err(ManagedParametersError::InvalidVirtualChannelIdentifier);
        }

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 5.3 Managed Parameters for a Master Channel
    pub fn valid_virtual_channel_identifier(&self, virtual_channel_identifier: u8) -> bool {
        virtual_channel_identifier == VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA || self.valid_virtual_channel_identifiers.contains(&virtual_channel_identifier)
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn master_channel_identifier(&self) -> MasterChannelIdentifier {
        MasterChannelIdentifier { transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER_VERSION_2, spacecraft_identifier: self.spacecraft_identifier }
    }
}

/// CCSDS 732.0-B-5 - 4.2.2 Packet Processing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdlePacket {
    SpacePacket,
    EncapsulationPacket,
}

/// CCSDS 732.0-B-5 - 5.5 Managed Parameters for Packet Transfer
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketTransferManagedParameters<'c> {
    pub valid_packet_version_numbers: &'c [u8],
    pub maximum_packet_length: usize,
    pub incomplete_packets_required: bool,
    pub idle_packet: IdlePacket,
}

impl PacketTransferManagedParameters<'_> {
    /// CCSDS 732.0-B-5 - 5.5 Managed Parameters for Packet Transfer
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        if self.valid_packet_version_numbers.iter().any(|packet_version_number| *packet_version_number > PACKET_VERSION_NUMBER_MAXIMUM) {
            return Err(ManagedParametersError::InvalidPacketVersionNumber);
        }

        if self.maximum_packet_length == 0 {
            return Err(ManagedParametersError::InvalidMaximumPacketLength);
        }

        Ok(())
    }
}

/// CCSDS 732.0-B-5 - 5.4 Managed Parameters for a Virtual Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataFieldContent<'c> {
    MultiplexingProtocolDataUnit { packet_transfer: PacketTransferManagedParameters<'c>, idle_pattern: &'c [u8] },
    BitstreamProtocolDataUnit { idle_pattern: &'c [u8] },
    VirtualChannelAccessServiceDataUnit,
    IdleData { idle_pattern: &'c [u8] },
}

impl DataFieldContent<'_> {
    /// CCSDS 732.0-B-5 - 5.4 Managed Parameters for a Virtual Channel
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        match self {
            DataFieldContent::MultiplexingProtocolDataUnit { packet_transfer, idle_pattern } => {
                if idle_pattern.is_empty() {
                    return Err(ManagedParametersError::InvalidIdlePattern);
                }

                packet_transfer.validate()
            },
            DataFieldContent::BitstreamProtocolDataUnit { idle_pattern } | DataFieldContent::IdleData { idle_pattern } => {
                if idle_pattern.is_empty() {
                    return Err(ManagedParametersError::InvalidIdlePattern);
                }

                Ok(())
            },
            DataFieldContent::VirtualChannelAccessServiceDataUnit => Ok(()),
        }
    }
}

/// CCSDS 732.0-B-5 - 6.6.2 Additional Managed Parameters for a Virtual Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpaceDataLinkSecurityManagedParameters {
    pub length_of_space_data_link_security_header: usize,
    pub length_of_space_data_link_security_trailer: Option<usize>,
}

impl SpaceDataLinkSecurityManagedParameters {
    /// CCSDS 732.0-B-5 - 6.6.2 Additional Managed Parameters for a Virtual Channel
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        if self.length_of_space_data_link_security_header < SECURITY_PARAMETER_INDEX_LENGTH || self.length_of_space_data_link_security_header > SECURITY_HEADER_MAXIMUM_LENGTH {
            return Err(ManagedParametersError::InvalidLengthOfSpaceDataLinkSecurityHeader);
        }

        if let Some(length_of_space_data_link_security_trailer) = self.length_of_space_data_link_security_trailer
            && !(MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH..=MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH).contains(&length_of_space_data_link_security_trailer)
        {
            return Err(ManagedParametersError::InvalidLengthOfSpaceDataLinkSecurityTrailer);
        }

        Ok(())
    }
}

/// CCSDS 732.0-B-5 - 5.4 Managed Parameters for a Virtual Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelManagedParameters<'c> {
    pub spacecraft_identifier: u16,
    pub virtual_channel_identifier: u8,
    pub data_field_content: DataFieldContent<'c>,
    pub presence_of_virtual_channel_operational_control_field: bool,
    pub space_data_link_security: Option<SpaceDataLinkSecurityManagedParameters>,
}

impl VirtualChannelManagedParameters<'_> {
    /// CCSDS 732.0-B-5 - 5.4 Managed Parameters for a Virtual Channel
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        if self.spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM {
            return Err(ManagedParametersError::InvalidSpacecraftIdentifier);
        }

        if self.virtual_channel_identifier >= VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA {
            return Err(ManagedParametersError::InvalidVirtualChannelIdentifier);
        }

        if let Err(managed_parameters_error) = self.data_field_content.validate() {
            return Err(managed_parameters_error);
        }

        match &self.space_data_link_security {
            Some(space_data_link_security) => space_data_link_security.validate(),
            None => Ok(()),
        }
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn global_virtual_channel_identifier(&self) -> GlobalVirtualChannelIdentifier {
        GlobalVirtualChannelIdentifier { master_channel_identifier: MasterChannelIdentifier { transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER_VERSION_2, spacecraft_identifier: self.spacecraft_identifier }, virtual_channel_identifier: self.virtual_channel_identifier }
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier() == *global_virtual_channel_identifier
    }
}

/// CCSDS 732.0-B-5 - 4.1.1 AOS Transfer Frame
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferFrameLayout {
    pub transfer_frame_length: usize,
    pub transfer_frame_primary_header_length: usize,
    pub transfer_frame_insert_zone_length: usize,
    pub security_header_length: usize,
    pub transfer_frame_data_field_length: usize,
    pub security_trailer_length: usize,
    pub operational_control_field_length: usize,
    pub frame_error_control_field_length: usize,
}

impl TransferFrameLayout {
    /// CCSDS 732.0-B-5 - 6.3 AOS Transfer Frame with SDLS
    pub fn new(physical_channel: &PhysicalChannelManagedParameters<'_>, virtual_channel: Option<&VirtualChannelManagedParameters<'_>>) -> Result<Self, ManagedParametersError> {
        let (presence_of_virtual_channel_operational_control_field, space_data_link_security) = match virtual_channel {
            Some(virtual_channel) => (virtual_channel.presence_of_virtual_channel_operational_control_field, virtual_channel.space_data_link_security),
            None => (false, None),
        };

        let operational_control_field_length = if presence_of_virtual_channel_operational_control_field { OPERATIONAL_CONTROL_FIELD_LENGTH } else { 0 };

        let (security_header_length, security_trailer_length) = match space_data_link_security {
            Some(space_data_link_security) => (space_data_link_security.length_of_space_data_link_security_header, space_data_link_security.length_of_space_data_link_security_trailer.unwrap_or(0)),
            None => (0, 0),
        };

        let transfer_frame_primary_header_length = physical_channel.transfer_frame_primary_header_length();
        let transfer_frame_insert_zone_length = physical_channel.transfer_frame_insert_zone_length();
        let frame_error_control_field_length = physical_channel.frame_error_control_field_length();
        let overhead_length = transfer_frame_primary_header_length + transfer_frame_insert_zone_length + security_header_length + security_trailer_length + operational_control_field_length + frame_error_control_field_length;

        if overhead_length > physical_channel.transfer_frame_length {
            return Err(ManagedParametersError::InvalidTransferFrameLength);
        }

        let transfer_frame_data_field_length = physical_channel.transfer_frame_length - overhead_length;

        if let Some(virtual_channel) = virtual_channel {
            let minimum_transfer_frame_data_field_length = match virtual_channel.data_field_content {
                DataFieldContent::MultiplexingProtocolDataUnit { .. } => MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH + 1,
                DataFieldContent::BitstreamProtocolDataUnit { .. } => BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH + 1,
                DataFieldContent::VirtualChannelAccessServiceDataUnit | DataFieldContent::IdleData { .. } => 1,
            };

            let maximum_transfer_frame_data_field_length = match virtual_channel.data_field_content {
                DataFieldContent::MultiplexingProtocolDataUnit { .. } => MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH + usize::from(FIRST_HEADER_POINTER_ONLY_IDLE_DATA),
                DataFieldContent::BitstreamProtocolDataUnit { .. } => BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH + BITSTREAM_DATA_ZONE_LENGTH_MAXIMUM,
                DataFieldContent::VirtualChannelAccessServiceDataUnit | DataFieldContent::IdleData { .. } => usize::MAX,
            };

            if !(minimum_transfer_frame_data_field_length..=maximum_transfer_frame_data_field_length).contains(&transfer_frame_data_field_length) {
                return Err(ManagedParametersError::InvalidTransferFrameLength);
            }
        }

        Ok(Self {
            transfer_frame_length: physical_channel.transfer_frame_length,
            transfer_frame_primary_header_length,
            transfer_frame_insert_zone_length,
            security_header_length,
            transfer_frame_data_field_length,
            security_trailer_length,
            operational_control_field_length,
            frame_error_control_field_length,
        })
    }

    /// CCSDS 732.0-B-5 - 6.3.4 Security Header
    pub fn security_header_start(&self) -> usize {
        self.transfer_frame_primary_header_length + self.transfer_frame_insert_zone_length
    }

    /// CCSDS 732.0-B-5 - 6.3.5 Transfer Frame Data Field in a Frame with SDLS
    pub fn transfer_frame_data_field_start(&self) -> usize {
        self.security_header_start() + self.security_header_length
    }

    /// CCSDS 732.0-B-5 - 6.3.5 Transfer Frame Data Field in a Frame with SDLS
    pub fn transfer_frame_data_field_end(&self) -> usize {
        self.transfer_frame_data_field_start() + self.transfer_frame_data_field_length
    }

    /// CCSDS 732.0-B-5 - 6.3.7 Operational Control Field in a Frame with SDLS
    pub fn operational_control_field_start(&self) -> usize {
        self.transfer_frame_data_field_end() + self.security_trailer_length
    }

    /// CCSDS 732.0-B-5 - 6.3.8 Frame Error Control Field in a Frame with SDLS
    pub fn frame_error_control_field_start(&self) -> usize {
        self.operational_control_field_start() + self.operational_control_field_length
    }
}

#[cfg(test)]
pub(crate) mod test {
    use crate::function::managed_parameters::DataFieldContent;
    use crate::function::managed_parameters::IdlePacket;
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::MasterChannelManagedParameters;
    use crate::function::managed_parameters::PacketTransferManagedParameters;
    use crate::function::managed_parameters::PhysicalChannelManagedParameters;
    use crate::function::managed_parameters::SpaceDataLinkSecurityManagedParameters;
    use crate::function::managed_parameters::TransferFrameLayout;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::master_channel_identifier;

    pub(crate) const VALID_SPACECRAFT_IDENTIFIERS: [u16; 2] = [1, 2];
    pub(crate) const VALID_VIRTUAL_CHANNEL_IDENTIFIERS: [u8; 4] = [0, 1, 2, 3];
    pub(crate) const VALID_PACKET_VERSION_NUMBERS: [u8; 2] = [0, 7];
    pub(crate) const IDLE_PATTERN: [u8; 2] = [0x55, 0xAA];

    pub(crate) fn physical_channel(transfer_frame_length: usize) -> PhysicalChannelManagedParameters<'static> {
        PhysicalChannelManagedParameters {
            physical_channel_name: "test",
            transfer_frame_length,
            transfer_frame_version_number: 1,
            valid_spacecraft_identifiers: &VALID_SPACECRAFT_IDENTIFIERS,
            presence_of_frame_header_error_control: false,
            presence_of_insert_zone: false,
            insert_zone_length: 0,
            presence_of_frame_error_control: true,
        }
    }

    pub(crate) fn master_channel(spacecraft_identifier: u16) -> MasterChannelManagedParameters<'static> {
        MasterChannelManagedParameters { spacecraft_identifier, valid_virtual_channel_identifiers: &VALID_VIRTUAL_CHANNEL_IDENTIFIERS }
    }

    pub(crate) fn packet_transfer() -> PacketTransferManagedParameters<'static> {
        PacketTransferManagedParameters { valid_packet_version_numbers: &VALID_PACKET_VERSION_NUMBERS, maximum_packet_length: 64, incomplete_packets_required: false, idle_packet: IdlePacket::SpacePacket }
    }

    pub(crate) fn multiplexing_protocol_data_unit() -> DataFieldContent<'static> {
        DataFieldContent::MultiplexingProtocolDataUnit { packet_transfer: packet_transfer(), idle_pattern: &IDLE_PATTERN }
    }

    pub(crate) fn virtual_channel(virtual_channel_identifier: u8, data_field_content: DataFieldContent<'static>, presence_of_virtual_channel_operational_control_field: bool, space_data_link_security: Option<SpaceDataLinkSecurityManagedParameters>) -> VirtualChannelManagedParameters<'static> {
        VirtualChannelManagedParameters { spacecraft_identifier: 1, virtual_channel_identifier, data_field_content, presence_of_virtual_channel_operational_control_field, space_data_link_security }
    }

    #[test]
    fn validates_physical_channel() {
        assert_eq!(physical_channel(8).validate(), Ok(()));
        assert_eq!(physical_channel(7).validate(), Err(ManagedParametersError::InvalidTransferFrameLength));
        assert_eq!(PhysicalChannelManagedParameters { transfer_frame_version_number: 0, ..physical_channel(8) }.validate(), Err(ManagedParametersError::InvalidTransferFrameVersionNumber));
        assert_eq!(PhysicalChannelManagedParameters { valid_spacecraft_identifiers: &[0x400], ..physical_channel(8) }.validate(), Err(ManagedParametersError::InvalidSpacecraftIdentifier));
        assert_eq!(PhysicalChannelManagedParameters { presence_of_insert_zone: true, ..physical_channel(8) }.validate(), Err(ManagedParametersError::InvalidInsertZoneLength));
        assert_eq!(PhysicalChannelManagedParameters { presence_of_insert_zone: true, insert_zone_length: 2, ..physical_channel(9) }.validate(), Err(ManagedParametersError::InvalidTransferFrameLength));
        assert_eq!(PhysicalChannelManagedParameters { presence_of_frame_header_error_control: true, ..physical_channel(9) }.validate(), Err(ManagedParametersError::InvalidTransferFrameLength));
        assert!(physical_channel(8).matches(&master_channel_identifier(1)));
        assert!(!physical_channel(8).matches(&master_channel_identifier(3)));
    }

    #[test]
    fn validates_master_channel() {
        assert_eq!(master_channel(1).validate(), Ok(()));
        assert_eq!(MasterChannelManagedParameters { valid_virtual_channel_identifiers: &[63], ..master_channel(1) }.validate(), Err(ManagedParametersError::InvalidVirtualChannelIdentifier));
        assert_eq!(master_channel(0x400).validate(), Err(ManagedParametersError::InvalidSpacecraftIdentifier));
        assert!(master_channel(1).valid_virtual_channel_identifier(63));
        assert!(master_channel(1).valid_virtual_channel_identifier(3));
        assert!(!master_channel(1).valid_virtual_channel_identifier(4));
    }

    #[test]
    fn validates_virtual_channel() {
        assert_eq!(virtual_channel(1, multiplexing_protocol_data_unit(), true, None).validate(), Ok(()));
        assert_eq!(virtual_channel(63, multiplexing_protocol_data_unit(), false, None).validate(), Err(ManagedParametersError::InvalidVirtualChannelIdentifier));
        assert_eq!(virtual_channel(1, DataFieldContent::MultiplexingProtocolDataUnit { packet_transfer: PacketTransferManagedParameters { valid_packet_version_numbers: &[8], ..packet_transfer() }, idle_pattern: &IDLE_PATTERN }, false, None).validate(), Err(ManagedParametersError::InvalidPacketVersionNumber));
        assert_eq!(virtual_channel(1, DataFieldContent::MultiplexingProtocolDataUnit { packet_transfer: PacketTransferManagedParameters { maximum_packet_length: 0, ..packet_transfer() }, idle_pattern: &IDLE_PATTERN }, false, None).validate(), Err(ManagedParametersError::InvalidMaximumPacketLength));
        assert_eq!(virtual_channel(1, DataFieldContent::BitstreamProtocolDataUnit { idle_pattern: &[] }, false, None).validate(), Err(ManagedParametersError::InvalidIdlePattern));
        assert_eq!(virtual_channel(1, DataFieldContent::IdleData { idle_pattern: &[] }, false, None).validate(), Err(ManagedParametersError::InvalidIdlePattern));
        assert_eq!(virtual_channel(1, DataFieldContent::VirtualChannelAccessServiceDataUnit, false, Some(SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 1, length_of_space_data_link_security_trailer: None })).validate(), Err(ManagedParametersError::InvalidLengthOfSpaceDataLinkSecurityHeader));
        assert_eq!(virtual_channel(1, DataFieldContent::VirtualChannelAccessServiceDataUnit, false, Some(SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 2, length_of_space_data_link_security_trailer: Some(0) })).validate(), Err(ManagedParametersError::InvalidLengthOfSpaceDataLinkSecurityTrailer));
        assert_eq!(VirtualChannelManagedParameters { spacecraft_identifier: 0x400, ..virtual_channel(1, DataFieldContent::VirtualChannelAccessServiceDataUnit, false, None) }.validate(), Err(ManagedParametersError::InvalidSpacecraftIdentifier));
        assert!(virtual_channel(1, multiplexing_protocol_data_unit(), false, None).matches(&global_virtual_channel_identifier(1, 1)));
        assert!(!virtual_channel(1, multiplexing_protocol_data_unit(), false, None).matches(&global_virtual_channel_identifier(1, 0)));
    }

    #[test]
    fn computes_transfer_frame_layout() {
        let space_data_link_security = SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 6, length_of_space_data_link_security_trailer: Some(8) };
        let physical_channel = PhysicalChannelManagedParameters { presence_of_frame_header_error_control: true, presence_of_insert_zone: true, insert_zone_length: 3, ..physical_channel(64) };

        let transfer_frame_layout = match TransferFrameLayout::new(&physical_channel, Some(&virtual_channel(1, multiplexing_protocol_data_unit(), true, Some(space_data_link_security)))) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => panic!("invalid transfer frame layout: {:?}", managed_parameters_error),
        };

        assert_eq!(transfer_frame_layout.transfer_frame_primary_header_length, 8);
        assert_eq!(transfer_frame_layout.security_header_start(), 11);
        assert_eq!(transfer_frame_layout.transfer_frame_data_field_start(), 17);
        assert_eq!(transfer_frame_layout.transfer_frame_data_field_length, 64 - 8 - 3 - 6 - 8 - 4 - 2);
        assert_eq!(transfer_frame_layout.operational_control_field_start(), 58);
        assert_eq!(transfer_frame_layout.frame_error_control_field_start(), 62);
    }

    #[test]
    fn rejects_invalid_transfer_frame_layouts() {
        assert_eq!(TransferFrameLayout::new(&physical_channel(12), Some(&virtual_channel(1, multiplexing_protocol_data_unit(), true, None))), Err(ManagedParametersError::InvalidTransferFrameLength));
        assert_eq!(TransferFrameLayout::new(&physical_channel(10), Some(&virtual_channel(1, multiplexing_protocol_data_unit(), false, None))), Err(ManagedParametersError::InvalidTransferFrameLength));
        assert_eq!(TransferFrameLayout::new(&physical_channel(11), Some(&virtual_channel(1, multiplexing_protocol_data_unit(), false, None))).map(|transfer_frame_layout| transfer_frame_layout.transfer_frame_data_field_length), Ok(3));
        assert_eq!(TransferFrameLayout::new(&physical_channel(8 + 2 + 2048), Some(&virtual_channel(1, DataFieldContent::BitstreamProtocolDataUnit { idle_pattern: &IDLE_PATTERN }, false, None))), Err(ManagedParametersError::InvalidTransferFrameLength));
        assert!(TransferFrameLayout::new(&physical_channel(8 + 2 + 2047), Some(&virtual_channel(1, DataFieldContent::BitstreamProtocolDataUnit { idle_pattern: &IDLE_PATTERN }, false, None))).is_ok());
    }
}
