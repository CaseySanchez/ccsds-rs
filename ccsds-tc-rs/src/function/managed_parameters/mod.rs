use ccsds_sdls_rs::protocol_data_unit::security_header::SECURITY_HEADER_MAXIMUM_LENGTH;
use ccsds_sdls_rs::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_LENGTH;
use ccsds_sdls_rs::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH;
use ccsds_sdls_rs::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH;

use crate::protocol_data_unit::tc_transfer_frame::TC_TRANSFER_FRAME_MAXIMUM_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::TRANSFER_FRAME_DATA_FIELD_MAXIMUM_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::SPACECRAFT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagedParametersError {
    InvalidMaximumTransferFrameLength,
    InvalidTransferFrameVersionNumber,
    InvalidSpacecraftIdentifier,
    InvalidVirtualChannelIdentifier,
    InvalidMultiplexerAccessPointIdentifier,
    InvalidMaximumFrameDataUnitLength,
    InvalidRepetitions,
    InvalidLengthOfSpaceDataLinkSecurityHeader,
    InvalidLengthOfSpaceDataLinkSecurityTrailer,
}

/// CCSDS 232.0-B-4 - 5.1 Managed Parameters for a Physical Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalChannelManagedParameters<'c> {
    pub maximum_transfer_frame_length: usize,
    pub transfer_frame_version_number: u8,
    pub valid_spacecraft_identifiers: &'c [u16],
    pub presence_of_frame_error_control: bool,
    pub maximum_number_of_transfer_frames_given_to_the_coding_sublayer_as_a_single_data_unit: usize,
    pub maximum_length_of_data_unit_given_to_the_coding_sublayer: usize,
    pub maximum_value_for_the_repetitions_parameter_to_the_coding_sublayer: u32,
}

impl PhysicalChannelManagedParameters<'_> {
    /// CCSDS 232.0-B-4 - 5.1 Managed Parameters for a Physical Channel
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        if self.maximum_transfer_frame_length > TC_TRANSFER_FRAME_MAXIMUM_LENGTH {
            return Err(ManagedParametersError::InvalidMaximumTransferFrameLength);
        }

        if self.transfer_frame_version_number != TRANSFER_FRAME_VERSION_NUMBER_VERSION_1 {
            return Err(ManagedParametersError::InvalidTransferFrameVersionNumber);
        }

        if self.valid_spacecraft_identifiers.iter().any(|spacecraft_identifier| *spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM) {
            return Err(ManagedParametersError::InvalidSpacecraftIdentifier);
        }

        Ok(())
    }
}

/// CCSDS 232.0-B-4 - 5.2 Managed Parameters for a Master Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelManagedParameters<'c> {
    pub maximum_transfer_frame_length: usize,
    pub spacecraft_identifier: u16,
    pub valid_virtual_channel_identifiers: &'c [u8],
}

impl MasterChannelManagedParameters<'_> {
    /// CCSDS 232.0-B-4 - 5.2 Managed Parameters for a Master Channel
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        if self.maximum_transfer_frame_length > TC_TRANSFER_FRAME_MAXIMUM_LENGTH {
            return Err(ManagedParametersError::InvalidMaximumTransferFrameLength);
        }

        if self.spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM {
            return Err(ManagedParametersError::InvalidSpacecraftIdentifier);
        }

        if self.valid_virtual_channel_identifiers.iter().any(|virtual_channel_identifier| *virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM) {
            return Err(ManagedParametersError::InvalidVirtualChannelIdentifier);
        }

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.spacecraft_identifier == master_channel_identifier.spacecraft_identifier
    }
}

/// CCSDS 232.0-B-4 - 5.3 Managed Parameters for a Virtual Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blocking {
    Permitted,
    Prohibited,
}

/// CCSDS 232.0-B-4 - 5.4 Managed Parameters for a MAP Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Segmentation {
    Permitted { maximum_multiplexer_access_point_service_data_unit_length: usize },
    Prohibited,
}

/// CCSDS 232.0-B-4 - 5.5 Managed Parameters for Packet Transfer
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketTransferManagedParameters<'c> {
    pub valid_packet_version_numbers: &'c [u8],
    pub maximum_packet_length: usize,
    pub incomplete_packets_required: bool,
}

/// CCSDS 232.0-B-4 - 6.6 Additional Managed Parameters for SDLS
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpaceDataLinkSecurityManagedParameters {
    pub length_of_space_data_link_security_header: usize,
    pub length_of_space_data_link_security_trailer: Option<usize>,
}

impl SpaceDataLinkSecurityManagedParameters {
    /// CCSDS 232.0-B-4 - 6.6 Additional Managed Parameters for SDLS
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

    /// CCSDS 232.0-B-4 - 6.3.5 Transfer Frame Data Field in a Frame with SDLS
    pub fn length(&self) -> usize {
        self.length_of_space_data_link_security_header + self.length_of_space_data_link_security_trailer.unwrap_or(0)
    }
}

/// CCSDS 232.0-B-4 - 5.3 Managed Parameters for a Virtual Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelDataFieldContent<'c> {
    Packets { blocking: Blocking, packet_transfer: PacketTransferManagedParameters<'c> },
    VirtualChannelAccessServiceDataUnit,
}

/// CCSDS 232.0-B-4 - 5.3 Managed Parameters for a Virtual Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresenceOfSegmentHeader<'c> {
    Present { valid_multiplexer_access_point_identifiers: &'c [u8] },
    Absent { data_field_content: VirtualChannelDataFieldContent<'c>, space_data_link_security: Option<SpaceDataLinkSecurityManagedParameters> },
}

/// CCSDS 232.0-B-4 - 5.3 Managed Parameters for a Virtual Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelManagedParameters<'c> {
    pub maximum_transfer_frame_length: usize,
    pub spacecraft_identifier: u16,
    pub virtual_channel_identifier: u8,
    pub presence_of_segment_header: PresenceOfSegmentHeader<'c>,
    pub repetitions_for_type_a_service: u32,
    pub repetitions_for_control_commands: u32,
}

impl VirtualChannelManagedParameters<'_> {
    /// CCSDS 232.0-B-4 - 5.3 Managed Parameters for a Virtual Channel
    pub fn validate(&self, physical_channel: &PhysicalChannelManagedParameters<'_>) -> Result<(), ManagedParametersError> {
        if self.maximum_transfer_frame_length > TC_TRANSFER_FRAME_MAXIMUM_LENGTH {
            return Err(ManagedParametersError::InvalidMaximumTransferFrameLength);
        }

        if self.spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM {
            return Err(ManagedParametersError::InvalidSpacecraftIdentifier);
        }

        if self.virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM {
            return Err(ManagedParametersError::InvalidVirtualChannelIdentifier);
        }

        if self.repetitions_for_type_a_service > physical_channel.maximum_value_for_the_repetitions_parameter_to_the_coding_sublayer || self.repetitions_for_control_commands > physical_channel.maximum_value_for_the_repetitions_parameter_to_the_coding_sublayer {
            return Err(ManagedParametersError::InvalidRepetitions);
        }

        match self.presence_of_segment_header {
            PresenceOfSegmentHeader::Present { valid_multiplexer_access_point_identifiers } => {
                if valid_multiplexer_access_point_identifiers.iter().any(|multiplexer_access_point_identifier| *multiplexer_access_point_identifier > MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM) {
                    return Err(ManagedParametersError::InvalidMultiplexerAccessPointIdentifier);
                }

                Ok(())
            },
            PresenceOfSegmentHeader::Absent { space_data_link_security: Some(space_data_link_security), .. } => space_data_link_security.validate(),
            PresenceOfSegmentHeader::Absent { space_data_link_security: None, .. } => Ok(()),
        }
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.spacecraft_identifier == global_virtual_channel_identifier.master_channel_identifier.spacecraft_identifier && self.virtual_channel_identifier == global_virtual_channel_identifier.virtual_channel_identifier
    }
}

/// CCSDS 232.0-B-4 - 5.4 Managed Parameters for a MAP Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointDataFieldContent<'c> {
    Packets { blocking: Blocking, packet_transfer: PacketTransferManagedParameters<'c> },
    MultiplexerAccessPointServiceDataUnit,
}

/// CCSDS 232.0-B-4 - 5.4 Managed Parameters for a MAP Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MultiplexerAccessPointChannelManagedParameters<'c> {
    pub maximum_frame_data_unit_length: usize,
    pub spacecraft_identifier: u16,
    pub virtual_channel_identifier: u8,
    pub multiplexer_access_point_identifier: u8,
    pub data_field_content: MultiplexerAccessPointDataFieldContent<'c>,
    pub segmentation: Segmentation,
    pub space_data_link_security: Option<SpaceDataLinkSecurityManagedParameters>,
}

impl MultiplexerAccessPointChannelManagedParameters<'_> {
    /// CCSDS 232.0-B-4 - 5.4 Managed Parameters for a MAP Channel
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        if self.maximum_frame_data_unit_length > TRANSFER_FRAME_DATA_FIELD_MAXIMUM_LENGTH {
            return Err(ManagedParametersError::InvalidMaximumFrameDataUnitLength);
        }

        if self.spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM {
            return Err(ManagedParametersError::InvalidSpacecraftIdentifier);
        }

        if self.virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM {
            return Err(ManagedParametersError::InvalidVirtualChannelIdentifier);
        }

        if self.multiplexer_access_point_identifier > MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM {
            return Err(ManagedParametersError::InvalidMultiplexerAccessPointIdentifier);
        }

        match self.space_data_link_security {
            Some(space_data_link_security) => space_data_link_security.validate(),
            None => Ok(()),
        }
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn matches(&self, global_multiplexer_access_point_identifier: &GlobalMultiplexerAccessPointIdentifier) -> bool {
        let global_virtual_channel_identifier = &global_multiplexer_access_point_identifier.global_virtual_channel_identifier;

        self.spacecraft_identifier == global_virtual_channel_identifier.master_channel_identifier.spacecraft_identifier && self.virtual_channel_identifier == global_virtual_channel_identifier.virtual_channel_identifier && self.multiplexer_access_point_identifier == global_multiplexer_access_point_identifier.multiplexer_access_point_identifier
    }
}

#[cfg(test)]
pub(crate) mod test {
    use crate::function::managed_parameters::Blocking;
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::MasterChannelManagedParameters;
    use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
    use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
    use crate::function::managed_parameters::PacketTransferManagedParameters;
    use crate::function::managed_parameters::PhysicalChannelManagedParameters;
    use crate::function::managed_parameters::PresenceOfSegmentHeader;
    use crate::function::managed_parameters::Segmentation;
    use crate::function::managed_parameters::SpaceDataLinkSecurityManagedParameters;
    use crate::function::managed_parameters::VirtualChannelDataFieldContent;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::service::GlobalMultiplexerAccessPointIdentifier;
    use crate::service::test::global_virtual_channel_identifier;

    pub(crate) const SPACECRAFT_IDENTIFIER: u16 = 0x2A;
    pub(crate) const VALID_SPACECRAFT_IDENTIFIERS: [u16; 1] = [SPACECRAFT_IDENTIFIER];
    pub(crate) const VALID_VIRTUAL_CHANNEL_IDENTIFIERS: [u8; 4] = [1, 2, 3, 4];
    pub(crate) const VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS: [u8; 2] = [5, 6];
    pub(crate) const VALID_PACKET_VERSION_NUMBERS: [u8; 1] = [0];

    pub(crate) const PACKET_TRANSFER: PacketTransferManagedParameters<'static> = PacketTransferManagedParameters { valid_packet_version_numbers: &VALID_PACKET_VERSION_NUMBERS, maximum_packet_length: 64, incomplete_packets_required: false };

    pub(crate) fn physical_channel(presence_of_frame_error_control: bool) -> PhysicalChannelManagedParameters<'static> {
        PhysicalChannelManagedParameters {
            maximum_transfer_frame_length: 1024,
            transfer_frame_version_number: 0,
            valid_spacecraft_identifiers: &VALID_SPACECRAFT_IDENTIFIERS,
            presence_of_frame_error_control,
            maximum_number_of_transfer_frames_given_to_the_coding_sublayer_as_a_single_data_unit: 1,
            maximum_length_of_data_unit_given_to_the_coding_sublayer: 1024,
            maximum_value_for_the_repetitions_parameter_to_the_coding_sublayer: 3,
        }
    }

    pub(crate) fn master_channel() -> MasterChannelManagedParameters<'static> {
        MasterChannelManagedParameters { maximum_transfer_frame_length: 1024, spacecraft_identifier: SPACECRAFT_IDENTIFIER, valid_virtual_channel_identifiers: &VALID_VIRTUAL_CHANNEL_IDENTIFIERS }
    }

    pub(crate) fn virtual_channel(virtual_channel_identifier: u8, presence_of_segment_header: PresenceOfSegmentHeader<'static>) -> VirtualChannelManagedParameters<'static> {
        VirtualChannelManagedParameters {
            maximum_transfer_frame_length: 1024,
            spacecraft_identifier: SPACECRAFT_IDENTIFIER,
            virtual_channel_identifier,
            presence_of_segment_header,
            repetitions_for_type_a_service: 2,
            repetitions_for_control_commands: 3,
        }
    }

    pub(crate) fn multiplexer_access_point_channel(multiplexer_access_point_identifier: u8, data_field_content: MultiplexerAccessPointDataFieldContent<'static>, maximum_frame_data_unit_length: usize, space_data_link_security: Option<SpaceDataLinkSecurityManagedParameters>) -> MultiplexerAccessPointChannelManagedParameters<'static> {
        MultiplexerAccessPointChannelManagedParameters {
            maximum_frame_data_unit_length,
            spacecraft_identifier: SPACECRAFT_IDENTIFIER,
            virtual_channel_identifier: 1,
            multiplexer_access_point_identifier,
            data_field_content,
            segmentation: Segmentation::Permitted { maximum_multiplexer_access_point_service_data_unit_length: 64 },
            space_data_link_security,
        }
    }

    #[test]
    fn validates_physical_channel() {
        assert_eq!(physical_channel(true).validate(), Ok(()));

        let mut invalid = physical_channel(true);

        invalid.maximum_transfer_frame_length = 1025;

        assert_eq!(invalid.validate(), Err(ManagedParametersError::InvalidMaximumTransferFrameLength));

        let mut invalid = physical_channel(true);

        invalid.transfer_frame_version_number = 1;

        assert_eq!(invalid.validate(), Err(ManagedParametersError::InvalidTransferFrameVersionNumber));

        let mut invalid = physical_channel(true);

        invalid.valid_spacecraft_identifiers = &[0x400];

        assert_eq!(invalid.validate(), Err(ManagedParametersError::InvalidSpacecraftIdentifier));
    }

    #[test]
    fn validates_master_channel() {
        assert_eq!(master_channel().validate(), Ok(()));

        let mut invalid = master_channel();

        invalid.valid_virtual_channel_identifiers = &[64];

        assert_eq!(invalid.validate(), Err(ManagedParametersError::InvalidVirtualChannelIdentifier));

        let mut invalid = master_channel();

        invalid.spacecraft_identifier = 0x400;

        assert_eq!(invalid.validate(), Err(ManagedParametersError::InvalidSpacecraftIdentifier));
    }

    #[test]
    fn validates_virtual_channel() {
        let physical_channel = physical_channel(true);
        let virtual_channel_access = PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit, space_data_link_security: None };

        assert_eq!(virtual_channel(1, virtual_channel_access).validate(&physical_channel), Ok(()));
        assert_eq!(virtual_channel(64, virtual_channel_access).validate(&physical_channel), Err(ManagedParametersError::InvalidVirtualChannelIdentifier));
        assert_eq!(virtual_channel(1, PresenceOfSegmentHeader::Present { valid_multiplexer_access_point_identifiers: &[64] }).validate(&physical_channel), Err(ManagedParametersError::InvalidMultiplexerAccessPointIdentifier));

        let packets = PresenceOfSegmentHeader::Absent {
            data_field_content: VirtualChannelDataFieldContent::Packets { blocking: Blocking::Permitted, packet_transfer: PACKET_TRANSFER },
            space_data_link_security: Some(SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 1, length_of_space_data_link_security_trailer: None }),
        };

        assert_eq!(virtual_channel(1, packets).validate(&physical_channel), Err(ManagedParametersError::InvalidLengthOfSpaceDataLinkSecurityHeader));

        let mut invalid = virtual_channel(1, virtual_channel_access);

        invalid.repetitions_for_control_commands = 4;

        assert_eq!(invalid.validate(&physical_channel), Err(ManagedParametersError::InvalidRepetitions));

        let mut invalid = virtual_channel(1, virtual_channel_access);

        invalid.maximum_transfer_frame_length = 1025;

        assert_eq!(invalid.validate(&physical_channel), Err(ManagedParametersError::InvalidMaximumTransferFrameLength));
        assert!(virtual_channel(1, virtual_channel_access).matches(&global_virtual_channel_identifier(0x2A, 1)));
        assert!(!virtual_channel(1, virtual_channel_access).matches(&global_virtual_channel_identifier(0x2A, 2)));
    }

    #[test]
    fn validates_multiplexer_access_point_channel() {
        let multiplexer_access_point_channel = multiplexer_access_point_channel(5, MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 1019, None);

        assert_eq!(multiplexer_access_point_channel.validate(), Ok(()));
        assert!(multiplexer_access_point_channel.matches(&GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 1), multiplexer_access_point_identifier: 5 }));

        let mut invalid = multiplexer_access_point_channel;

        invalid.maximum_frame_data_unit_length = 1020;

        assert_eq!(invalid.validate(), Err(ManagedParametersError::InvalidMaximumFrameDataUnitLength));

        let mut invalid = multiplexer_access_point_channel;

        invalid.multiplexer_access_point_identifier = 64;

        assert_eq!(invalid.validate(), Err(ManagedParametersError::InvalidMultiplexerAccessPointIdentifier));

        let mut invalid = multiplexer_access_point_channel;

        invalid.space_data_link_security = Some(SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 6, length_of_space_data_link_security_trailer: Some(4) });

        assert_eq!(invalid.validate(), Err(ManagedParametersError::InvalidLengthOfSpaceDataLinkSecurityTrailer));
    }
}
