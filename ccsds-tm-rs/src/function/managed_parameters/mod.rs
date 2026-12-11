use ccsds_sdls_rs::protocol_data_unit::security_header::SECURITY_HEADER_MAXIMUM_LENGTH;
use ccsds_sdls_rs::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_LENGTH;
use ccsds_sdls_rs::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH;
use ccsds_sdls_rs::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH;

use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::SPACECRAFT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TRANSFER_FRAME_SECONDARY_HEADER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;

/// CCSDS 132.0-B-3 - 3.2.2 Packet
pub const PACKET_VERSION_NUMBER_MAXIMUM: u8 = 0b111;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagedParametersError {
    InvalidTransferFrameLength,
    InvalidTransferFrameVersionNumber,
    InvalidSpacecraftIdentifier,
    InvalidVirtualChannelIdentifier,
    InvalidFrameSecondaryHeaderLength,
    InvalidPacketVersionNumber,
    InvalidMaximumPacketLength,
    InvalidLengthOfSpaceDataLinkSecurityHeader,
    InvalidLengthOfSpaceDataLinkSecurityTrailer,
    SimultaneousFrameSecondaryHeaderServices,
    SimultaneousOperationalControlFieldServices,
}

/// CCSDS 132.0-B-3 - 5.1 Managed Parameters for a Physical Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalChannelManagedParameters<'c> {
    pub physical_channel_name: &'c str,
    pub transfer_frame_length: usize,
    pub transfer_frame_version_number: u8,
    pub valid_spacecraft_identifiers: &'c [u16],
    pub presence_of_frame_error_control: bool,
}

impl PhysicalChannelManagedParameters<'_> {
    /// CCSDS 132.0-B-3 - 5.1 Managed Parameters for a Physical Channel
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        if self.transfer_frame_length < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + self.frame_error_control_field_length() {
            return Err(ManagedParametersError::InvalidTransferFrameLength);
        }

        if self.transfer_frame_version_number != TRANSFER_FRAME_VERSION_NUMBER_VERSION_1 {
            return Err(ManagedParametersError::InvalidTransferFrameVersionNumber);
        }

        if self.valid_spacecraft_identifiers.iter().any(|spacecraft_identifier| *spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM) {
            return Err(ManagedParametersError::InvalidSpacecraftIdentifier);
        }

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.6.1 General
    pub fn frame_error_control_field_length(&self) -> usize {
        if self.presence_of_frame_error_control { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 }
    }

    /// CCSDS 132.0-B-3 - 4.3.6.3 Master Channel Demultiplexing Function
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        master_channel_identifier.transfer_frame_version_number == self.transfer_frame_version_number && self.valid_spacecraft_identifiers.contains(&master_channel_identifier.spacecraft_identifier)
    }
}

/// CCSDS 132.0-B-3 - 5.2 Managed Parameters for a Master Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelManagedParameters<'c> {
    pub spacecraft_identifier: u16,
    pub valid_virtual_channel_identifiers: &'c [u8],
    pub master_channel_frame_secondary_header_length: Option<usize>,
    pub presence_of_master_channel_operational_control_field: bool,
}

impl MasterChannelManagedParameters<'_> {
    /// CCSDS 132.0-B-3 - 5.2 Managed Parameters for a Master Channel
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        if self.spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM {
            return Err(ManagedParametersError::InvalidSpacecraftIdentifier);
        }

        if self.valid_virtual_channel_identifiers.iter().any(|virtual_channel_identifier| *virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM) {
            return Err(ManagedParametersError::InvalidVirtualChannelIdentifier);
        }

        if let Some(master_channel_frame_secondary_header_length) = self.master_channel_frame_secondary_header_length
            && !(TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH..=TRANSFER_FRAME_SECONDARY_HEADER_MAXIMUM_LENGTH).contains(&master_channel_frame_secondary_header_length)
        {
            return Err(ManagedParametersError::InvalidFrameSecondaryHeaderLength);
        }

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.spacecraft_identifier == master_channel_identifier.spacecraft_identifier
    }
}

/// CCSDS 132.0-B-3 - 4.2.2.5 Packet Processing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdlePacket {
    SpacePacket,
    EncapsulationPacket,
}

/// CCSDS 132.0-B-3 - 5.4 Managed Parameters for Packet Transfer
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketTransferManagedParameters<'c> {
    pub valid_packet_version_numbers: &'c [u8],
    pub maximum_packet_length: usize,
    pub incomplete_packets_required: bool,
    pub idle_packet: IdlePacket,
}

impl PacketTransferManagedParameters<'_> {
    /// CCSDS 132.0-B-3 - 5.4 Managed Parameters for Packet Transfer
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

/// CCSDS 132.0-B-3 - 5.3 Managed Parameters for a Virtual Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataFieldContent<'c> {
    Packets(PacketTransferManagedParameters<'c>),
    VirtualChannelAccessServiceDataUnit,
}

/// CCSDS 132.0-B-3 - 6.6.2 Additional Managed Parameters for a Virtual Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpaceDataLinkSecurityManagedParameters {
    pub length_of_space_data_link_security_header: usize,
    pub length_of_space_data_link_security_trailer: Option<usize>,
}

impl SpaceDataLinkSecurityManagedParameters {
    /// CCSDS 132.0-B-3 - 6.6.2 Additional Managed Parameters for a Virtual Channel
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

/// CCSDS 132.0-B-3 - 5.3 Managed Parameters for a Virtual Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelManagedParameters<'c> {
    pub spacecraft_identifier: u16,
    pub virtual_channel_identifier: u8,
    pub data_field_content: DataFieldContent<'c>,
    pub virtual_channel_frame_secondary_header_length: Option<usize>,
    pub presence_of_virtual_channel_operational_control_field: bool,
    pub space_data_link_security: Option<SpaceDataLinkSecurityManagedParameters>,
}

impl VirtualChannelManagedParameters<'_> {
    /// CCSDS 132.0-B-3 - 5.3 Managed Parameters for a Virtual Channel
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        if self.spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM {
            return Err(ManagedParametersError::InvalidSpacecraftIdentifier);
        }

        if self.virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM {
            return Err(ManagedParametersError::InvalidVirtualChannelIdentifier);
        }

        if let Some(virtual_channel_frame_secondary_header_length) = self.virtual_channel_frame_secondary_header_length
            && !(TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH..=TRANSFER_FRAME_SECONDARY_HEADER_MAXIMUM_LENGTH).contains(&virtual_channel_frame_secondary_header_length)
        {
            return Err(ManagedParametersError::InvalidFrameSecondaryHeaderLength);
        }

        if let DataFieldContent::Packets(packet_transfer) = &self.data_field_content
            && let Err(managed_parameters_error) = packet_transfer.validate()
        {
            return Err(managed_parameters_error);
        }

        match &self.space_data_link_security {
            Some(space_data_link_security) => space_data_link_security.validate(),
            None => Ok(()),
        }
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.spacecraft_identifier == global_virtual_channel_identifier.master_channel_identifier.spacecraft_identifier && self.virtual_channel_identifier == global_virtual_channel_identifier.virtual_channel_identifier
    }
}

/// CCSDS 132.0-B-3 - 4.1.1 TM Transfer Frame
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferFrameLayout {
    pub transfer_frame_length: usize,
    pub transfer_frame_secondary_header_length: usize,
    pub security_header_length: usize,
    pub transfer_frame_data_field_length: usize,
    pub security_trailer_length: usize,
    pub operational_control_field_length: usize,
    pub frame_error_control_field_length: usize,
}

impl TransferFrameLayout {
    /// CCSDS 132.0-B-3 - 6.3 TM Transfer Frame with SDLS
    pub fn new(physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel: &MasterChannelManagedParameters<'_>, virtual_channel: Option<&VirtualChannelManagedParameters<'_>>) -> Result<Self, ManagedParametersError> {
        let (virtual_channel_frame_secondary_header_length, presence_of_virtual_channel_operational_control_field, space_data_link_security) = match virtual_channel {
            Some(virtual_channel) => (virtual_channel.virtual_channel_frame_secondary_header_length, virtual_channel.presence_of_virtual_channel_operational_control_field, virtual_channel.space_data_link_security),
            None => (None, false, None),
        };

        let transfer_frame_secondary_header_length = match (master_channel.master_channel_frame_secondary_header_length, virtual_channel_frame_secondary_header_length) {
            (Some(_), Some(_)) => return Err(ManagedParametersError::SimultaneousFrameSecondaryHeaderServices),
            (Some(transfer_frame_secondary_header_length), None) => transfer_frame_secondary_header_length,
            (None, Some(transfer_frame_secondary_header_length)) => transfer_frame_secondary_header_length,
            (None, None) => 0,
        };

        if master_channel.presence_of_master_channel_operational_control_field && presence_of_virtual_channel_operational_control_field {
            return Err(ManagedParametersError::SimultaneousOperationalControlFieldServices);
        }

        let operational_control_field_length = if master_channel.presence_of_master_channel_operational_control_field || presence_of_virtual_channel_operational_control_field { OPERATIONAL_CONTROL_FIELD_LENGTH } else { 0 };

        let (security_header_length, security_trailer_length) = match space_data_link_security {
            Some(space_data_link_security) => (space_data_link_security.length_of_space_data_link_security_header, space_data_link_security.length_of_space_data_link_security_trailer.unwrap_or(0)),
            None => (0, 0),
        };

        let frame_error_control_field_length = physical_channel.frame_error_control_field_length();
        let overhead_length = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + transfer_frame_secondary_header_length + security_header_length + security_trailer_length + operational_control_field_length + frame_error_control_field_length;

        if overhead_length > physical_channel.transfer_frame_length {
            return Err(ManagedParametersError::InvalidTransferFrameLength);
        }

        Ok(Self {
            transfer_frame_length: physical_channel.transfer_frame_length,
            transfer_frame_secondary_header_length,
            security_header_length,
            transfer_frame_data_field_length: physical_channel.transfer_frame_length - overhead_length,
            security_trailer_length,
            operational_control_field_length,
            frame_error_control_field_length,
        })
    }

    /// CCSDS 132.0-B-3 - 6.3.4 Security Header
    pub fn security_header_start(&self) -> usize {
        TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + self.transfer_frame_secondary_header_length
    }

    /// CCSDS 132.0-B-3 - 6.3.5 Transfer Frame Data Field in a Frame with SDLS
    pub fn transfer_frame_data_field_start(&self) -> usize {
        self.security_header_start() + self.security_header_length
    }

    /// CCSDS 132.0-B-3 - 6.3.5 Transfer Frame Data Field in a Frame with SDLS
    pub fn transfer_frame_data_field_end(&self) -> usize {
        self.transfer_frame_data_field_start() + self.transfer_frame_data_field_length
    }

    /// CCSDS 132.0-B-3 - 6.3.7 Operational Control Field in a Frame with SDLS
    pub fn operational_control_field_start(&self) -> usize {
        self.transfer_frame_data_field_end() + self.security_trailer_length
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

    const VALID_SPACECRAFT_IDENTIFIERS: [u16; 1] = [1];
    const VALID_VIRTUAL_CHANNEL_IDENTIFIERS: [u8; 2] = [0, 1];
    const VALID_PACKET_VERSION_NUMBERS: [u8; 1] = [0];

    pub(crate) fn physical_channel(transfer_frame_length: usize) -> PhysicalChannelManagedParameters<'static> {
        PhysicalChannelManagedParameters { physical_channel_name: "test", transfer_frame_length, transfer_frame_version_number: 0, valid_spacecraft_identifiers: &VALID_SPACECRAFT_IDENTIFIERS, presence_of_frame_error_control: true }
    }

    pub(crate) fn master_channel(master_channel_frame_secondary_header_length: Option<usize>, presence_of_master_channel_operational_control_field: bool) -> MasterChannelManagedParameters<'static> {
        MasterChannelManagedParameters { spacecraft_identifier: 1, valid_virtual_channel_identifiers: &VALID_VIRTUAL_CHANNEL_IDENTIFIERS, master_channel_frame_secondary_header_length, presence_of_master_channel_operational_control_field }
    }

    pub(crate) fn virtual_channel(virtual_channel_frame_secondary_header_length: Option<usize>, presence_of_virtual_channel_operational_control_field: bool, space_data_link_security: Option<SpaceDataLinkSecurityManagedParameters>) -> VirtualChannelManagedParameters<'static> {
        VirtualChannelManagedParameters {
            spacecraft_identifier: 1,
            virtual_channel_identifier: 1,
            data_field_content: DataFieldContent::Packets(PacketTransferManagedParameters { valid_packet_version_numbers: &VALID_PACKET_VERSION_NUMBERS, maximum_packet_length: 64, incomplete_packets_required: false, idle_packet: IdlePacket::SpacePacket }),
            virtual_channel_frame_secondary_header_length,
            presence_of_virtual_channel_operational_control_field,
            space_data_link_security,
        }
    }

    #[test]
    fn validates_physical_channel() {
        assert_eq!(physical_channel(8).validate(), Ok(()));
        assert_eq!(physical_channel(7).validate(), Err(ManagedParametersError::InvalidTransferFrameLength));
        assert_eq!(PhysicalChannelManagedParameters { transfer_frame_version_number: 1, ..physical_channel(8) }.validate(), Err(ManagedParametersError::InvalidTransferFrameVersionNumber));
        assert_eq!(PhysicalChannelManagedParameters { valid_spacecraft_identifiers: &[0x400], ..physical_channel(8) }.validate(), Err(ManagedParametersError::InvalidSpacecraftIdentifier));
        assert!(physical_channel(8).matches(&master_channel_identifier(1)));
        assert!(!physical_channel(8).matches(&master_channel_identifier(2)));
    }

    #[test]
    fn validates_master_channel() {
        assert_eq!(master_channel(Some(2), true).validate(), Ok(()));
        assert_eq!(master_channel(Some(1), false).validate(), Err(ManagedParametersError::InvalidFrameSecondaryHeaderLength));
        assert_eq!(master_channel(Some(65), false).validate(), Err(ManagedParametersError::InvalidFrameSecondaryHeaderLength));
        assert_eq!(MasterChannelManagedParameters { valid_virtual_channel_identifiers: &[8], ..master_channel(None, false) }.validate(), Err(ManagedParametersError::InvalidVirtualChannelIdentifier));
        assert_eq!(MasterChannelManagedParameters { spacecraft_identifier: 0x400, ..master_channel(None, false) }.validate(), Err(ManagedParametersError::InvalidSpacecraftIdentifier));
    }

    #[test]
    fn validates_virtual_channel() {
        assert_eq!(virtual_channel(Some(4), true, None).validate(), Ok(()));
        assert_eq!(virtual_channel(Some(1), false, None).validate(), Err(ManagedParametersError::InvalidFrameSecondaryHeaderLength));
        assert_eq!(VirtualChannelManagedParameters { virtual_channel_identifier: 8, ..virtual_channel(None, false, None) }.validate(), Err(ManagedParametersError::InvalidVirtualChannelIdentifier));
        assert_eq!(VirtualChannelManagedParameters { data_field_content: DataFieldContent::Packets(PacketTransferManagedParameters { valid_packet_version_numbers: &[8], maximum_packet_length: 64, incomplete_packets_required: false, idle_packet: IdlePacket::SpacePacket }), ..virtual_channel(None, false, None) }.validate(), Err(ManagedParametersError::InvalidPacketVersionNumber));
        assert_eq!(virtual_channel(None, false, Some(SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 1, length_of_space_data_link_security_trailer: None })).validate(), Err(ManagedParametersError::InvalidLengthOfSpaceDataLinkSecurityHeader));
        assert!(virtual_channel(None, false, None).matches(&global_virtual_channel_identifier(1, 1)));
        assert!(!virtual_channel(None, false, None).matches(&global_virtual_channel_identifier(1, 0)));
    }

    #[test]
    fn computes_transfer_frame_layout() {
        let space_data_link_security = SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 6, length_of_space_data_link_security_trailer: Some(8) };

        let transfer_frame_layout = match TransferFrameLayout::new(&physical_channel(64), &master_channel(None, true), Some(&virtual_channel(Some(4), false, Some(space_data_link_security)))) {
            Ok(transfer_frame_layout) => transfer_frame_layout,
            Err(managed_parameters_error) => panic!("invalid transfer frame layout: {:?}", managed_parameters_error),
        };

        assert_eq!(transfer_frame_layout.transfer_frame_secondary_header_length, 4);
        assert_eq!(transfer_frame_layout.security_header_start(), 10);
        assert_eq!(transfer_frame_layout.transfer_frame_data_field_start(), 16);
        assert_eq!(transfer_frame_layout.transfer_frame_data_field_length, 64 - 6 - 4 - 6 - 8 - 4 - 2);
        assert_eq!(transfer_frame_layout.operational_control_field_start(), 58);
    }

    #[test]
    fn rejects_simultaneous_services() {
        assert_eq!(TransferFrameLayout::new(&physical_channel(64), &master_channel(Some(2), false), Some(&virtual_channel(Some(2), false, None))), Err(ManagedParametersError::SimultaneousFrameSecondaryHeaderServices));
        assert_eq!(TransferFrameLayout::new(&physical_channel(64), &master_channel(None, true), Some(&virtual_channel(None, true, None))), Err(ManagedParametersError::SimultaneousOperationalControlFieldServices));
        assert_eq!(TransferFrameLayout::new(&physical_channel(12), &master_channel(Some(4), true), None), Err(ManagedParametersError::InvalidTransferFrameLength));
    }
}
