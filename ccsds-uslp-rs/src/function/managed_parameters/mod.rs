use ccsds_sdls_rs::protocol_data_unit::security_header::SECURITY_HEADER_MAXIMUM_LENGTH;
use ccsds_sdls_rs::protocol_data_unit::security_header::SECURITY_PARAMETER_INDEX_LENGTH;
use ccsds_sdls_rs::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MAXIMUM_LENGTH;
use ccsds_sdls_rs::protocol_data_unit::security_trailer::MESSAGE_AUTHENTICATION_CODE_MINIMUM_LENGTH;

use crate::protocol_data_unit::truncated_transfer_frame::TRUNCATED_TRANSFER_FRAME_LENGTH_MAXIMUM;
use crate::protocol_data_unit::truncated_transfer_frame::TRUNCATED_TRANSFER_FRAME_LENGTH_MINIMUM;
use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::TRANSFER_FRAME_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::TRANSFER_FRAME_DATA_FIELD_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::SourceOrDestinationIdentifier;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_4;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_FRAME_COUNT_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::ServiceType;

/// CCSDS 732.1-B-3 - 5.6 Managed Parameters for Packet Transfer
pub const PACKET_VERSION_NUMBER_MAXIMUM: u8 = 0b111;

/// CCSDS 732.1-B-3 - D1.2.4 General Requirements
pub const TRUNCATED_TRANSFER_FRAME_LENGTH_WITH_SPACE_DATA_LINK_SECURITY_MINIMUM: usize = 28;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagedParametersError {
    InvalidTransferFrameLength,
    InvalidTransferFrameVersionNumber,
    InvalidTransferFrameType,
    InvalidInsertZoneLength,
    InvalidMaximumNumberOfTransferFrames,
    InvalidVirtualChannelIdentifier,
    InvalidMultiplexerAccessPointIdentifier,
    InvalidVirtualChannelCountLength,
    InvalidCommunicationsOperationProcedureInEffect,
    InvalidTruncatedTransferFrameLength,
    InvalidUnifiedSpaceDataLinkProtocolIdentifier,
    InvalidInclusionOfOperationalControlField,
    InvalidPacketVersionNumber,
    InvalidMaximumPacketLength,
    InvalidIdlePattern,
    InvalidRepetitions,
    InvalidLengthOfSpaceDataLinkSecurityHeader,
    InvalidLengthOfSpaceDataLinkSecurityTrailer,
}

/// CCSDS 732.1-B-3 - 5.2 Managed Parameters for a Physical Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFrameType {
    FixedLength,
    VariableLength,
}

/// CCSDS 732.1-B-3 - 5.2 Managed Parameters for a Physical Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalChannelManagedParameters<'c> {
    pub physical_channel_name: &'c str,
    pub physical_channel_transfer_frame_type: TransferFrameType,
    pub transfer_frame_length: usize,
    pub transfer_frame_version_number: u8,
    pub presence_of_insert_zone: bool,
    pub insert_zone_length: usize,
    pub presence_of_frame_error_control: bool,
    pub maximum_number_of_transfer_frames_given_to_the_coding_sublayer_as_a_single_data_unit: usize,
    pub maximum_value_of_the_repetitions_parameter_to_the_coding_sublayer: u32,
    pub only_idle_data_unified_space_data_link_protocol_identifier: u8,
    pub control_commands_unified_space_data_link_protocol_identifier: u8,
}

impl PhysicalChannelManagedParameters<'_> {
    /// CCSDS 732.1-B-3 - 5.2 Managed Parameters for a Physical Channel
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        if self.transfer_frame_length <= TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM + TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM || self.transfer_frame_length > TRANSFER_FRAME_LENGTH_MAXIMUM {
            return Err(ManagedParametersError::InvalidTransferFrameLength);
        }

        if self.transfer_frame_version_number != TRANSFER_FRAME_VERSION_NUMBER_VERSION_4 {
            return Err(ManagedParametersError::InvalidTransferFrameVersionNumber);
        }

        if self.presence_of_insert_zone && (self.physical_channel_transfer_frame_type != TransferFrameType::FixedLength || self.insert_zone_length == 0) {
            return Err(ManagedParametersError::InvalidInsertZoneLength);
        }

        if self.maximum_number_of_transfer_frames_given_to_the_coding_sublayer_as_a_single_data_unit == 0 {
            return Err(ManagedParametersError::InvalidMaximumNumberOfTransferFrames);
        }

        if self.only_idle_data_unified_space_data_link_protocol_identifier > UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER_MAXIMUM || self.control_commands_unified_space_data_link_protocol_identifier > UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER_MAXIMUM {
            return Err(ManagedParametersError::InvalidUnifiedSpaceDataLinkProtocolIdentifier);
        }

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.1.3 Transfer Frame Insert Zone
    pub fn insert_zone_length(&self) -> Option<usize> {
        if self.presence_of_insert_zone { Some(self.insert_zone_length) } else { None }
    }

    /// CCSDS 732.1-B-3 - 4.1.3 Transfer Frame Insert Zone
    pub fn transfer_frame_insert_zone_length(&self) -> usize {
        self.insert_zone_length().unwrap_or(0)
    }

    /// CCSDS 732.1-B-3 - 4.1.6 Frame Error Control Field
    pub fn frame_error_control_field_length(&self) -> usize {
        if self.presence_of_frame_error_control { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 }
    }
}

/// CCSDS 732.1-B-3 - 5.3 Managed Parameters for a Master Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelManagedParameters<'c> {
    pub master_channel_transfer_frame_type: TransferFrameType,
    pub spacecraft_identifier: u16,
    pub source_or_destination_identifier: SourceOrDestinationIdentifier,
    pub valid_virtual_channel_identifiers: &'c [u8],
    pub inclusion_of_operational_control_field_required: bool,
}

impl MasterChannelManagedParameters<'_> {
    /// CCSDS 732.1-B-3 - 5.3 Managed Parameters for a Master Channel
    pub fn validate(&self, physical_channel: &PhysicalChannelManagedParameters<'_>) -> Result<(), ManagedParametersError> {
        if physical_channel.physical_channel_transfer_frame_type == TransferFrameType::FixedLength && self.master_channel_transfer_frame_type != TransferFrameType::FixedLength {
            return Err(ManagedParametersError::InvalidTransferFrameType);
        }

        if self.valid_virtual_channel_identifiers.iter().any(|virtual_channel_identifier| *virtual_channel_identifier >= VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA) {
            return Err(ManagedParametersError::InvalidVirtualChannelIdentifier);
        }

        if self.inclusion_of_operational_control_field_required && self.master_channel_transfer_frame_type != TransferFrameType::FixedLength {
            return Err(ManagedParametersError::InvalidInclusionOfOperationalControlField);
        }

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 5.3 Managed Parameters for a Master Channel
    pub fn valid_virtual_channel_identifier(&self, virtual_channel_identifier: u8) -> bool {
        virtual_channel_identifier == VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA || self.valid_virtual_channel_identifiers.contains(&virtual_channel_identifier)
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn master_channel_identifier(&self) -> MasterChannelIdentifier {
        MasterChannelIdentifier { transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER_VERSION_4, spacecraft_identifier: self.spacecraft_identifier }
    }
}

/// CCSDS 732.1-B-3 - 5.4 Managed Parameters for a Virtual Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommunicationsOperationProcedureInEffect {
    CommunicationsOperationProcedure1,
    None,
}

/// CCSDS 732.1-B-3 - 5.6 Managed Parameters for Packet Transfer
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketTransferManagedParameters<'c> {
    pub valid_packet_version_numbers: &'c [u8],
    pub maximum_packet_length: usize,
    pub incomplete_packets_required: bool,
}

impl PacketTransferManagedParameters<'_> {
    /// CCSDS 732.1-B-3 - 5.6 Managed Parameters for Packet Transfer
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

/// CCSDS 732.1-B-3 - 5.5 Managed Parameters for a MAP Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointDataFieldContent<'c> {
    Packets { packet_transfer: PacketTransferManagedParameters<'c> },
    MultiplexerAccessPointAccessServiceDataUnit { idle_pattern: &'c [u8] },
    OctetStreamData,
}

/// CCSDS 732.1-B-3 - 5.5 Managed Parameters for a MAP Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MultiplexerAccessPointChannelManagedParameters<'c> {
    pub multiplexer_access_point_identifier: u8,
    pub data_field_content: MultiplexerAccessPointDataFieldContent<'c>,
    pub unified_space_data_link_protocol_identifier: u8,
}

impl MultiplexerAccessPointChannelManagedParameters<'_> {
    /// CCSDS 732.1-B-3 - 5.5 Managed Parameters for a MAP Channel
    pub fn validate(&self, virtual_channel_transfer_frame_type: TransferFrameType) -> Result<(), ManagedParametersError> {
        if self.multiplexer_access_point_identifier > MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM {
            return Err(ManagedParametersError::InvalidMultiplexerAccessPointIdentifier);
        }

        if self.unified_space_data_link_protocol_identifier > UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER_MAXIMUM {
            return Err(ManagedParametersError::InvalidUnifiedSpaceDataLinkProtocolIdentifier);
        }

        match self.data_field_content {
            MultiplexerAccessPointDataFieldContent::Packets { packet_transfer } => packet_transfer.validate(),
            MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointAccessServiceDataUnit { idle_pattern } => {
                if idle_pattern.is_empty() {
                    return Err(ManagedParametersError::InvalidIdlePattern);
                }

                Ok(())
            },
            MultiplexerAccessPointDataFieldContent::OctetStreamData => {
                if virtual_channel_transfer_frame_type == TransferFrameType::FixedLength {
                    return Err(ManagedParametersError::InvalidTransferFrameType);
                }

                Ok(())
            },
        }
    }
}

/// CCSDS 732.1-B-3 - 5.4 Managed Parameters for a Virtual Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelDataFieldContent<'c> {
    Packets { packet_transfer: PacketTransferManagedParameters<'c>, unified_space_data_link_protocol_identifier: u8 },
    VirtualChannelAccessServiceDataUnit { idle_pattern: &'c [u8], unified_space_data_link_protocol_identifier: u8 },
    MultiplexerAccessPointChannels { multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>] },
}

/// CCSDS 732.1-B-3 - 6.6 Additional Managed Parameters for SDLS
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpaceDataLinkSecurityManagedParameters {
    pub length_of_space_data_link_security_header: usize,
    pub length_of_space_data_link_security_trailer: Option<usize>,
}

impl SpaceDataLinkSecurityManagedParameters {
    /// CCSDS 732.1-B-3 - 6.6 Additional Managed Parameters for SDLS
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

/// CCSDS 732.1-B-3 - 5.4 Managed Parameters for a Virtual Channel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelManagedParameters<'c> {
    pub virtual_channel_transfer_frame_type: TransferFrameType,
    pub spacecraft_identifier: u16,
    pub virtual_channel_identifier: u8,
    pub virtual_channel_count_length_for_sequence_control_quality_of_service: u8,
    pub virtual_channel_count_length_for_expedited_quality_of_service: u8,
    pub communications_operation_procedure_in_effect: CommunicationsOperationProcedureInEffect,
    pub truncated_transfer_frame_length: Option<usize>,
    pub data_field_content: VirtualChannelDataFieldContent<'c>,
    pub inclusion_of_operational_control_field_allowed: bool,
    pub inclusion_of_operational_control_field_required: bool,
    pub repetitions_for_sequence_controlled_service: u32,
    pub repetitions_for_control_commands: u32,
    pub space_data_link_security: Option<SpaceDataLinkSecurityManagedParameters>,
}

impl<'c> VirtualChannelManagedParameters<'c> {
    /// CCSDS 732.1-B-3 - 5.4 Managed Parameters for a Virtual Channel
    pub fn validate(&self, physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel: &MasterChannelManagedParameters<'_>) -> Result<(), ManagedParametersError> {
        if self.virtual_channel_identifier >= VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA || self.spacecraft_identifier != master_channel.spacecraft_identifier || !master_channel.valid_virtual_channel_identifiers.contains(&self.virtual_channel_identifier) {
            return Err(ManagedParametersError::InvalidVirtualChannelIdentifier);
        }

        let fixed_length = physical_channel.physical_channel_transfer_frame_type == TransferFrameType::FixedLength || master_channel.master_channel_transfer_frame_type == TransferFrameType::FixedLength;

        if fixed_length && self.virtual_channel_transfer_frame_type != TransferFrameType::FixedLength {
            return Err(ManagedParametersError::InvalidTransferFrameType);
        }

        if self.virtual_channel_count_length_for_sequence_control_quality_of_service > VIRTUAL_CHANNEL_FRAME_COUNT_LENGTH_MAXIMUM || self.virtual_channel_count_length_for_expedited_quality_of_service > VIRTUAL_CHANNEL_FRAME_COUNT_LENGTH_MAXIMUM {
            return Err(ManagedParametersError::InvalidVirtualChannelCountLength);
        }

        if self.communications_operation_procedure_in_effect == CommunicationsOperationProcedureInEffect::CommunicationsOperationProcedure1 {
            if self.virtual_channel_count_length_for_sequence_control_quality_of_service != 1 {
                return Err(ManagedParametersError::InvalidVirtualChannelCountLength);
            }

            if self.virtual_channel_transfer_frame_type != TransferFrameType::VariableLength || self.truncated_transfer_frame_length.is_some() {
                return Err(ManagedParametersError::InvalidCommunicationsOperationProcedureInEffect);
            }
        }

        if self.inclusion_of_operational_control_field_allowed && self.virtual_channel_transfer_frame_type != TransferFrameType::VariableLength {
            return Err(ManagedParametersError::InvalidInclusionOfOperationalControlField);
        }

        if self.inclusion_of_operational_control_field_required && self.virtual_channel_transfer_frame_type != TransferFrameType::FixedLength {
            return Err(ManagedParametersError::InvalidInclusionOfOperationalControlField);
        }

        if self.repetitions_for_sequence_controlled_service > physical_channel.maximum_value_of_the_repetitions_parameter_to_the_coding_sublayer || self.repetitions_for_control_commands > physical_channel.maximum_value_of_the_repetitions_parameter_to_the_coding_sublayer {
            return Err(ManagedParametersError::InvalidRepetitions);
        }

        if let Some(space_data_link_security) = &self.space_data_link_security
            && let Err(managed_parameters_error) = space_data_link_security.validate()
        {
            return Err(managed_parameters_error);
        }

        if let Some(truncated_transfer_frame_length) = self.truncated_transfer_frame_length {
            if self.virtual_channel_transfer_frame_type != TransferFrameType::VariableLength || !(TRUNCATED_TRANSFER_FRAME_LENGTH_MINIMUM..=TRUNCATED_TRANSFER_FRAME_LENGTH_MAXIMUM).contains(&truncated_transfer_frame_length) {
                return Err(ManagedParametersError::InvalidTruncatedTransferFrameLength);
            }

            if self.space_data_link_security.is_some() && truncated_transfer_frame_length < TRUNCATED_TRANSFER_FRAME_LENGTH_WITH_SPACE_DATA_LINK_SECURITY_MINIMUM {
                return Err(ManagedParametersError::InvalidTruncatedTransferFrameLength);
            }
        }

        match self.data_field_content {
            VirtualChannelDataFieldContent::Packets { packet_transfer, unified_space_data_link_protocol_identifier } => {
                if unified_space_data_link_protocol_identifier > UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER_MAXIMUM {
                    return Err(ManagedParametersError::InvalidUnifiedSpaceDataLinkProtocolIdentifier);
                }

                packet_transfer.validate()
            },
            VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit { idle_pattern, unified_space_data_link_protocol_identifier } => {
                if unified_space_data_link_protocol_identifier > UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER_MAXIMUM {
                    return Err(ManagedParametersError::InvalidUnifiedSpaceDataLinkProtocolIdentifier);
                }

                if idle_pattern.is_empty() {
                    return Err(ManagedParametersError::InvalidIdlePattern);
                }

                Ok(())
            },
            VirtualChannelDataFieldContent::MultiplexerAccessPointChannels { multiplexer_access_point_channels } => {
                for (index, multiplexer_access_point_channel) in multiplexer_access_point_channels.iter().enumerate() {
                    if let Err(managed_parameters_error) = multiplexer_access_point_channel.validate(self.virtual_channel_transfer_frame_type) {
                        return Err(managed_parameters_error);
                    }

                    let duplicate_start = index + 1;
                    let duplicate_end = multiplexer_access_point_channels.len();

                    if multiplexer_access_point_channels[duplicate_start..duplicate_end].iter().any(|other| other.multiplexer_access_point_identifier == multiplexer_access_point_channel.multiplexer_access_point_identifier) {
                        return Err(ManagedParametersError::InvalidMultiplexerAccessPointIdentifier);
                    }
                }

                Ok(())
            },
        }
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn global_virtual_channel_identifier(&self) -> GlobalVirtualChannelIdentifier {
        GlobalVirtualChannelIdentifier { master_channel_identifier: MasterChannelIdentifier { transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER_VERSION_4, spacecraft_identifier: self.spacecraft_identifier }, virtual_channel_identifier: self.virtual_channel_identifier }
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier() == *global_virtual_channel_identifier
    }

    /// CCSDS 732.1-B-3 - 5.5 Managed Parameters for a MAP Channel
    pub fn multiplexer_access_point_channel(&self, global_multiplexer_access_point_identifier: &GlobalMultiplexerAccessPointIdentifier) -> Option<&'c MultiplexerAccessPointChannelManagedParameters<'c>> {
        if !self.matches(&global_multiplexer_access_point_identifier.global_virtual_channel_identifier) {
            return None;
        }

        match self.data_field_content {
            VirtualChannelDataFieldContent::MultiplexerAccessPointChannels { multiplexer_access_point_channels } => multiplexer_access_point_channels.iter().find(|multiplexer_access_point_channel| multiplexer_access_point_channel.multiplexer_access_point_identifier == global_multiplexer_access_point_identifier.multiplexer_access_point_identifier),
            _ => None,
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.2.11 Virtual Channel Frame Count Length
    pub fn virtual_channel_count_length(&self, service_type: ServiceType) -> u8 {
        match service_type {
            ServiceType::SequenceControlled => self.virtual_channel_count_length_for_sequence_control_quality_of_service,
            ServiceType::Expedited => self.virtual_channel_count_length_for_expedited_quality_of_service,
        }
    }
}

/// CCSDS 732.1-B-3 - 6.3 USLP Transfer Frame with SDLS
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferFrameLayout {
    pub transfer_frame_type: TransferFrameType,
    pub transfer_frame_primary_header_length: usize,
    pub transfer_frame_insert_zone_length: usize,
    pub security_header_length: usize,
    pub transfer_frame_data_field_length: usize,
    pub security_trailer_length: usize,
    pub operational_control_field_length: usize,
    pub frame_error_control_field_length: usize,
}

impl TransferFrameLayout {
    /// CCSDS 732.1-B-3 - 6.3 USLP Transfer Frame with SDLS
    pub fn new(physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel: &MasterChannelManagedParameters<'_>, virtual_channel: &VirtualChannelManagedParameters<'_>, service_type: ServiceType) -> Result<Self, ManagedParametersError> {
        let (security_header_length, security_trailer_length) = match virtual_channel.space_data_link_security {
            Some(space_data_link_security) => (space_data_link_security.length_of_space_data_link_security_header, space_data_link_security.length_of_space_data_link_security_trailer.unwrap_or(0)),
            None => (0, 0),
        };

        if let Some(truncated_transfer_frame_length) = virtual_channel.truncated_transfer_frame_length {
            let overhead_length = TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + security_header_length + security_trailer_length;

            if overhead_length + TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM >= truncated_transfer_frame_length {
                return Err(ManagedParametersError::InvalidTruncatedTransferFrameLength);
            }

            return Ok(Self {
                transfer_frame_type: TransferFrameType::VariableLength,
                transfer_frame_primary_header_length: TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH,
                transfer_frame_insert_zone_length: 0,
                security_header_length,
                transfer_frame_data_field_length: truncated_transfer_frame_length - overhead_length,
                security_trailer_length,
                operational_control_field_length: 0,
                frame_error_control_field_length: 0,
            });
        }

        let fixed_length = virtual_channel.virtual_channel_transfer_frame_type == TransferFrameType::FixedLength;
        let virtual_channel_count_length = virtual_channel.virtual_channel_count_length(service_type);

        let header_virtual_channel_count_length = if fixed_length { virtual_channel_count_length } else { virtual_channel.virtual_channel_count_length_for_sequence_control_quality_of_service.max(virtual_channel.virtual_channel_count_length_for_expedited_quality_of_service) };

        let operational_control_field_length = if fixed_length && (master_channel.inclusion_of_operational_control_field_required || virtual_channel.inclusion_of_operational_control_field_required) { OPERATIONAL_CONTROL_FIELD_LENGTH } else { 0 };
        let reserved_operational_control_field_length = if virtual_channel.inclusion_of_operational_control_field_allowed { OPERATIONAL_CONTROL_FIELD_LENGTH } else { operational_control_field_length };
        let transfer_frame_insert_zone_length = physical_channel.transfer_frame_insert_zone_length();
        let frame_error_control_field_length = physical_channel.frame_error_control_field_length();
        let overhead_length = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM + usize::from(header_virtual_channel_count_length) + transfer_frame_insert_zone_length + security_header_length + security_trailer_length + reserved_operational_control_field_length + frame_error_control_field_length;

        if overhead_length + TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM >= physical_channel.transfer_frame_length {
            return Err(ManagedParametersError::InvalidTransferFrameLength);
        }

        let transfer_frame_data_field_length = (physical_channel.transfer_frame_length - overhead_length).min(TRANSFER_FRAME_DATA_FIELD_LENGTH_MAXIMUM);

        Ok(Self {
            transfer_frame_type: virtual_channel.virtual_channel_transfer_frame_type,
            transfer_frame_primary_header_length: TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM + usize::from(virtual_channel_count_length),
            transfer_frame_insert_zone_length,
            security_header_length,
            transfer_frame_data_field_length,
            security_trailer_length,
            operational_control_field_length,
            frame_error_control_field_length,
        })
    }

    /// CCSDS 732.1-B-3 - 4.1.4.1.5 General
    pub fn only_idle_data(physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel: &MasterChannelManagedParameters<'_>) -> Result<Self, ManagedParametersError> {
        let operational_control_field_length = if master_channel.inclusion_of_operational_control_field_required { OPERATIONAL_CONTROL_FIELD_LENGTH } else { 0 };
        let transfer_frame_insert_zone_length = physical_channel.transfer_frame_insert_zone_length();
        let frame_error_control_field_length = physical_channel.frame_error_control_field_length();
        let overhead_length = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM + transfer_frame_insert_zone_length + operational_control_field_length + frame_error_control_field_length;

        if overhead_length + TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM >= physical_channel.transfer_frame_length {
            return Err(ManagedParametersError::InvalidTransferFrameLength);
        }

        Ok(Self {
            transfer_frame_type: TransferFrameType::FixedLength,
            transfer_frame_primary_header_length: TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM,
            transfer_frame_insert_zone_length,
            security_header_length: 0,
            transfer_frame_data_field_length: physical_channel.transfer_frame_length - overhead_length,
            security_trailer_length: 0,
            operational_control_field_length,
            frame_error_control_field_length,
        })
    }

    /// CCSDS 732.1-B-3 - 6.3.4 Security Header
    pub fn security_header_start(&self) -> usize {
        self.transfer_frame_primary_header_length + self.transfer_frame_insert_zone_length
    }

    /// CCSDS 732.1-B-3 - 6.3.5 Transfer Frame Data Field in a Frame with SDLS
    pub fn transfer_frame_data_field_start(&self) -> usize {
        self.security_header_start() + self.security_header_length
    }

    /// CCSDS 732.1-B-3 - 6.3.6 Security Trailer
    pub fn security_trailer_start(&self, transfer_frame_data_field_length: usize) -> usize {
        self.transfer_frame_data_field_start() + transfer_frame_data_field_length
    }

    /// CCSDS 732.1-B-3 - 6.3.7 Operational Control Field in a Frame with SDLS
    pub fn operational_control_field_start(&self, transfer_frame_data_field_length: usize) -> usize {
        self.security_trailer_start(transfer_frame_data_field_length) + self.security_trailer_length
    }

    /// CCSDS 732.1-B-3 - 6.3.8 Frame Error Control Field in a Frame with SDLS
    pub fn frame_error_control_field_start(&self, transfer_frame_data_field_length: usize) -> usize {
        self.operational_control_field_start(transfer_frame_data_field_length) + self.operational_control_field_length
    }

    /// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
    pub fn transfer_frame_length(&self, transfer_frame_data_field_length: usize) -> usize {
        self.frame_error_control_field_start(transfer_frame_data_field_length) + self.frame_error_control_field_length
    }
}

#[cfg(test)]
pub(crate) mod test {
    use crate::function::managed_parameters::CommunicationsOperationProcedureInEffect;
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::MasterChannelManagedParameters;
    use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
    use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
    use crate::function::managed_parameters::PacketTransferManagedParameters;
    use crate::function::managed_parameters::PhysicalChannelManagedParameters;
    use crate::function::managed_parameters::SpaceDataLinkSecurityManagedParameters;
    use crate::function::managed_parameters::TransferFrameLayout;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::VirtualChannelDataFieldContent;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::SourceOrDestinationIdentifier;
    use crate::service::ServiceType;
    use crate::service::test::global_multiplexer_access_point_identifier;

    pub(crate) const SPACECRAFT_IDENTIFIER: u16 = 0x1234;
    pub(crate) const VALID_VIRTUAL_CHANNEL_IDENTIFIERS: [u8; 4] = [0, 1, 2, 3];
    pub(crate) const VALID_PACKET_VERSION_NUMBERS: [u8; 2] = [0, 7];
    pub(crate) const IDLE_PATTERN: [u8; 2] = [0x55, 0xAA];
    pub(crate) const PACKET_UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER: u8 = 0;
    pub(crate) const ACCESS_UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER: u8 = 5;
    pub(crate) const OCTET_STREAM_UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER: u8 = 6;
    pub(crate) const ONLY_IDLE_DATA_UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER: u8 = 31;
    pub(crate) const CONTROL_COMMANDS_UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER: u8 = 1;
    pub(crate) const MULTIPLEXER_ACCESS_POINT_CHANNELS: [MultiplexerAccessPointChannelManagedParameters<'static>; 3] = [
        MultiplexerAccessPointChannelManagedParameters { multiplexer_access_point_identifier: 1, data_field_content: MultiplexerAccessPointDataFieldContent::Packets { packet_transfer: PACKET_TRANSFER }, unified_space_data_link_protocol_identifier: PACKET_UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER },
        MultiplexerAccessPointChannelManagedParameters { multiplexer_access_point_identifier: 2, data_field_content: MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointAccessServiceDataUnit { idle_pattern: &IDLE_PATTERN }, unified_space_data_link_protocol_identifier: ACCESS_UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER },
        MultiplexerAccessPointChannelManagedParameters { multiplexer_access_point_identifier: 3, data_field_content: MultiplexerAccessPointDataFieldContent::OctetStreamData, unified_space_data_link_protocol_identifier: OCTET_STREAM_UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER },
    ];
    pub(crate) const PACKET_TRANSFER: PacketTransferManagedParameters<'static> = PacketTransferManagedParameters { valid_packet_version_numbers: &VALID_PACKET_VERSION_NUMBERS, maximum_packet_length: 64, incomplete_packets_required: false };

    pub(crate) fn physical_channel(physical_channel_transfer_frame_type: TransferFrameType, transfer_frame_length: usize, presence_of_insert_zone: bool) -> PhysicalChannelManagedParameters<'static> {
        PhysicalChannelManagedParameters {
            physical_channel_name: "test",
            physical_channel_transfer_frame_type,
            transfer_frame_length,
            transfer_frame_version_number: 0b1100,
            presence_of_insert_zone,
            insert_zone_length: if presence_of_insert_zone { 2 } else { 0 },
            presence_of_frame_error_control: true,
            maximum_number_of_transfer_frames_given_to_the_coding_sublayer_as_a_single_data_unit: 1,
            maximum_value_of_the_repetitions_parameter_to_the_coding_sublayer: 3,
            only_idle_data_unified_space_data_link_protocol_identifier: ONLY_IDLE_DATA_UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER,
            control_commands_unified_space_data_link_protocol_identifier: CONTROL_COMMANDS_UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER,
        }
    }

    pub(crate) fn master_channel(master_channel_transfer_frame_type: TransferFrameType, inclusion_of_operational_control_field_required: bool) -> MasterChannelManagedParameters<'static> {
        MasterChannelManagedParameters { master_channel_transfer_frame_type, spacecraft_identifier: SPACECRAFT_IDENTIFIER, source_or_destination_identifier: SourceOrDestinationIdentifier::Source, valid_virtual_channel_identifiers: &VALID_VIRTUAL_CHANNEL_IDENTIFIERS, inclusion_of_operational_control_field_required }
    }

    pub(crate) fn virtual_channel(virtual_channel_transfer_frame_type: TransferFrameType, virtual_channel_identifier: u8, data_field_content: VirtualChannelDataFieldContent<'static>) -> VirtualChannelManagedParameters<'static> {
        VirtualChannelManagedParameters {
            virtual_channel_transfer_frame_type,
            spacecraft_identifier: SPACECRAFT_IDENTIFIER,
            virtual_channel_identifier,
            virtual_channel_count_length_for_sequence_control_quality_of_service: 1,
            virtual_channel_count_length_for_expedited_quality_of_service: 1,
            communications_operation_procedure_in_effect: CommunicationsOperationProcedureInEffect::None,
            truncated_transfer_frame_length: None,
            data_field_content,
            inclusion_of_operational_control_field_allowed: false,
            inclusion_of_operational_control_field_required: false,
            repetitions_for_sequence_controlled_service: 2,
            repetitions_for_control_commands: 3,
            space_data_link_security: None,
        }
    }

    pub(crate) fn virtual_channel_packets() -> VirtualChannelDataFieldContent<'static> {
        VirtualChannelDataFieldContent::Packets { packet_transfer: PACKET_TRANSFER, unified_space_data_link_protocol_identifier: PACKET_UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER }
    }

    pub(crate) fn virtual_channel_access() -> VirtualChannelDataFieldContent<'static> {
        VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit { idle_pattern: &IDLE_PATTERN, unified_space_data_link_protocol_identifier: ACCESS_UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER }
    }

    pub(crate) fn multiplexer_access_point_channels() -> VirtualChannelDataFieldContent<'static> {
        VirtualChannelDataFieldContent::MultiplexerAccessPointChannels { multiplexer_access_point_channels: &MULTIPLEXER_ACCESS_POINT_CHANNELS }
    }

    pub(crate) fn fixed_length_multiplexer_access_point_channels() -> VirtualChannelDataFieldContent<'static> {
        let (fixed_length_multiplexer_access_point_channels, _) = MULTIPLEXER_ACCESS_POINT_CHANNELS.split_at(2);

        VirtualChannelDataFieldContent::MultiplexerAccessPointChannels { multiplexer_access_point_channels: fixed_length_multiplexer_access_point_channels }
    }

    #[test]
    fn validates_physical_channel() {
        assert_eq!(physical_channel(TransferFrameType::FixedLength, 64, true).validate(), Ok(()));
        assert_eq!(physical_channel(TransferFrameType::VariableLength, 64, true).validate(), Err(ManagedParametersError::InvalidInsertZoneLength));
        assert_eq!(physical_channel(TransferFrameType::FixedLength, 8, false).validate(), Err(ManagedParametersError::InvalidTransferFrameLength));
        assert_eq!(physical_channel(TransferFrameType::FixedLength, 65537, false).validate(), Err(ManagedParametersError::InvalidTransferFrameLength));

        let mut invalid = physical_channel(TransferFrameType::FixedLength, 64, false);

        invalid.transfer_frame_version_number = 0b0000;

        assert_eq!(invalid.validate(), Err(ManagedParametersError::InvalidTransferFrameVersionNumber));

        invalid = physical_channel(TransferFrameType::FixedLength, 64, false);
        invalid.only_idle_data_unified_space_data_link_protocol_identifier = 32;

        assert_eq!(invalid.validate(), Err(ManagedParametersError::InvalidUnifiedSpaceDataLinkProtocolIdentifier));
    }

    #[test]
    fn validates_master_channel() {
        let physical = physical_channel(TransferFrameType::FixedLength, 64, false);

        assert_eq!(master_channel(TransferFrameType::FixedLength, true).validate(&physical), Ok(()));
        assert_eq!(master_channel(TransferFrameType::VariableLength, false).validate(&physical), Err(ManagedParametersError::InvalidTransferFrameType));
        assert_eq!(master_channel(TransferFrameType::VariableLength, true).validate(&physical_channel(TransferFrameType::VariableLength, 64, false)), Err(ManagedParametersError::InvalidInclusionOfOperationalControlField));
        assert!(master_channel(TransferFrameType::FixedLength, false).valid_virtual_channel_identifier(63));
        assert!(!master_channel(TransferFrameType::FixedLength, false).valid_virtual_channel_identifier(4));
    }

    #[test]
    fn validates_virtual_channel() {
        let fixed = physical_channel(TransferFrameType::FixedLength, 64, false);
        let variable = physical_channel(TransferFrameType::VariableLength, 64, false);
        let fixed_master = master_channel(TransferFrameType::FixedLength, false);
        let variable_master = master_channel(TransferFrameType::VariableLength, false);

        assert_eq!(virtual_channel(TransferFrameType::FixedLength, 1, virtual_channel_packets()).validate(&fixed, &fixed_master), Ok(()));
        assert_eq!(virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_packets()).validate(&fixed, &fixed_master), Err(ManagedParametersError::InvalidTransferFrameType));
        assert_eq!(virtual_channel(TransferFrameType::FixedLength, 4, virtual_channel_packets()).validate(&fixed, &fixed_master), Err(ManagedParametersError::InvalidVirtualChannelIdentifier));
        assert_eq!(virtual_channel(TransferFrameType::FixedLength, 1, multiplexer_access_point_channels()).validate(&fixed, &fixed_master), Err(ManagedParametersError::InvalidTransferFrameType));
        assert_eq!(virtual_channel(TransferFrameType::VariableLength, 1, multiplexer_access_point_channels()).validate(&variable, &variable_master), Ok(()));

        let mut invalid = virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access());

        invalid.virtual_channel_count_length_for_expedited_quality_of_service = 8;

        assert_eq!(invalid.validate(&variable, &variable_master), Err(ManagedParametersError::InvalidVirtualChannelCountLength));

        invalid = virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access());
        invalid.communications_operation_procedure_in_effect = CommunicationsOperationProcedureInEffect::CommunicationsOperationProcedure1;
        invalid.virtual_channel_count_length_for_sequence_control_quality_of_service = 2;

        assert_eq!(invalid.validate(&variable, &variable_master), Err(ManagedParametersError::InvalidVirtualChannelCountLength));

        invalid = virtual_channel(TransferFrameType::FixedLength, 1, virtual_channel_access());
        invalid.communications_operation_procedure_in_effect = CommunicationsOperationProcedureInEffect::CommunicationsOperationProcedure1;

        assert_eq!(invalid.validate(&fixed, &fixed_master), Err(ManagedParametersError::InvalidCommunicationsOperationProcedureInEffect));

        invalid = virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access());
        invalid.communications_operation_procedure_in_effect = CommunicationsOperationProcedureInEffect::CommunicationsOperationProcedure1;
        invalid.truncated_transfer_frame_length = Some(16);

        assert_eq!(invalid.validate(&variable, &variable_master), Err(ManagedParametersError::InvalidCommunicationsOperationProcedureInEffect));

        invalid = virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access());
        invalid.inclusion_of_operational_control_field_required = true;

        assert_eq!(invalid.validate(&variable, &variable_master), Err(ManagedParametersError::InvalidInclusionOfOperationalControlField));

        invalid = virtual_channel(TransferFrameType::FixedLength, 1, virtual_channel_access());
        invalid.inclusion_of_operational_control_field_allowed = true;

        assert_eq!(invalid.validate(&fixed, &fixed_master), Err(ManagedParametersError::InvalidInclusionOfOperationalControlField));

        invalid = virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access());
        invalid.repetitions_for_control_commands = 4;

        assert_eq!(invalid.validate(&variable, &variable_master), Err(ManagedParametersError::InvalidRepetitions));

        invalid = virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access());
        invalid.truncated_transfer_frame_length = Some(33);

        assert_eq!(invalid.validate(&variable, &variable_master), Err(ManagedParametersError::InvalidTruncatedTransferFrameLength));

        invalid.truncated_transfer_frame_length = Some(27);
        invalid.space_data_link_security = Some(SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 6, length_of_space_data_link_security_trailer: Some(16) });

        assert_eq!(invalid.validate(&variable, &variable_master), Err(ManagedParametersError::InvalidTruncatedTransferFrameLength));

        invalid.space_data_link_security = Some(SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 1, length_of_space_data_link_security_trailer: None });
        invalid.truncated_transfer_frame_length = None;

        assert_eq!(invalid.validate(&variable, &variable_master), Err(ManagedParametersError::InvalidLengthOfSpaceDataLinkSecurityHeader));
    }

    #[test]
    fn finds_multiplexer_access_point_channels() {
        let virtual_channel_parameters = virtual_channel(TransferFrameType::VariableLength, 1, multiplexer_access_point_channels());

        assert_eq!(virtual_channel_parameters.multiplexer_access_point_channel(&global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 2)).map(|multiplexer_access_point_channel| multiplexer_access_point_channel.multiplexer_access_point_identifier), Some(2));
        assert!(virtual_channel_parameters.multiplexer_access_point_channel(&global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 4)).is_none());
        assert!(virtual_channel_parameters.multiplexer_access_point_channel(&global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 2, 2)).is_none());
    }

    #[test]
    fn computes_transfer_frame_layouts() {
        let physical = physical_channel(TransferFrameType::FixedLength, 64, true);
        let master = master_channel(TransferFrameType::FixedLength, true);
        let mut virtual_channel_parameters = virtual_channel(TransferFrameType::FixedLength, 1, virtual_channel_packets());

        virtual_channel_parameters.space_data_link_security = Some(SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: 6, length_of_space_data_link_security_trailer: Some(8) });

        match TransferFrameLayout::new(&physical, &master, &virtual_channel_parameters, ServiceType::Expedited) {
            Ok(transfer_frame_layout) => {
                assert_eq!(transfer_frame_layout.transfer_frame_primary_header_length, 8);
                assert_eq!(transfer_frame_layout.security_header_start(), 10);
                assert_eq!(transfer_frame_layout.transfer_frame_data_field_start(), 16);
                assert_eq!(transfer_frame_layout.transfer_frame_data_field_length, 64 - 8 - 2 - 6 - 8 - 4 - 2);
                assert_eq!(transfer_frame_layout.transfer_frame_length(transfer_frame_layout.transfer_frame_data_field_length), 64);
            },
            Err(error) => panic!("{error:?}"),
        }

        match TransferFrameLayout::only_idle_data(&physical, &master) {
            Ok(transfer_frame_layout) => assert_eq!(transfer_frame_layout.transfer_frame_length(transfer_frame_layout.transfer_frame_data_field_length), 64),
            Err(error) => panic!("{error:?}"),
        }

        virtual_channel_parameters = virtual_channel(TransferFrameType::VariableLength, 1, virtual_channel_access());
        virtual_channel_parameters.truncated_transfer_frame_length = Some(10);

        match TransferFrameLayout::new(&physical_channel(TransferFrameType::VariableLength, 64, false), &master_channel(TransferFrameType::VariableLength, false), &virtual_channel_parameters, ServiceType::Expedited) {
            Ok(transfer_frame_layout) => {
                assert_eq!(transfer_frame_layout.transfer_frame_primary_header_length, 4);
                assert_eq!(transfer_frame_layout.transfer_frame_data_field_length, 6);
            },
            Err(error) => panic!("{error:?}"),
        }
    }
}
