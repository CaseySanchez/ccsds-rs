pub mod managed_parameters;
pub mod multiplexer_access_point_packet_processing_function;
pub mod multiplexer_access_point_access_service_data_unit_generation_function;
pub mod multiplexer_access_point_octet_stream_processing_function;
pub mod multiplexer_access_point_multiplexing_function;
pub mod virtual_channel_packet_processing_function;
pub mod virtual_channel_generation_function;
pub mod virtual_channel_multiplexing_function;
pub mod master_channel_generation_function;
pub mod master_channel_multiplexing_function;
pub mod all_frames_generation_function;
pub mod all_frames_reception_function;
pub mod master_channel_demultiplexing_function;
pub mod master_channel_reception_function;
pub mod virtual_channel_demultiplexing_function;
pub mod virtual_channel_reception_function;
pub mod virtual_channel_packet_extraction_function;
pub mod multiplexer_access_point_demultiplexing_function;
pub mod multiplexer_access_point_packet_extraction_function;
pub mod multiplexer_access_point_access_service_data_unit_extraction_function;
pub mod multiplexer_access_point_octet_stream_extraction_function;

use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE;
use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET;
use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::PacketHeaderError;
use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::packet_header::PacketHeader;
use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::packet_header_mut::PacketHeaderMut;
use ccsds_sdls_rs::function::CryptographicFunction;
use ccsds_sdls_rs::function::apply_security_function::ApplySecurityFunctionError;
use ccsds_sdls_rs::function::apply_security_function::apply_security_function::ApplySecurityFunction;
use ccsds_sdls_rs::function::process_security_function::ProcessSecurityFunctionError;
use ccsds_sdls_rs::function::process_security_function::process_security_function::ProcessSecurityFunction;
use ccsds_sdls_rs::service::security_association_management_service::SpaceDataLinkSecurityParameters;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::PACKET_VERSION_NUMBER_VERSION_1;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_identification::APPLICATION_PROCESS_IDENTIFIER_IDLE;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_primary_header::PacketPrimaryHeader;

use crate::function::managed_parameters::PacketTransferManagedParameters;
use crate::function::managed_parameters::TransferFrameType;
use crate::protocol_data_unit::truncated_transfer_frame::TRUNCATED_TRANSFER_FRAME_LENGTH_MAXIMUM;
use crate::protocol_data_unit::truncated_transfer_frame::TRUNCATED_TRANSFER_FRAME_LENGTH_MINIMUM;
use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeaderError;
use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeader;
use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::truncated_transfer_frame_primary_header_mut::TruncatedTransferFramePrimaryHeaderMut;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::TRANSFER_FRAME_DATA_FIELD_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::TransferFrameDataFieldError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::FIRST_HEADER_POINTER_NO_PACKET_START;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::LAST_VALID_OCTET_POINTER_NOT_COMPLETED;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::transfer_frame_data_field_header_mut::TransferFrameDataFieldHeaderMut;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::BypassSequenceControlFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::ProtocolControlCommandFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::SourceOrDestinationIdentifier;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::PacketQualityIndicator;
use crate::service::ServiceType;
use crate::service::UslpSpaceDataLinkProtocolParameters;
use crate::service::VerificationStatusCode;

/// CCSDS 732.1-B-3 - 3.2.2 Packet
pub trait PacketLengthField {
    /// CCSDS 732.1-B-3 - 3.2.2 Packet
    fn packet_header_length(&self, packet_version_number: u8, first_octet: u8) -> Option<usize>;

    /// CCSDS 732.1-B-3 - 3.2.2 Packet
    fn packet_length(&self, packet_version_number: u8, packet_header: &[u8]) -> Option<usize>;

    /// CCSDS 732.1-B-3 - 4.3.2.2 MAP Packet Extraction Function for a Fixed-Length TFDZ
    fn idle_packet(&self, packet_version_number: u8, packet_header: &[u8]) -> bool;
}

/// CCSDS 732.1-B-3 - 3.2.2 Packet
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SpacePacketAndEncapsulationPacket;

impl PacketLengthField for SpacePacketAndEncapsulationPacket {
    /// CCSDS 732.1-B-3 - 3.2.2 Packet
    fn packet_header_length(&self, packet_version_number: u8, first_octet: u8) -> Option<usize> {
        match packet_version_number {
            PACKET_VERSION_NUMBER_VERSION_1 => Some(PACKET_PRIMARY_HEADER_LENGTH),
            PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET => {
                let mut length_of_length = 0u8;

                length_of_length |= first_octet & 0b0000_0011;

                match LengthOfLength::try_from(length_of_length) {
                    Ok(length_of_length) => Some(length_of_length.packet_header_length()),
                    Err(_) => unreachable!(),
                }
            },
            _ => None,
        }
    }

    /// CCSDS 732.1-B-3 - 3.2.2 Packet
    fn packet_length(&self, packet_version_number: u8, packet_header: &[u8]) -> Option<usize> {
        match packet_version_number {
            PACKET_VERSION_NUMBER_VERSION_1 => match PacketPrimaryHeader::new(packet_header) {
                Ok(packet_primary_header) => Some(usize::from(packet_primary_header.packet_data_length()) + PACKET_PRIMARY_HEADER_LENGTH + 1),
                Err(_) => None,
            },
            PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET => match PacketHeader::new(packet_header) {
                Ok(packet_header) => match packet_header.packet_length() {
                    Some(packet_length) => usize::try_from(packet_length).ok(),
                    None => Some(packet_header.buffer().len()),
                },
                Err(_) => None,
            },
            _ => None,
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.2.2 MAP Packet Extraction Function for a Fixed-Length TFDZ
    fn idle_packet(&self, packet_version_number: u8, packet_header: &[u8]) -> bool {
        match packet_version_number {
            PACKET_VERSION_NUMBER_VERSION_1 => match PacketPrimaryHeader::new(packet_header) {
                Ok(packet_primary_header) => packet_primary_header.packet_identification().application_process_identifier() == APPLICATION_PROCESS_IDENTIFIER_IDLE,
                Err(_) => false,
            },
            PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET => match PacketHeader::new(packet_header) {
                Ok(packet_header) => packet_header.encapsulation_protocol_identifier() == ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE,
                Err(_) => false,
            },
            _ => false,
        }
    }
}

/// CCSDS 732.1-B-3 - 6.4.8 Virtual Channel Generation Function with SDLS
pub trait ApplySecurity {
    type Error;

    /// CCSDS 732.1-B-3 - 6.4.8 Virtual Channel Generation Function with SDLS
    fn apply_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, transfer_frame_data_field_end: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error>;
}

/// CCSDS 732.1-B-3 - 6.5.2 Order of Processing Between USLP, COP-1, and SDLS Protocols
pub trait ProcessSecurity {
    type Error;

    /// CCSDS 732.1-B-3 - 6.5.2 Order of Processing Between USLP, COP-1, and SDLS Protocols
    fn process_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error>;
}

impl<'p, 'c, 's, 'k, 'm, Parameters, Cryptography> ApplySecurity for ApplySecurityFunction<'p, 'c, 's, 'k, 'm, Parameters, Cryptography>
where
    Parameters: SpaceDataLinkSecurityParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier, GlobalMultiplexerAccessPointIdentifier = GlobalMultiplexerAccessPointIdentifier>,
    Cryptography: CryptographicFunction<Parameters>,
{
    type Error = ApplySecurityFunctionError<Cryptography::Error>;

    /// CCSDS 732.1-B-3 - 6.4.8 Virtual Channel Generation Function with SDLS
    fn apply_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, transfer_frame_data_field_end: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error> {
        ApplySecurityFunction::apply_security(self, transfer_frame, security_header_start, transfer_frame_data_field_end, global_virtual_channel_identifier, global_multiplexer_access_point_identifier)
    }
}

impl<'p, 'c, 's, 'k, 'm, Parameters, Cryptography> ProcessSecurity for ProcessSecurityFunction<'p, 'c, 's, 'k, 'm, Parameters, Cryptography>
where
    Parameters: SpaceDataLinkSecurityParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier, GlobalMultiplexerAccessPointIdentifier = GlobalMultiplexerAccessPointIdentifier>,
    Cryptography: CryptographicFunction<Parameters>,
{
    type Error = ProcessSecurityFunctionError<Cryptography::Error>;

    /// CCSDS 732.1-B-3 - 6.5.2 Order of Processing Between USLP, COP-1, and SDLS Protocols
    fn process_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error> {
        ProcessSecurityFunction::process_security(self, transfer_frame, security_header_start, global_virtual_channel_identifier, global_multiplexer_access_point_identifier)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoSpaceDataLinkSecurityError {
    SpaceDataLinkSecurityNotSupported,
}

/// CCSDS 732.1-B-3 - 4 Protocol Specification without SDLS Option
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoSpaceDataLinkSecurity;

impl ApplySecurity for NoSpaceDataLinkSecurity {
    type Error = NoSpaceDataLinkSecurityError;

    /// CCSDS 732.1-B-3 - 4 Protocol Specification without SDLS Option
    fn apply_security<'b>(&mut self, _transfer_frame: &'b mut [u8], _security_header_start: usize, _transfer_frame_data_field_end: usize, _global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, _global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error> {
        Err(NoSpaceDataLinkSecurityError::SpaceDataLinkSecurityNotSupported)
    }
}

impl ProcessSecurity for NoSpaceDataLinkSecurity {
    type Error = NoSpaceDataLinkSecurityError;

    /// CCSDS 732.1-B-3 - 4 Protocol Specification without SDLS Option
    fn process_security<'b>(&mut self, _transfer_frame: &'b mut [u8], _security_header_start: usize, _global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, _global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error> {
        Err(NoSpaceDataLinkSecurityError::SpaceDataLinkSecurityNotSupported)
    }
}

/// CCSDS 732.1-B-3 - 4.2.11 All Frames Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelCodingRequest<'a> {
    pub data_unit: &'a [u8],
    pub repetitions: Option<u32>,
}

impl AsRef<[u8]> for ChannelCodingRequest<'_> {
    fn as_ref(&self) -> &[u8] {
        self.data_unit
    }
}

/// CCSDS 732.1-B-3 - 4.2.7.2 Frame Initialization Procedure
pub struct TransferFrameDataFieldRequest<'a, Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub transfer_frame_data_field: &'a [u8],
    pub service_type: ServiceType,
    pub service_data_unit_identifier: Option<Parameters::ServiceDataUnitIdentifier>,
}

impl<Parameters: UslpSpaceDataLinkProtocolParameters> Clone for TransferFrameDataFieldRequest<'_, Parameters> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Parameters: UslpSpaceDataLinkProtocolParameters> Copy for TransferFrameDataFieldRequest<'_, Parameters> {}

/// CCSDS 732.1-B-3 - 4.3.7.3 Decommutation Procedure
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferFrameDataFieldIndication<'a> {
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub transfer_frame_data_field: &'a [u8],
    pub service_type: ServiceType,
    pub loss_flag: bool,
    pub verification_status_code: Option<VerificationStatusCode>,
}

/// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TransferFramePrimaryHeaderParameters {
    pub(crate) global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub(crate) source_or_destination_identifier: SourceOrDestinationIdentifier,
    pub(crate) transfer_frame_length: usize,
    pub(crate) bypass_sequence_control_flag: BypassSequenceControlFlag,
    pub(crate) protocol_control_command_flag: ProtocolControlCommandFlag,
    pub(crate) operational_control_field_flag: bool,
    pub(crate) virtual_channel_frame_count_length: u8,
    pub(crate) virtual_channel_frame_count: u64,
}

/// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
pub(crate) fn write_transfer_frame_primary_header(buffer: &mut [u8], transfer_frame_primary_header_parameters: &TransferFramePrimaryHeaderParameters) -> Result<(), TransferFramePrimaryHeaderError> {
    let global_virtual_channel_identifier = transfer_frame_primary_header_parameters.global_multiplexer_access_point_identifier.global_virtual_channel_identifier;

    let frame_length = match u16::try_from(transfer_frame_primary_header_parameters.transfer_frame_length.saturating_sub(1)) {
        Ok(frame_length) => frame_length,
        Err(_) => return Err(TransferFramePrimaryHeaderError::InvalidLength),
    };

    let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(buffer) {
        Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
        Err(transfer_frame_primary_header_error) => return Err(transfer_frame_primary_header_error),
    };

    transfer_frame_primary_header.set_spacecraft_identifier(global_virtual_channel_identifier.master_channel_identifier.spacecraft_identifier);
    transfer_frame_primary_header.set_source_or_destination_identifier(transfer_frame_primary_header_parameters.source_or_destination_identifier);
    transfer_frame_primary_header.set_end_of_frame_primary_header_flag(EndOfFramePrimaryHeaderFlag::NotTruncated);
    transfer_frame_primary_header.set_frame_length(frame_length);
    transfer_frame_primary_header.set_bypass_sequence_control_flag(transfer_frame_primary_header_parameters.bypass_sequence_control_flag);
    transfer_frame_primary_header.set_protocol_control_command_flag(transfer_frame_primary_header_parameters.protocol_control_command_flag);
    transfer_frame_primary_header.set_reserve_spares();
    transfer_frame_primary_header.set_operational_control_field_flag(transfer_frame_primary_header_parameters.operational_control_field_flag);

    for set in [
        transfer_frame_primary_header.set_transfer_frame_version_number(global_virtual_channel_identifier.master_channel_identifier.transfer_frame_version_number),
        transfer_frame_primary_header.set_virtual_channel_identifier(global_virtual_channel_identifier.virtual_channel_identifier),
        transfer_frame_primary_header.set_multiplexer_access_point_identifier(transfer_frame_primary_header_parameters.global_multiplexer_access_point_identifier.multiplexer_access_point_identifier),
        transfer_frame_primary_header.set_virtual_channel_frame_count_length(transfer_frame_primary_header_parameters.virtual_channel_frame_count_length),
        transfer_frame_primary_header.set_virtual_channel_frame_count(transfer_frame_primary_header_parameters.virtual_channel_frame_count),
    ] {
        if let Err(transfer_frame_primary_header_error) = set {
            return Err(transfer_frame_primary_header_error);
        }
    }

    Ok(())
}

/// CCSDS 732.1-B-3 - D1.3 Truncated Transfer Frame Primary Header
pub(crate) fn write_truncated_transfer_frame_primary_header(buffer: &mut [u8], global_multiplexer_access_point_identifier: &GlobalMultiplexerAccessPointIdentifier, source_or_destination_identifier: SourceOrDestinationIdentifier) -> Result<(), TruncatedTransferFramePrimaryHeaderError> {
    let global_virtual_channel_identifier = global_multiplexer_access_point_identifier.global_virtual_channel_identifier;

    let mut truncated_transfer_frame_primary_header = match TruncatedTransferFramePrimaryHeaderMut::new(buffer) {
        Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header,
        Err(truncated_transfer_frame_primary_header_error) => return Err(truncated_transfer_frame_primary_header_error),
    };

    truncated_transfer_frame_primary_header.set_spacecraft_identifier(global_virtual_channel_identifier.master_channel_identifier.spacecraft_identifier);
    truncated_transfer_frame_primary_header.set_source_or_destination_identifier(source_or_destination_identifier);
    truncated_transfer_frame_primary_header.set_end_of_frame_primary_header_flag(EndOfFramePrimaryHeaderFlag::Truncated);

    for set in [
        truncated_transfer_frame_primary_header.set_transfer_frame_version_number(global_virtual_channel_identifier.master_channel_identifier.transfer_frame_version_number),
        truncated_transfer_frame_primary_header.set_virtual_channel_identifier(global_virtual_channel_identifier.virtual_channel_identifier),
        truncated_transfer_frame_primary_header.set_multiplexer_access_point_identifier(global_multiplexer_access_point_identifier.multiplexer_access_point_identifier),
    ] {
        if let Err(truncated_transfer_frame_primary_header_error) = set {
            return Err(truncated_transfer_frame_primary_header_error);
        }
    }

    Ok(())
}

/// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TransferFrameAddress {
    pub(crate) global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub(crate) end_of_frame_primary_header_flag: EndOfFramePrimaryHeaderFlag,
}

/// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
pub(crate) fn transfer_frame_address(transfer_frame: &[u8]) -> Option<TransferFrameAddress> {
    let truncated_transfer_frame_primary_header_start = 0usize;
    let truncated_transfer_frame_primary_header_end = truncated_transfer_frame_primary_header_start + TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

    let truncated_transfer_frame_primary_header = match transfer_frame.get(truncated_transfer_frame_primary_header_start..truncated_transfer_frame_primary_header_end) {
        Some(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header,
        None => return None,
    };

    match TruncatedTransferFramePrimaryHeader::new(truncated_transfer_frame_primary_header) {
        Ok(truncated_transfer_frame_primary_header) => Some(TransferFrameAddress { global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier::from_truncated_transfer_frame_primary_header(&truncated_transfer_frame_primary_header), end_of_frame_primary_header_flag: truncated_transfer_frame_primary_header.end_of_frame_primary_header_flag() }),
        Err(_) => None,
    }
}

/// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
pub(crate) fn transfer_frame_primary_header(transfer_frame: &[u8]) -> Result<TransferFramePrimaryHeader<'_>, TransferFramePrimaryHeaderError> {
    let minimum_transfer_frame_primary_header_start = 0usize;
    let minimum_transfer_frame_primary_header_end = minimum_transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM;

    let virtual_channel_frame_count_length = match transfer_frame.get(minimum_transfer_frame_primary_header_start..minimum_transfer_frame_primary_header_end) {
        Some(minimum_transfer_frame_primary_header) => match TransferFramePrimaryHeader::new(minimum_transfer_frame_primary_header) {
            Ok(minimum_transfer_frame_primary_header) => minimum_transfer_frame_primary_header.virtual_channel_frame_count_length(),
            Err(transfer_frame_primary_header_error) => return Err(transfer_frame_primary_header_error),
        },
        None => return Err(TransferFramePrimaryHeaderError::InvalidLength),
    };

    let transfer_frame_primary_header_start = 0usize;
    let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM + usize::from(virtual_channel_frame_count_length);

    match transfer_frame.get(transfer_frame_primary_header_start..transfer_frame_primary_header_end) {
        Some(transfer_frame_primary_header) => TransferFramePrimaryHeader::new(transfer_frame_primary_header),
        None => Err(TransferFramePrimaryHeaderError::InvalidLength),
    }
}

/// CCSDS 732.1-B-3 - 4.1.2.7 Frame Length
pub(crate) fn valid_transfer_frame_length(transfer_frame_type: TransferFrameType, transfer_frame_length: usize, end_of_frame_primary_header_flag: EndOfFramePrimaryHeaderFlag, transfer_frame: &[u8]) -> bool {
    match (end_of_frame_primary_header_flag, transfer_frame_type) {
        (EndOfFramePrimaryHeaderFlag::Truncated, TransferFrameType::VariableLength) => (TRUNCATED_TRANSFER_FRAME_LENGTH_MINIMUM..=TRUNCATED_TRANSFER_FRAME_LENGTH_MAXIMUM).contains(&transfer_frame.len()),
        (EndOfFramePrimaryHeaderFlag::Truncated, TransferFrameType::FixedLength) => false,
        (EndOfFramePrimaryHeaderFlag::NotTruncated, TransferFrameType::FixedLength) => transfer_frame.len() == transfer_frame_length,
        (EndOfFramePrimaryHeaderFlag::NotTruncated, TransferFrameType::VariableLength) => transfer_frame.len() > TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM && transfer_frame.len() <= transfer_frame_length,
    }
}

/// CCSDS 732.1-B-3 - 4.1.2.12 Virtual Channel Frame Count
pub(crate) fn next_virtual_channel_frame_count(virtual_channel_frame_count: u64, virtual_channel_frame_count_length: u8) -> u64 {
    match virtual_channel_frame_count_length {
        0 => 0,
        1..=7 => virtual_channel_frame_count.wrapping_add(1) & ((1u64 << (8 * u32::from(virtual_channel_frame_count_length))) - 1),
        _ => virtual_channel_frame_count.wrapping_add(1),
    }
}

/// CCSDS 732.1-B-3 - 4.1.2.12 Virtual Channel Frame Count
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VirtualChannelFrameCounts {
    sequence_controlled: Option<u64>,
    expedited: Option<u64>,
}

impl VirtualChannelFrameCounts {
    /// CCSDS 732.1-B-3 - 4.1.2.12 Virtual Channel Frame Count
    pub fn new() -> Self {
        Self { sequence_controlled: None, expedited: None }
    }

    /// CCSDS 732.1-B-3 - 4.3.7.4 Virtual Channel Reception Function
    pub(crate) fn receive(&mut self, service_type: ServiceType, virtual_channel_frame_count: u64, virtual_channel_frame_count_length: u8) -> bool {
        if virtual_channel_frame_count_length == 0 {
            return false;
        }

        let previous_virtual_channel_frame_count = match service_type {
            ServiceType::SequenceControlled => &mut self.sequence_controlled,
            ServiceType::Expedited => &mut self.expedited,
        };

        let loss_flag = match *previous_virtual_channel_frame_count {
            Some(previous_virtual_channel_frame_count) => next_virtual_channel_frame_count(previous_virtual_channel_frame_count, virtual_channel_frame_count_length) != virtual_channel_frame_count,
            None => false,
        };

        *previous_virtual_channel_frame_count = Some(virtual_channel_frame_count);

        loss_flag
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFrameDataFieldConstructionError {
    InvalidTransferFrameDataFieldLength,
    InvalidUnifiedSpaceDataLinkProtocolIdentifier,
    InvalidIdlePattern,
    InvalidPacketVersionNumber,
    InvalidPacketLength,
    PacketHeaderError(PacketHeaderError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFrameDataFieldExtractionError {
    InvalidBufferLength,
    InvalidTransferFrameDataZoneConstructionRules,
    InvalidFirstHeaderOrLastValidOctetPointer,
    InvalidPacketVersionNumber,
    InvalidPacketLength,
    InvalidServiceDataUnitLength,
    TransferFrameDataFieldError(TransferFrameDataFieldError),
}

/// CCSDS 732.1-B-3 - 4.1.4.2 Transfer Frame Data Field Header
fn transfer_frame_data_field_header(buffer: &mut [u8], transfer_frame_data_zone_construction_rules: TransferFrameDataZoneConstructionRules, unified_space_data_link_protocol_identifier: u8, first_header_or_last_valid_octet_pointer: u16) -> usize {
    let transfer_frame_data_field_header_start = 0usize;
    let transfer_frame_data_field_header_end = transfer_frame_data_field_header_start + transfer_frame_data_zone_construction_rules.transfer_frame_data_field_header_length();

    let mut transfer_frame_data_field_header = match TransferFrameDataFieldHeaderMut::new(&mut buffer[transfer_frame_data_field_header_start..transfer_frame_data_field_header_end]) {
        Ok(transfer_frame_data_field_header) => transfer_frame_data_field_header,
        Err(_) => unreachable!(),
    };

    transfer_frame_data_field_header.set_transfer_frame_data_zone_construction_rules(transfer_frame_data_zone_construction_rules);

    if transfer_frame_data_field_header.set_unified_space_data_link_protocol_identifier(unified_space_data_link_protocol_identifier).is_err() {
        unreachable!();
    }

    if transfer_frame_data_zone_construction_rules.presence_of_first_header_or_last_valid_octet_pointer() && transfer_frame_data_field_header.set_first_header_or_last_valid_octet_pointer(first_header_or_last_valid_octet_pointer).is_err() {
        unreachable!();
    }

    transfer_frame_data_field_header_end
}

/// CCSDS 732.1-B-3 - 4.1.4.2.1 General
fn validate_transfer_frame_data_field(transfer_frame_type: TransferFrameType, transfer_frame_data_field_length: usize, unified_space_data_link_protocol_identifier: u8) -> Result<(), TransferFrameDataFieldConstructionError> {
    let transfer_frame_data_field_header_length = match transfer_frame_type {
        TransferFrameType::FixedLength => TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM,
        TransferFrameType::VariableLength => TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM,
    };

    if transfer_frame_data_field_length <= transfer_frame_data_field_header_length || transfer_frame_data_field_length > TRANSFER_FRAME_DATA_FIELD_LENGTH_MAXIMUM {
        return Err(TransferFrameDataFieldConstructionError::InvalidTransferFrameDataFieldLength);
    }

    if unified_space_data_link_protocol_identifier > UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER_MAXIMUM {
        return Err(TransferFrameDataFieldConstructionError::InvalidUnifiedSpaceDataLinkProtocolIdentifier);
    }

    Ok(())
}

/// CCSDS 732.1-B-3 - 4.1.4.2.2.2 Itemized Construction Rules
fn segment_construction_rules(segment_start: usize, segment_end: usize, service_data_unit_length: usize) -> TransferFrameDataZoneConstructionRules {
    match (segment_start == 0, segment_end == service_data_unit_length) {
        (true, true) => TransferFrameDataZoneConstructionRules::NoSegmentation,
        (true, false) => TransferFrameDataZoneConstructionRules::StartingSegment,
        (false, false) => TransferFrameDataZoneConstructionRules::ContinuingSegment,
        (false, true) => TransferFrameDataZoneConstructionRules::LastSegment,
    }
}

/// CCSDS 732.1-B-3 - 4.2.2 MAP Packet Processing Function
pub struct PacketConstruction<'c, 'b> {
    transfer_frame_type: TransferFrameType,
    packet_transfer: PacketTransferManagedParameters<'c>,
    blocking: bool,
    unified_space_data_link_protocol_identifier: u8,
    buffer: &'b mut [u8],
    length: usize,
    first_header_pointer: Option<u16>,
    released: bool,
}

impl<'c, 'b> PacketConstruction<'c, 'b> {
    /// CCSDS 732.1-B-3 - 4.2.2 MAP Packet Processing Function
    pub(crate) fn new(transfer_frame_type: TransferFrameType, packet_transfer: PacketTransferManagedParameters<'c>, blocking: bool, unified_space_data_link_protocol_identifier: u8, transfer_frame_data_field_length: usize, buffer: &'b mut [u8]) -> Result<Self, TransferFrameDataFieldConstructionError> {
        if let Err(transfer_frame_data_field_construction_error) = validate_transfer_frame_data_field(transfer_frame_type, transfer_frame_data_field_length, unified_space_data_link_protocol_identifier) {
            return Err(transfer_frame_data_field_construction_error);
        }

        let buffer = match buffer.get_mut(..transfer_frame_data_field_length) {
            Some(buffer) => buffer,
            None => return Err(TransferFrameDataFieldConstructionError::InvalidTransferFrameDataFieldLength),
        };

        Ok(Self { transfer_frame_type, packet_transfer, blocking, unified_space_data_link_protocol_identifier, buffer, length: 0, first_header_pointer: None, released: false })
    }

    /// CCSDS 732.1-B-3 - 4.2.2.1.5 MAP Packet Processing for Fixed-Length TFDZ
    pub(crate) fn is_empty(&self) -> bool {
        self.released || self.length == 0
    }

    /// CCSDS 732.1-B-3 - 4.2.2 MAP Packet Processing Function
    pub(crate) fn process<'f, 'p>(&'f mut self, packet_version_number: u8, packet: &'p [u8]) -> Result<PacketConstructionIterator<'f, 'c, 'b, 'p>, TransferFrameDataFieldConstructionError> {
        if !self.packet_transfer.valid_packet_version_numbers.contains(&packet_version_number) {
            return Err(TransferFrameDataFieldConstructionError::InvalidPacketVersionNumber);
        }

        if packet.is_empty() || packet.len() > self.packet_transfer.maximum_packet_length {
            return Err(TransferFrameDataFieldConstructionError::InvalidPacketLength);
        }

        Ok(PacketConstructionIterator { packet_construction: self, packet, packet_offset: 0 })
    }

    /// CCSDS 732.1-B-3 - 4.2.2.1.5 MAP Packet Processing for Fixed-Length TFDZ
    pub(crate) fn release(&mut self) -> Result<Option<&[u8]>, TransferFrameDataFieldConstructionError> {
        self.restart();

        if self.length == 0 {
            return Ok(None);
        }

        match self.transfer_frame_type {
            TransferFrameType::FixedLength => {
                let idle_packet_start = self.length;
                let idle_packet_length = self.transfer_frame_data_zone_length() - idle_packet_start;

                if let Err(transfer_frame_data_field_construction_error) = self.encapsulation_idle_packet(idle_packet_start, idle_packet_length) {
                    return Err(transfer_frame_data_field_construction_error);
                }

                if self.first_header_pointer.is_none() {
                    self.first_header_pointer = u16::try_from(idle_packet_start).ok();
                }

                self.length = self.transfer_frame_data_zone_length();

                Ok(Some(self.finish(TransferFrameDataZoneConstructionRules::PacketsSpanningMultipleFrames)))
            },
            TransferFrameType::VariableLength => Ok(Some(self.finish(TransferFrameDataZoneConstructionRules::NoSegmentation))),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2.1 General
    fn transfer_frame_data_field_header_length(&self) -> usize {
        match self.transfer_frame_type {
            TransferFrameType::FixedLength => TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM,
            TransferFrameType::VariableLength => TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM,
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4.3 Transfer Frame Data Zone
    fn transfer_frame_data_zone_length(&self) -> usize {
        self.buffer.len() - self.transfer_frame_data_field_header_length()
    }

    /// CCSDS 732.1-B-3 - 4.2.2 MAP Packet Processing Function
    fn restart(&mut self) {
        if self.released {
            self.length = 0;
            self.first_header_pointer = None;
            self.released = false;
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.2 MAP Packet Processing Function
    fn append(&mut self, octets: &[u8]) {
        let buffer_start = self.transfer_frame_data_field_header_length() + self.length;
        let buffer_end = buffer_start + octets.len();

        self.buffer[buffer_start..buffer_end].copy_from_slice(octets);
        self.length += octets.len();
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2 Transfer Frame Data Field Header
    fn finish(&mut self, transfer_frame_data_zone_construction_rules: TransferFrameDataZoneConstructionRules) -> &[u8] {
        let first_header_pointer = self.first_header_pointer.unwrap_or(FIRST_HEADER_POINTER_NO_PACKET_START);
        let transfer_frame_data_field_header_length = transfer_frame_data_field_header(self.buffer, transfer_frame_data_zone_construction_rules, self.unified_space_data_link_protocol_identifier, first_header_pointer);
        let transfer_frame_data_field_start = 0usize;
        let transfer_frame_data_field_end = transfer_frame_data_field_header_length + self.length;

        self.released = true;

        &self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]
    }

    /// CCSDS 732.1-B-3 - 4.2.2.1.5 MAP Packet Processing for Fixed-Length TFDZ
    fn encapsulation_idle_packet(&mut self, idle_packet_start: usize, idle_packet_length: usize) -> Result<(), TransferFrameDataFieldConstructionError> {
        let length_of_length = if idle_packet_length == LengthOfLength::Absent.packet_header_length() {
            LengthOfLength::Absent
        } else if idle_packet_length <= LengthOfLength::OneOctet.packet_length_maximum() as usize {
            LengthOfLength::OneOctet
        } else {
            LengthOfLength::TwoOctets
        };

        let packet_header_start = self.transfer_frame_data_field_header_length() + idle_packet_start;
        let packet_header_end = packet_header_start + length_of_length.packet_header_length();
        let idle_data_start = packet_header_end;
        let idle_data_end = packet_header_start + idle_packet_length;

        self.buffer[packet_header_start..idle_data_end].fill(0);

        let mut packet_header = match PacketHeaderMut::new(&mut self.buffer[packet_header_start..packet_header_end]) {
            Ok(packet_header) => packet_header,
            Err(packet_header_error) => return Err(TransferFrameDataFieldConstructionError::PacketHeaderError(packet_header_error)),
        };

        for set in [packet_header.set_packet_version_number(PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET), packet_header.set_encapsulation_protocol_identifier(ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE), packet_header.set_length_of_length(length_of_length)] {
            if let Err(packet_header_error) = set {
                return Err(TransferFrameDataFieldConstructionError::PacketHeaderError(packet_header_error));
            }
        }

        if length_of_length != LengthOfLength::Absent {
            let packet_length = match u32::try_from(idle_packet_length) {
                Ok(packet_length) => packet_length,
                Err(_) => return Err(TransferFrameDataFieldConstructionError::InvalidPacketLength),
            };

            if let Err(packet_header_error) = packet_header.set_packet_length(packet_length) {
                return Err(TransferFrameDataFieldConstructionError::PacketHeaderError(packet_header_error));
            }
        }

        self.buffer[idle_data_start..idle_data_end].fill(0);

        Ok(())
    }
}

/// CCSDS 732.1-B-3 - 4.2.2 MAP Packet Processing Function
pub struct PacketConstructionIterator<'f, 'c, 'b, 'p> {
    packet_construction: &'f mut PacketConstruction<'c, 'b>,
    packet: &'p [u8],
    packet_offset: usize,
}

impl PacketConstructionIterator<'_, '_, '_, '_> {
    /// CCSDS 732.1-B-3 - 4.2.2 MAP Packet Processing Function
    pub fn next_transfer_frame_data_field(&mut self) -> Option<&[u8]> {
        match self.packet_construction.transfer_frame_type {
            TransferFrameType::FixedLength => self.next_fixed_length_transfer_frame_data_field(),
            TransferFrameType::VariableLength => self.next_variable_length_transfer_frame_data_field(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.2.2.1 MAP Packet Processing for Fixed-Length TFDZ
    fn next_fixed_length_transfer_frame_data_field(&mut self) -> Option<&[u8]> {
        let packet_construction = &mut *self.packet_construction;

        packet_construction.restart();

        let transfer_frame_data_zone_length = packet_construction.transfer_frame_data_zone_length();

        if self.packet_offset < self.packet.len() && packet_construction.length < transfer_frame_data_zone_length {
            if self.packet_offset == 0 && packet_construction.first_header_pointer.is_none() {
                packet_construction.first_header_pointer = u16::try_from(packet_construction.length).ok();
            }

            let copied_length = (transfer_frame_data_zone_length - packet_construction.length).min(self.packet.len() - self.packet_offset);
            let packet_start = self.packet_offset;
            let packet_end = packet_start + copied_length;

            packet_construction.append(&self.packet[packet_start..packet_end]);
            self.packet_offset = packet_end;
        }

        if packet_construction.length < transfer_frame_data_zone_length {
            return None;
        }

        Some(packet_construction.finish(TransferFrameDataZoneConstructionRules::PacketsSpanningMultipleFrames))
    }

    /// CCSDS 732.1-B-3 - 4.2.2.2 MAP Packet Processing for Variable-Length TFDZ
    fn next_variable_length_transfer_frame_data_field(&mut self) -> Option<&[u8]> {
        let packet_construction = &mut *self.packet_construction;

        if self.packet_offset >= self.packet.len() {
            return None;
        }

        let transfer_frame_data_zone_length = packet_construction.transfer_frame_data_zone_length();

        if !packet_construction.is_empty() {
            if self.packet_offset == 0 && self.packet.len() <= transfer_frame_data_zone_length - packet_construction.length {
                packet_construction.append(self.packet);
                self.packet_offset = self.packet.len();

                return None;
            }

            return Some(packet_construction.finish(TransferFrameDataZoneConstructionRules::NoSegmentation));
        }

        packet_construction.restart();

        if self.packet_offset == 0 && self.packet.len() <= transfer_frame_data_zone_length && packet_construction.blocking {
            packet_construction.append(self.packet);
            self.packet_offset = self.packet.len();

            return None;
        }

        let segment_start = self.packet_offset;
        let segment_end = segment_start + (self.packet.len() - segment_start).min(transfer_frame_data_zone_length);
        let transfer_frame_data_zone_construction_rules = segment_construction_rules(segment_start, segment_end, self.packet.len());

        packet_construction.append(&self.packet[segment_start..segment_end]);
        self.packet_offset = segment_end;

        Some(packet_construction.finish(transfer_frame_data_zone_construction_rules))
    }
}

/// CCSDS 732.1-B-3 - 4.2.3 MAPA_SDU Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccessServiceDataUnitConstruction<'c> {
    transfer_frame_type: TransferFrameType,
    transfer_frame_data_field_length: usize,
    unified_space_data_link_protocol_identifier: u8,
    idle_pattern: &'c [u8],
}

impl<'c> AccessServiceDataUnitConstruction<'c> {
    /// CCSDS 732.1-B-3 - 4.2.3 MAPA_SDU Generation Function
    pub(crate) fn new(transfer_frame_type: TransferFrameType, transfer_frame_data_field_length: usize, unified_space_data_link_protocol_identifier: u8, idle_pattern: &'c [u8]) -> Result<Self, TransferFrameDataFieldConstructionError> {
        if let Err(transfer_frame_data_field_construction_error) = validate_transfer_frame_data_field(transfer_frame_type, transfer_frame_data_field_length, unified_space_data_link_protocol_identifier) {
            return Err(transfer_frame_data_field_construction_error);
        }

        if transfer_frame_type == TransferFrameType::FixedLength && idle_pattern.is_empty() {
            return Err(TransferFrameDataFieldConstructionError::InvalidIdlePattern);
        }

        Ok(Self { transfer_frame_type, transfer_frame_data_field_length, unified_space_data_link_protocol_identifier, idle_pattern })
    }

    /// CCSDS 732.1-B-3 - 4.2.3 MAPA_SDU Generation Function
    pub(crate) fn transfer_frame_data_field_length(&self) -> usize {
        self.transfer_frame_data_field_length
    }

    /// CCSDS 732.1-B-3 - 4.2.3 MAPA_SDU Generation Function
    pub(crate) fn construct(&self, service_data_unit: &[u8], service_data_unit_offset: usize, buffer: &mut [u8]) -> Option<(usize, usize)> {
        if service_data_unit_offset >= service_data_unit.len() || buffer.len() < self.transfer_frame_data_field_length {
            return None;
        }

        match self.transfer_frame_type {
            TransferFrameType::FixedLength => {
                let transfer_frame_data_zone_start = TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM;
                let transfer_frame_data_zone_end = self.transfer_frame_data_field_length;
                let portion_start = service_data_unit_offset;
                let portion_end = portion_start + (service_data_unit.len() - portion_start).min(transfer_frame_data_zone_end - transfer_frame_data_zone_start);
                let portion_length = portion_end - portion_start;
                let user_data_start = transfer_frame_data_zone_start;
                let user_data_end = user_data_start + portion_length;
                let idle_data_start = user_data_end;
                let idle_data_end = transfer_frame_data_zone_end;

                let transfer_frame_data_zone_construction_rules = if portion_start == 0 { TransferFrameDataZoneConstructionRules::StartOfAccessServiceDataUnit } else { TransferFrameDataZoneConstructionRules::ContinuingPortionOfAccessServiceDataUnit };

                let last_valid_octet_offset = portion_length - 1;

                let last_valid_octet_pointer = if portion_end == service_data_unit.len() {
                    match u16::try_from(last_valid_octet_offset) {
                        Ok(last_valid_octet_pointer) => last_valid_octet_pointer,
                        Err(_) => unreachable!(),
                    }
                } else {
                    LAST_VALID_OCTET_POINTER_NOT_COMPLETED
                };

                transfer_frame_data_field_header(buffer, transfer_frame_data_zone_construction_rules, self.unified_space_data_link_protocol_identifier, last_valid_octet_pointer);
                buffer[user_data_start..user_data_end].copy_from_slice(&service_data_unit[portion_start..portion_end]);

                for (index, octet) in buffer[idle_data_start..idle_data_end].iter_mut().enumerate() {
                    *octet = self.idle_pattern[index % self.idle_pattern.len()];
                }

                Some((transfer_frame_data_zone_end, portion_end))
            },
            TransferFrameType::VariableLength => {
                let transfer_frame_data_zone_start = TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM;
                let segment_start = service_data_unit_offset;
                let segment_end = segment_start + (service_data_unit.len() - segment_start).min(self.transfer_frame_data_field_length - transfer_frame_data_zone_start);
                let user_data_start = transfer_frame_data_zone_start;
                let user_data_end = user_data_start + segment_end - segment_start;
                let transfer_frame_data_zone_construction_rules = segment_construction_rules(segment_start, segment_end, service_data_unit.len());

                transfer_frame_data_field_header(buffer, transfer_frame_data_zone_construction_rules, self.unified_space_data_link_protocol_identifier, 0);
                buffer[user_data_start..user_data_end].copy_from_slice(&service_data_unit[segment_start..segment_end]);

                Some((user_data_end, segment_end))
            },
        }
    }
}

/// CCSDS 732.1-B-3 - 4.2.3 MAPA_SDU Generation Function
pub struct AccessServiceDataUnitConstructionIterator<'f, 'c, 's> {
    access_service_data_unit_construction: AccessServiceDataUnitConstruction<'c>,
    buffer: &'f mut [u8],
    service_data_unit: &'s [u8],
    service_data_unit_offset: usize,
}

impl<'f, 'c, 's> AccessServiceDataUnitConstructionIterator<'f, 'c, 's> {
    /// CCSDS 732.1-B-3 - 4.2.3 MAPA_SDU Generation Function
    pub(crate) fn new(access_service_data_unit_construction: AccessServiceDataUnitConstruction<'c>, buffer: &'f mut [u8], service_data_unit: &'s [u8]) -> Self {
        Self { access_service_data_unit_construction, buffer, service_data_unit, service_data_unit_offset: 0 }
    }

    /// CCSDS 732.1-B-3 - 4.2.3 MAPA_SDU Generation Function
    pub fn next_transfer_frame_data_field(&mut self) -> Option<&[u8]> {
        match self.access_service_data_unit_construction.construct(self.service_data_unit, self.service_data_unit_offset, self.buffer) {
            Some((transfer_frame_data_field_length, service_data_unit_offset)) => {
                let transfer_frame_data_field_start = 0usize;
                let transfer_frame_data_field_end = transfer_frame_data_field_length;

                self.service_data_unit_offset = service_data_unit_offset;

                Some(&self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end])
            },
            None => None,
        }
    }
}

/// CCSDS 732.1-B-3 - 4.3.2.5 MAP Packet Extraction Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketExtractionOutput<'a> {
    pub packet: &'a [u8],
    pub packet_version_number: u8,
    pub packet_quality_indicator: PacketQualityIndicator,
}

/// CCSDS 732.1-B-3 - 4.3.2 MAP Packet Extraction Function
pub struct PacketExtraction<'c, 'b, Length> {
    packet_transfer: PacketTransferManagedParameters<'c>,
    packet_length_field: Length,
    buffer: &'b mut [u8],
    length: usize,
}

impl<'c, 'b, Length: PacketLengthField> PacketExtraction<'c, 'b, Length> {
    /// CCSDS 732.1-B-3 - 4.3.2 MAP Packet Extraction Function
    pub(crate) fn new(packet_transfer: PacketTransferManagedParameters<'c>, packet_length_field: Length, buffer: &'b mut [u8]) -> Result<Self, TransferFrameDataFieldExtractionError> {
        if buffer.len() < packet_transfer.maximum_packet_length {
            return Err(TransferFrameDataFieldExtractionError::InvalidBufferLength);
        }

        Ok(Self { packet_transfer, packet_length_field, buffer, length: 0 })
    }

    /// CCSDS 732.1-B-3 - 4.3.2 MAP Packet Extraction Function
    pub(crate) fn extract<'p>(&self, transfer_frame_data_field: &'p [u8], loss_flag: bool) -> Result<PacketExtractionProgress<'p>, TransferFrameDataFieldExtractionError> {
        let transfer_frame_data_field = match TransferFrameDataField::new(transfer_frame_data_field) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(transfer_frame_data_field_error) => return Err(TransferFrameDataFieldExtractionError::TransferFrameDataFieldError(transfer_frame_data_field_error)),
        };

        let transfer_frame_data_field_header = match transfer_frame_data_field.transfer_frame_data_field_header() {
            Ok(transfer_frame_data_field_header) => transfer_frame_data_field_header,
            Err(transfer_frame_data_field_error) => return Err(TransferFrameDataFieldExtractionError::TransferFrameDataFieldError(transfer_frame_data_field_error)),
        };

        let transfer_frame_data_zone_construction_rules = transfer_frame_data_field_header.transfer_frame_data_zone_construction_rules();
        let transfer_frame_data_field_header_length = transfer_frame_data_zone_construction_rules.transfer_frame_data_field_header_length();
        let transfer_frame_data_zone_start = transfer_frame_data_field_header_length;
        let transfer_frame_data_zone_end = transfer_frame_data_field.buffer().len();
        let transfer_frame_data_zone = &transfer_frame_data_field.buffer()[transfer_frame_data_zone_start..transfer_frame_data_zone_end];

        let first_header_pointer = match transfer_frame_data_zone_construction_rules {
            TransferFrameDataZoneConstructionRules::PacketsSpanningMultipleFrames => match transfer_frame_data_field_header.first_header_or_last_valid_octet_pointer() {
                Some(FIRST_HEADER_POINTER_NO_PACKET_START) => None,
                Some(first_header_pointer) => {
                    let first_header_pointer = usize::from(first_header_pointer);

                    if first_header_pointer >= transfer_frame_data_zone.len() {
                        return Err(TransferFrameDataFieldExtractionError::InvalidFirstHeaderOrLastValidOctetPointer);
                    }

                    Some(first_header_pointer)
                },
                None => return Err(TransferFrameDataFieldExtractionError::InvalidFirstHeaderOrLastValidOctetPointer),
            },
            TransferFrameDataZoneConstructionRules::StartingSegment | TransferFrameDataZoneConstructionRules::ContinuingSegment | TransferFrameDataZoneConstructionRules::LastSegment => None,
            TransferFrameDataZoneConstructionRules::NoSegmentation => Some(0),
            _ => return Err(TransferFrameDataFieldExtractionError::InvalidTransferFrameDataZoneConstructionRules),
        };

        Ok(PacketExtractionProgress { transfer_frame_data_zone, transfer_frame_data_zone_construction_rules, first_header_pointer, loss_flag, offset: 0, continued: false })
    }

    /// CCSDS 732.1-B-3 - 4.3.2.2 MAP Packet Extraction Function for a Fixed-Length TFDZ
    fn packet_version_number(octet: u8) -> u8 {
        let mut packet_version_number = 0u8;

        packet_version_number |= (octet & 0b1110_0000) >> 5;

        packet_version_number
    }

    /// CCSDS 732.1-B-3 - 4.3.2.2 MAP Packet Extraction Function for a Fixed-Length TFDZ
    fn required_length(&self, packet: &[u8]) -> Result<(usize, bool), TransferFrameDataFieldExtractionError> {
        let first_octet = match packet.first() {
            Some(first_octet) => *first_octet,
            None => return Ok((1, false)),
        };

        let packet_version_number = Self::packet_version_number(first_octet);

        if !self.packet_transfer.valid_packet_version_numbers.contains(&packet_version_number) {
            return Err(TransferFrameDataFieldExtractionError::InvalidPacketVersionNumber);
        }

        let packet_header_length = match self.packet_length_field.packet_header_length(packet_version_number, first_octet) {
            Some(packet_header_length) => packet_header_length,
            None => return Err(TransferFrameDataFieldExtractionError::InvalidPacketVersionNumber),
        };

        let packet_header_start = 0usize;
        let packet_header_end = packet_header_start + packet_header_length;

        let packet_header = match packet.get(packet_header_start..packet_header_end) {
            Some(packet_header) => packet_header,
            None => return Ok((packet_header_length, false)),
        };

        match self.packet_length_field.packet_length(packet_version_number, packet_header) {
            Some(packet_length) if packet_length >= packet_header_length && packet_length <= self.packet_transfer.maximum_packet_length => Ok((packet_length, true)),
            _ => Err(TransferFrameDataFieldExtractionError::InvalidPacketLength),
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.2.2.3 MAP Packet Extraction Function for a Fixed-Length TFDZ
    fn append_packet(&mut self, octets: &[u8]) -> Result<bool, TransferFrameDataFieldExtractionError> {
        let mut consumed = 0usize;

        loop {
            let packet_start = 0usize;
            let packet_end = self.length;

            let (required_length, complete) = match self.required_length(&self.buffer[packet_start..packet_end]) {
                Ok(required_length) => required_length,
                Err(transfer_frame_data_field_extraction_error) => return Err(transfer_frame_data_field_extraction_error),
            };

            if self.length >= required_length && complete {
                return Ok(true);
            }

            let copied_length = (required_length - self.length).min(octets.len() - consumed);

            if copied_length == 0 {
                return Ok(false);
            }

            let octets_start = consumed;
            let octets_end = octets_start + copied_length;

            if let Err(transfer_frame_data_field_extraction_error) = self.append(&octets[octets_start..octets_end]) {
                return Err(transfer_frame_data_field_extraction_error);
            }

            consumed = octets_end;
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.2.3.2 MAP Packet Extraction Function for a Variable-Length TFDZ
    fn append(&mut self, octets: &[u8]) -> Result<(), TransferFrameDataFieldExtractionError> {
        let buffer_start = self.length;
        let buffer_end = buffer_start + octets.len();

        if buffer_end > self.packet_transfer.maximum_packet_length {
            self.length = 0;

            return Err(TransferFrameDataFieldExtractionError::InvalidPacketLength);
        }

        match self.buffer.get_mut(buffer_start..buffer_end) {
            Some(buffer) => buffer.copy_from_slice(octets),
            None => {
                self.length = 0;

                return Err(TransferFrameDataFieldExtractionError::InvalidPacketLength);
            },
        }

        self.length = buffer_end;

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.3.2.2 MAP Packet Extraction Function for a Fixed-Length TFDZ
    fn idle_packet(&self, packet: &[u8]) -> bool {
        let first_octet = match packet.first() {
            Some(first_octet) => *first_octet,
            None => return false,
        };

        let packet_version_number = Self::packet_version_number(first_octet);

        match self.packet_length_field.packet_header_length(packet_version_number, first_octet) {
            Some(packet_header_length) => {
                let packet_header_start = 0usize;
                let packet_header_end = packet_header_start + packet_header_length;

                match packet.get(packet_header_start..packet_header_end) {
                    Some(packet_header) => self.packet_length_field.idle_packet(packet_version_number, packet_header),
                    None => false,
                }
            },
            None => false,
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.2.2 MAP Packet Extraction Function for a Fixed-Length TFDZ
    fn deliverable(&self, complete: bool) -> bool {
        let packet_start = 0usize;
        let packet_end = self.length;

        packet_end > 0 && (complete || self.packet_transfer.incomplete_packets_required) && !self.idle_packet(&self.buffer[packet_start..packet_end])
    }

    /// CCSDS 732.1-B-3 - 4.3.2.2 MAP Packet Extraction Function for a Fixed-Length TFDZ
    fn reassembled<'p>(&mut self, complete: bool) -> ExtractedPacket<'p> {
        let packet_start = 0usize;
        let packet_end = self.length;

        self.length = 0;

        let packet_version_number = Self::packet_version_number(self.buffer[packet_start]);
        let packet_quality_indicator = if complete { PacketQualityIndicator::Complete } else { PacketQualityIndicator::Partial };

        ExtractedPacket { packet_location: PacketLocation::Buffer { packet_end }, packet_version_number, packet_quality_indicator }
    }

    /// CCSDS 732.1-B-3 - 4.3.2.5 MAP Packet Extraction Function
    pub(crate) fn packet<'a>(&'a self, extracted_packet: ExtractedPacket<'a>) -> PacketExtractionOutput<'a> {
        let packet = match extracted_packet.packet_location {
            PacketLocation::TransferFrameDataZone(packet) => packet,
            PacketLocation::Buffer { packet_end } => {
                let packet_start = 0usize;

                &self.buffer[packet_start..packet_end]
            },
        };

        PacketExtractionOutput { packet, packet_version_number: extracted_packet.packet_version_number, packet_quality_indicator: extracted_packet.packet_quality_indicator }
    }

    /// CCSDS 732.1-B-3 - 4.3.2 MAP Packet Extraction Function
    pub(crate) fn next_packet<'p>(&mut self, packet_extraction_progress: &mut PacketExtractionProgress<'p>) -> Option<Result<ExtractedPacket<'p>, TransferFrameDataFieldExtractionError>> {
        let transfer_frame_data_zone_length = packet_extraction_progress.transfer_frame_data_zone.len();

        if !packet_extraction_progress.continued {
            match packet_extraction_progress.transfer_frame_data_zone_construction_rules {
                TransferFrameDataZoneConstructionRules::PacketsSpanningMultipleFrames => {
                    let continuation_start = 0usize;
                    let continuation_end = packet_extraction_progress.first_header_pointer.unwrap_or(transfer_frame_data_zone_length);

                    packet_extraction_progress.continued = true;
                    packet_extraction_progress.offset = continuation_end;

                    if self.length > 0 {
                        let complete = if packet_extraction_progress.loss_flag {
                            false
                        } else {
                            match self.append_packet(&packet_extraction_progress.transfer_frame_data_zone[continuation_start..continuation_end]) {
                                Ok(complete) => complete,
                                Err(transfer_frame_data_field_extraction_error) => {
                                    self.length = 0;

                                    return Some(Err(transfer_frame_data_field_extraction_error));
                                },
                            }
                        };

                        if !complete && packet_extraction_progress.first_header_pointer.is_none() && !packet_extraction_progress.loss_flag {
                            return None;
                        }

                        if self.deliverable(complete) {
                            return Some(Ok(self.reassembled(complete)));
                        }

                        self.length = 0;
                    }
                },
                TransferFrameDataZoneConstructionRules::StartingSegment | TransferFrameDataZoneConstructionRules::NoSegmentation => {
                    if self.length > 0 {
                        if self.deliverable(false) {
                            return Some(Ok(self.reassembled(false)));
                        }

                        self.length = 0;
                    }

                    packet_extraction_progress.continued = true;

                    if packet_extraction_progress.transfer_frame_data_zone_construction_rules == TransferFrameDataZoneConstructionRules::StartingSegment {
                        packet_extraction_progress.offset = transfer_frame_data_zone_length;

                        if let Err(transfer_frame_data_field_extraction_error) = self.append(packet_extraction_progress.transfer_frame_data_zone) {
                            return Some(Err(transfer_frame_data_field_extraction_error));
                        }

                        return None;
                    }
                },
                TransferFrameDataZoneConstructionRules::ContinuingSegment | TransferFrameDataZoneConstructionRules::LastSegment => {
                    packet_extraction_progress.continued = true;
                    packet_extraction_progress.offset = transfer_frame_data_zone_length;

                    if self.length == 0 {
                        return None;
                    }

                    if packet_extraction_progress.loss_flag {
                        if self.deliverable(false) {
                            return Some(Ok(self.reassembled(false)));
                        }

                        self.length = 0;

                        return None;
                    }

                    if let Err(transfer_frame_data_field_extraction_error) = self.append(packet_extraction_progress.transfer_frame_data_zone) {
                        return Some(Err(transfer_frame_data_field_extraction_error));
                    }

                    if packet_extraction_progress.transfer_frame_data_zone_construction_rules == TransferFrameDataZoneConstructionRules::ContinuingSegment {
                        return None;
                    }

                    return Some(Ok(self.reassembled(true)));
                },
                _ => unreachable!(),
            }
        }

        while packet_extraction_progress.offset < transfer_frame_data_zone_length {
            let packet_start = packet_extraction_progress.offset;
            let remaining = &packet_extraction_progress.transfer_frame_data_zone[packet_start..transfer_frame_data_zone_length];

            let (required_length, complete) = match self.required_length(remaining) {
                Ok(required_length) => required_length,
                Err(transfer_frame_data_field_extraction_error) => {
                    packet_extraction_progress.offset = transfer_frame_data_zone_length;

                    return Some(Err(transfer_frame_data_field_extraction_error));
                },
            };

            if !complete || required_length > remaining.len() {
                packet_extraction_progress.offset = transfer_frame_data_zone_length;

                if packet_extraction_progress.transfer_frame_data_zone_construction_rules != TransferFrameDataZoneConstructionRules::PacketsSpanningMultipleFrames {
                    return Some(Err(TransferFrameDataFieldExtractionError::InvalidPacketLength));
                }

                if let Err(transfer_frame_data_field_extraction_error) = self.append(remaining) {
                    return Some(Err(transfer_frame_data_field_extraction_error));
                }

                return None;
            }

            let packet_end = packet_start + required_length;
            let packet = &packet_extraction_progress.transfer_frame_data_zone[packet_start..packet_end];

            packet_extraction_progress.offset = packet_end;

            if !self.idle_packet(packet) {
                let packet_version_number = Self::packet_version_number(packet_extraction_progress.transfer_frame_data_zone[packet_start]);

                return Some(Ok(ExtractedPacket { packet_location: PacketLocation::TransferFrameDataZone(packet), packet_version_number, packet_quality_indicator: PacketQualityIndicator::Complete }));
            }
        }

        None
    }
}

/// CCSDS 732.1-B-3 - 4.3.2 MAP Packet Extraction Function
pub struct PacketExtractionProgress<'p> {
    transfer_frame_data_zone: &'p [u8],
    transfer_frame_data_zone_construction_rules: TransferFrameDataZoneConstructionRules,
    first_header_pointer: Option<usize>,
    loss_flag: bool,
    offset: usize,
    continued: bool,
}

/// CCSDS 732.1-B-3 - 4.3.2 MAP Packet Extraction Function
enum PacketLocation<'p> {
    TransferFrameDataZone(&'p [u8]),
    Buffer { packet_end: usize },
}

/// CCSDS 732.1-B-3 - 4.3.2.5 MAP Packet Extraction Function
pub(crate) struct ExtractedPacket<'p> {
    packet_location: PacketLocation<'p>,
    packet_version_number: u8,
    packet_quality_indicator: PacketQualityIndicator,
}

/// CCSDS 732.1-B-3 - 4.3.3 MAPA_SDU Extraction Function
pub(crate) enum ReassembledServiceDataUnit<'a> {
    TransferFrameDataZone(&'a [u8]),
    Buffer { service_data_unit_end: usize },
}

/// CCSDS 732.1-B-3 - 4.3.3 MAPA_SDU Extraction Function
pub struct AccessServiceDataUnitExtraction<'b> {
    buffer: &'b mut [u8],
    length: usize,
}

impl<'b> AccessServiceDataUnitExtraction<'b> {
    /// CCSDS 732.1-B-3 - 4.3.3 MAPA_SDU Extraction Function
    pub fn new(buffer: &'b mut [u8]) -> Result<Self, TransferFrameDataFieldExtractionError> {
        if buffer.is_empty() {
            return Err(TransferFrameDataFieldExtractionError::InvalidBufferLength);
        }

        Ok(Self { buffer, length: 0 })
    }

    /// CCSDS 732.1-B-3 - 4.3.3 MAPA_SDU Extraction Function
    pub fn extract<'a>(&'a mut self, transfer_frame_data_field: &'a [u8], loss_flag: bool) -> Result<Option<&'a [u8]>, TransferFrameDataFieldExtractionError> {
        match self.reassemble(transfer_frame_data_field, loss_flag) {
            Ok(Some(reassembled_service_data_unit)) => Ok(Some(self.service_data_unit(reassembled_service_data_unit))),
            Ok(None) => Ok(None),
            Err(transfer_frame_data_field_extraction_error) => Err(transfer_frame_data_field_extraction_error),
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.3 MAPA_SDU Extraction Function
    pub(crate) fn reassemble<'a>(&mut self, transfer_frame_data_field: &'a [u8], loss_flag: bool) -> Result<Option<ReassembledServiceDataUnit<'a>>, TransferFrameDataFieldExtractionError> {
        let transfer_frame_data_field = match TransferFrameDataField::new(transfer_frame_data_field) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(transfer_frame_data_field_error) => return Err(TransferFrameDataFieldExtractionError::TransferFrameDataFieldError(transfer_frame_data_field_error)),
        };

        let transfer_frame_data_field_header = match transfer_frame_data_field.transfer_frame_data_field_header() {
            Ok(transfer_frame_data_field_header) => transfer_frame_data_field_header,
            Err(transfer_frame_data_field_error) => return Err(TransferFrameDataFieldExtractionError::TransferFrameDataFieldError(transfer_frame_data_field_error)),
        };

        let transfer_frame_data_zone_construction_rules = transfer_frame_data_field_header.transfer_frame_data_zone_construction_rules();
        let transfer_frame_data_zone_start = transfer_frame_data_zone_construction_rules.transfer_frame_data_field_header_length();
        let transfer_frame_data_zone_end = transfer_frame_data_field.buffer().len();
        let transfer_frame_data_zone = &transfer_frame_data_field.buffer()[transfer_frame_data_zone_start..transfer_frame_data_zone_end];

        if loss_flag {
            self.length = 0;
        }

        match transfer_frame_data_zone_construction_rules {
            TransferFrameDataZoneConstructionRules::StartOfAccessServiceDataUnit | TransferFrameDataZoneConstructionRules::ContinuingPortionOfAccessServiceDataUnit => {
                let last_valid_octet_pointer = match transfer_frame_data_field_header.first_header_or_last_valid_octet_pointer() {
                    Some(last_valid_octet_pointer) => last_valid_octet_pointer,
                    None => return Err(TransferFrameDataFieldExtractionError::InvalidFirstHeaderOrLastValidOctetPointer),
                };

                let portion_start = 0usize;

                let portion_end = match last_valid_octet_pointer {
                    LAST_VALID_OCTET_POINTER_NOT_COMPLETED => transfer_frame_data_zone.len(),
                    last_valid_octet_pointer => usize::from(last_valid_octet_pointer) + 1,
                };

                if portion_end > transfer_frame_data_zone.len() {
                    self.length = 0;

                    return Err(TransferFrameDataFieldExtractionError::InvalidFirstHeaderOrLastValidOctetPointer);
                }

                if transfer_frame_data_zone_construction_rules == TransferFrameDataZoneConstructionRules::StartOfAccessServiceDataUnit {
                    self.length = 0;
                } else if self.length == 0 {
                    return Ok(None);
                }

                if let Err(transfer_frame_data_field_extraction_error) = self.append(&transfer_frame_data_zone[portion_start..portion_end]) {
                    return Err(transfer_frame_data_field_extraction_error);
                }

                if last_valid_octet_pointer == LAST_VALID_OCTET_POINTER_NOT_COMPLETED {
                    return Ok(None);
                }

                Ok(Some(self.reassembled()))
            },
            TransferFrameDataZoneConstructionRules::StartingSegment => {
                self.length = 0;

                if let Err(transfer_frame_data_field_extraction_error) = self.append(transfer_frame_data_zone) {
                    return Err(transfer_frame_data_field_extraction_error);
                }

                Ok(None)
            },
            TransferFrameDataZoneConstructionRules::ContinuingSegment | TransferFrameDataZoneConstructionRules::LastSegment => {
                if self.length == 0 {
                    return Ok(None);
                }

                if let Err(transfer_frame_data_field_extraction_error) = self.append(transfer_frame_data_zone) {
                    return Err(transfer_frame_data_field_extraction_error);
                }

                if transfer_frame_data_zone_construction_rules == TransferFrameDataZoneConstructionRules::ContinuingSegment {
                    return Ok(None);
                }

                Ok(Some(self.reassembled()))
            },
            TransferFrameDataZoneConstructionRules::NoSegmentation => {
                self.length = 0;

                Ok(Some(ReassembledServiceDataUnit::TransferFrameDataZone(transfer_frame_data_zone)))
            },
            _ => Err(TransferFrameDataFieldExtractionError::InvalidTransferFrameDataZoneConstructionRules),
        }
    }

    /// CCSDS 732.1-B-3 - 4.3.3 MAPA_SDU Extraction Function
    fn append(&mut self, octets: &[u8]) -> Result<(), TransferFrameDataFieldExtractionError> {
        let buffer_start = self.length;
        let buffer_end = buffer_start + octets.len();

        match self.buffer.get_mut(buffer_start..buffer_end) {
            Some(buffer) => buffer.copy_from_slice(octets),
            None => {
                self.length = 0;

                return Err(TransferFrameDataFieldExtractionError::InvalidServiceDataUnitLength);
            },
        }

        self.length = buffer_end;

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.3.3 MAPA_SDU Extraction Function
    fn reassembled<'a>(&mut self) -> ReassembledServiceDataUnit<'a> {
        let service_data_unit_end = self.length;

        self.length = 0;

        ReassembledServiceDataUnit::Buffer { service_data_unit_end }
    }

    /// CCSDS 732.1-B-3 - 4.3.3 MAPA_SDU Extraction Function
    pub(crate) fn service_data_unit<'a>(&'a self, reassembled_service_data_unit: ReassembledServiceDataUnit<'a>) -> &'a [u8] {
        match reassembled_service_data_unit {
            ReassembledServiceDataUnit::TransferFrameDataZone(service_data_unit) => service_data_unit,
            ReassembledServiceDataUnit::Buffer { service_data_unit_end } => {
                let service_data_unit_start = 0usize;

                &self.buffer[service_data_unit_start..service_data_unit_end]
            },
        }
    }
}

#[cfg(test)]
pub(crate) mod test {
    use ccsds_cop1_rs::function::Timer;
    use ccsds_cop1_rs::function::frame_acceptance_and_reporting_mechanism::frame_acceptance_and_reporting_mechanism::FrameAcceptanceAndReportingMechanism;
    use ccsds_cop1_rs::function::frame_operation_procedure::State;
    use ccsds_cop1_rs::function::frame_operation_procedure::frame_operation_procedure::FrameOperationProcedure;
    use ccsds_cop1_rs::function::frame_operation_procedure::sent_queue::SentQueue;
    use ccsds_cop1_rs::function::frame_operation_procedure::sent_queue::SentQueueEntry;
    use ccsds_cop1_rs::function::frame_operation_procedure::wait_queue::WaitQueue;
    use ccsds_cop1_rs::function::managed_parameters::FrameAcceptanceAndReportingMechanismManagedParameters;
    use ccsds_cop1_rs::function::managed_parameters::FrameOperationProcedureManagedParameters;
    use ccsds_cop1_rs::function::managed_parameters::TimeoutType;
    use ccsds_cop1_rs::function::managed_parameters::TypeAdFrameRetransmission;

    use crate::function::AccessServiceDataUnitConstruction;
    use crate::function::AccessServiceDataUnitExtraction;
    use crate::function::ApplySecurity;
    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::NoSpaceDataLinkSecurityError;
    use crate::function::PacketConstruction;
    use crate::function::PacketExtraction;
    use crate::function::PacketExtractionOutput;
    use crate::function::ProcessSecurity;
    use crate::function::SpacePacketAndEncapsulationPacket;
    use crate::function::TransferFrameDataFieldConstructionError;
    use crate::function::TransferFrameDataFieldExtractionError;
    use crate::function::managed_parameters::SpaceDataLinkSecurityManagedParameters;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::IDLE_PATTERN;
    use crate::function::managed_parameters::test::PACKET_TRANSFER;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::next_virtual_channel_frame_count;
    use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::UslpFrameOperationProcedure;
    use crate::service::GlobalMultiplexerAccessPointIdentifier;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::PacketQualityIndicator;
    use crate::service::communications_operation_procedures_management_service::RequestIdentifier;
    use crate::service::communications_operation_procedures_management_service::UslpCommunicationsOperationProcedureParameters;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;

    const PACKET_PRIMARY_HEADER_LENGTH: usize = 6;
    pub(crate) const TOY_SECURITY_HEADER: [u8; 2] = [0x00, 0x01];
    pub(crate) const TOY_KEY: u8 = 0x5A;
    pub(crate) const SPACE_DATA_LINK_SECURITY: SpaceDataLinkSecurityManagedParameters = SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: TOY_SECURITY_HEADER.len(), length_of_space_data_link_security_trailer: None };

    pub(crate) const FRAME_DATA_UNIT_LENGTH: usize = 128;
    pub(crate) const SENT_QUEUE_LENGTH: usize = 8;

    pub(crate) type TestCommunicationsOperationProcedureParameters = UslpCommunicationsOperationProcedureParameters<TestParameters>;
    pub(crate) type TestFrameOperationProcedure<'q, 's> = UslpFrameOperationProcedure<'q, 's, TestParameters, TestTimer>;
    pub(crate) type TestSentQueueEntry<'s> = SentQueueEntry<'s, RequestIdentifier<u32, u32>>;

    #[derive(Debug, Default)]
    pub(crate) struct TestTimer {
        pub(crate) running: bool,
    }

    impl Timer for TestTimer {
        fn start(&mut self, _timer_initial_value: u32) {
            self.running = true;
        }

        fn cancel(&mut self) {
            self.running = false;
        }
    }

    pub(crate) fn frame_operation_procedure<'q, 's>(virtual_channel_identifier: u8, wait_queue_buffer: &'s mut [u8], sent_queue_entries: &'q mut [TestSentQueueEntry<'s>], state: State) -> TestFrameOperationProcedure<'q, 's> {
        let managed_parameters = FrameOperationProcedureManagedParameters { timer_initial_value: 100, transmission_limit: 3, fop_sliding_window_width: SENT_QUEUE_LENGTH as u8, timeout_type: TimeoutType::Alert };

        match FrameOperationProcedure::new(global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier), managed_parameters, TestTimer::default(), WaitQueue::new(wait_queue_buffer), SentQueue::new(sent_queue_entries)) {
            Ok(mut frame_operation_procedure) => {
                frame_operation_procedure.state = state;
                frame_operation_procedure
            },
            Err(frame_operation_procedure_error) => panic!("{frame_operation_procedure_error:?}"),
        }
    }

    macro_rules! frame_operation_procedure_fixture {
        ($name:ident, $virtual_channel_identifier:expr, $state:expr) => {
            let mut wait_queue_buffer = [0u8; crate::function::test::FRAME_DATA_UNIT_LENGTH];
            let mut sent_queue_buffers = [[0u8; crate::function::test::FRAME_DATA_UNIT_LENGTH]; crate::function::test::SENT_QUEUE_LENGTH];
            let mut sent_queue_entries = sent_queue_buffers.each_mut().map(|buffer| ccsds_cop1_rs::function::frame_operation_procedure::sent_queue::SentQueueEntry::new(buffer));
            #[allow(unused_mut)]
            let mut $name = crate::function::test::frame_operation_procedure($virtual_channel_identifier, &mut wait_queue_buffer, &mut sent_queue_entries, $state);
        };
    }

    pub(crate) use frame_operation_procedure_fixture;

    pub(crate) fn frame_acceptance_and_reporting_mechanism(virtual_channel_identifier: u8) -> FrameAcceptanceAndReportingMechanism<TestCommunicationsOperationProcedureParameters> {
        let managed_parameters = FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed, farm_sliding_window_width: 20, farm_positive_window_width: 10, farm_negative_window_width: 10, communications_link_control_word_reporting_period: 1_000_000 };

        match FrameAcceptanceAndReportingMechanism::new(global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier), managed_parameters) {
            Ok(frame_acceptance_and_reporting_mechanism) => frame_acceptance_and_reporting_mechanism,
            Err(frame_acceptance_and_reporting_mechanism_error) => panic!("{frame_acceptance_and_reporting_mechanism_error:?}"),
        }
    }

    pub(crate) fn encode_frame_error_control_field(transfer_frame: &mut [u8]) {
        let frame_error_control_field_start = transfer_frame.len() - 2;
        let (encoded_transfer_frame, frame_error_control_field) = transfer_frame.split_at_mut(frame_error_control_field_start);

        match crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut::new(frame_error_control_field) {
            Ok(mut frame_error_control_field) => frame_error_control_field.frame_error_control_field_encoding_procedure(encoded_transfer_frame),
            Err(frame_error_control_field_error) => panic!("{frame_error_control_field_error:?}"),
        }
    }

    pub(crate) fn space_packet<const LENGTH: usize>(fill: u8) -> [u8; LENGTH] {
        let mut packet = [fill; LENGTH];
        let packet_data_length = (LENGTH - PACKET_PRIMARY_HEADER_LENGTH - 1) as u16;
        let packet_identification_start = 0usize;
        let packet_identification_end = 4usize;
        let packet_data_length_start = packet_identification_end;
        let packet_data_length_end = PACKET_PRIMARY_HEADER_LENGTH;

        packet[packet_identification_start..packet_identification_end].copy_from_slice(&[0x08, 0x01, 0xC0, 0x00]);
        packet[packet_data_length_start..packet_data_length_end].copy_from_slice(&packet_data_length.to_be_bytes());
        packet
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum ToySecurityError {
        InvalidLength,
        InvalidSecurityHeader,
    }

    pub(crate) struct ToySecurity;

    impl ToySecurity {
        fn apply_keystream(data: &mut [u8]) {
            for octet in data.iter_mut() {
                *octet ^= TOY_KEY;
            }
        }
    }

    impl ApplySecurity for ToySecurity {
        type Error = ToySecurityError;

        fn apply_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, transfer_frame_data_field_end: usize, _global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, _global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error> {
            let security_header_end = security_header_start + TOY_SECURITY_HEADER.len();
            let secured_end = transfer_frame.len();

            if security_header_end > transfer_frame_data_field_end || transfer_frame_data_field_end != secured_end {
                return Err(ToySecurityError::InvalidLength);
            }

            let user_data_start = security_header_end;
            let user_data_end = transfer_frame_data_field_end;

            transfer_frame[security_header_start..security_header_end].copy_from_slice(&TOY_SECURITY_HEADER);
            ToySecurity::apply_keystream(&mut transfer_frame[user_data_start..user_data_end]);

            Ok(&mut transfer_frame[security_header_start..secured_end])
        }
    }

    impl ProcessSecurity for ToySecurity {
        type Error = ToySecurityError;

        fn process_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, _global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, _global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error> {
            let security_header_end = security_header_start + TOY_SECURITY_HEADER.len();
            let transfer_frame_data_field_end = transfer_frame.len();

            if security_header_end > transfer_frame_data_field_end {
                return Err(ToySecurityError::InvalidLength);
            }

            if transfer_frame[security_header_start..security_header_end] != TOY_SECURITY_HEADER {
                return Err(ToySecurityError::InvalidSecurityHeader);
            }

            let user_data_start = security_header_end;
            let user_data_end = transfer_frame_data_field_end;

            ToySecurity::apply_keystream(&mut transfer_frame[user_data_start..user_data_end]);

            Ok(&mut transfer_frame[user_data_start..user_data_end])
        }
    }

    fn build_packet_construction(transfer_frame_type: TransferFrameType, blocking: bool, buffer: &mut [u8]) -> PacketConstruction<'static, '_> {
        let transfer_frame_data_field_length = buffer.len();

        match PacketConstruction::new(transfer_frame_type, PACKET_TRANSFER, blocking, 0, transfer_frame_data_field_length, buffer) {
            Ok(packet_construction) => packet_construction,
            Err(transfer_frame_data_field_construction_error) => panic!("{transfer_frame_data_field_construction_error:?}"),
        }
    }

    #[test]
    fn constructs_fixed_length_packet_transfer_frame_data_fields() {
        let mut buffer = [0u8; 13];
        let mut packet_construction = build_packet_construction(TransferFrameType::FixedLength, false, &mut buffer);
        let first = space_packet::<7>(0x11);
        let second = space_packet::<8>(0x22);

        match packet_construction.process(0, &first) {
            Ok(mut iterator) => assert_eq!(iterator.next_transfer_frame_data_field(), None),
            Err(transfer_frame_data_field_construction_error) => panic!("{transfer_frame_data_field_construction_error:?}"),
        }

        match packet_construction.process(0, &second) {
            Ok(mut iterator) => {
                assert_eq!(iterator.next_transfer_frame_data_field(), Some(&[0x00, 0x00, 0x00, 0x08, 0x01, 0xC0, 0x00, 0x00, 0x00, 0x11, 0x08, 0x01, 0xC0][..]));
                assert_eq!(iterator.next_transfer_frame_data_field(), None);
            },
            Err(transfer_frame_data_field_construction_error) => panic!("{transfer_frame_data_field_construction_error:?}"),
        }

        assert!(!packet_construction.is_empty());
        assert_eq!(packet_construction.release(), Ok(Some(&[0x00, 0x00, 0x05, 0x00, 0x00, 0x01, 0x22, 0x22, 0xE1, 0x05, 0x00, 0x00, 0x00][..])));
        assert_eq!(packet_construction.release(), Ok(None));
        assert_eq!(packet_construction.process(1, &first).err(), Some(TransferFrameDataFieldConstructionError::InvalidPacketVersionNumber));
        assert_eq!(packet_construction.process(0, &[]).err(), Some(TransferFrameDataFieldConstructionError::InvalidPacketLength));
    }

    #[test]
    fn inserts_encapsulation_idle_packets() {
        let mut buffer = [0u8; 4];
        let mut packet_construction = build_packet_construction(TransferFrameType::FixedLength, false, &mut buffer);

        match packet_construction.process(0, &[0x08]) {
            Ok(mut iterator) => assert_eq!(iterator.next_transfer_frame_data_field(), Some(&[0x00, 0x00, 0x00, 0x08][..])),
            Err(transfer_frame_data_field_construction_error) => panic!("{transfer_frame_data_field_construction_error:?}"),
        }

        let mut buffer = [0u8; 300];
        let mut packet_construction = build_packet_construction(TransferFrameType::FixedLength, false, &mut buffer);

        match packet_construction.process(0, &[0x08]) {
            Ok(mut iterator) => assert_eq!(iterator.next_transfer_frame_data_field(), None),
            Err(transfer_frame_data_field_construction_error) => panic!("{transfer_frame_data_field_construction_error:?}"),
        }

        match packet_construction.release() {
            Ok(Some(transfer_frame_data_field)) => assert_eq!(transfer_frame_data_field[..10], [0x00, 0x00, 0x00, 0x08, 0xE2, 0x00, 0x01, 0x28, 0x00, 0x00]),
            other => panic!("{other:?}"),
        }

        let mut buffer = [0u8; 5];
        let mut packet_construction = build_packet_construction(TransferFrameType::FixedLength, false, &mut buffer);

        match packet_construction.process(0, &[0x08]) {
            Ok(mut iterator) => assert_eq!(iterator.next_transfer_frame_data_field(), None),
            Err(transfer_frame_data_field_construction_error) => panic!("{transfer_frame_data_field_construction_error:?}"),
        }

        assert_eq!(packet_construction.release(), Ok(Some(&[0x00, 0x00, 0x00, 0x08, 0xE0][..])));
    }

    #[test]
    fn segments_variable_length_packet_transfer_frame_data_fields() {
        let mut buffer = [0u8; 5];
        let mut packet_construction = build_packet_construction(TransferFrameType::VariableLength, false, &mut buffer);
        let packet = space_packet::<9>(0x33);

        match packet_construction.process(0, &packet) {
            Ok(mut iterator) => {
                assert_eq!(iterator.next_transfer_frame_data_field(), Some(&[0x80, 0x08, 0x01, 0xC0, 0x00][..]));
                assert_eq!(iterator.next_transfer_frame_data_field(), Some(&[0xA0, 0x00, 0x02, 0x33, 0x33][..]));
                assert_eq!(iterator.next_transfer_frame_data_field(), Some(&[0xC0, 0x33][..]));
                assert_eq!(iterator.next_transfer_frame_data_field(), None);
            },
            Err(transfer_frame_data_field_construction_error) => panic!("{transfer_frame_data_field_construction_error:?}"),
        }

        match packet_construction.process(0, &packet[..4]) {
            Ok(mut iterator) => {
                assert_eq!(iterator.next_transfer_frame_data_field(), Some(&[0xE0, 0x08, 0x01, 0xC0, 0x00][..]));
                assert_eq!(iterator.next_transfer_frame_data_field(), None);
            },
            Err(transfer_frame_data_field_construction_error) => panic!("{transfer_frame_data_field_construction_error:?}"),
        }

        assert_eq!(packet_construction.release(), Ok(None));
    }

    #[test]
    fn blocks_variable_length_packet_transfer_frame_data_fields() {
        let mut buffer = [0u8; 6];
        let mut packet_construction = build_packet_construction(TransferFrameType::VariableLength, true, &mut buffer);

        for (packet, expected) in [(&[0x01u8, 0x02][..], None), (&[0x03, 0x04][..], None), (&[0x05, 0x06][..], Some(&[0xE0, 0x01, 0x02, 0x03, 0x04][..]))] {
            match packet_construction.process(0, packet) {
                Ok(mut iterator) => {
                    assert_eq!(iterator.next_transfer_frame_data_field(), expected);
                    assert_eq!(iterator.next_transfer_frame_data_field(), None);
                },
                Err(transfer_frame_data_field_construction_error) => panic!("{transfer_frame_data_field_construction_error:?}"),
            }
        }

        assert_eq!(packet_construction.release(), Ok(Some(&[0xE0, 0x05, 0x06][..])));
        assert_eq!(packet_construction.release(), Ok(None));
    }

    #[test]
    fn constructs_access_service_data_unit_transfer_frame_data_fields() {
        let fixed = match AccessServiceDataUnitConstruction::new(TransferFrameType::FixedLength, 6, 5, &IDLE_PATTERN) {
            Ok(access_service_data_unit_construction) => access_service_data_unit_construction,
            Err(transfer_frame_data_field_construction_error) => panic!("{transfer_frame_data_field_construction_error:?}"),
        };

        let mut buffer = [0u8; 6];

        assert_eq!(fixed.transfer_frame_data_field_length(), 6);
        assert_eq!(fixed.construct(&[1, 2, 3, 4, 5], 0, &mut buffer), Some((6, 3)));
        assert_eq!(buffer, [0x25, 0xFF, 0xFF, 1, 2, 3]);
        assert_eq!(fixed.construct(&[1, 2, 3, 4, 5], 3, &mut buffer), Some((6, 5)));
        assert_eq!(buffer, [0x45, 0x00, 0x01, 4, 5, 0x55]);
        assert_eq!(fixed.construct(&[1, 2, 3, 4, 5], 5, &mut buffer), None);

        let variable = match AccessServiceDataUnitConstruction::new(TransferFrameType::VariableLength, 4, 5, &[]) {
            Ok(access_service_data_unit_construction) => access_service_data_unit_construction,
            Err(transfer_frame_data_field_construction_error) => panic!("{transfer_frame_data_field_construction_error:?}"),
        };

        assert_eq!(variable.construct(&[1, 2, 3, 4], 0, &mut buffer), Some((4, 3)));
        assert_eq!(buffer[..4], [0x85, 1, 2, 3]);
        assert_eq!(variable.construct(&[1, 2, 3, 4], 3, &mut buffer), Some((2, 4)));
        assert_eq!(buffer[..2], [0xC5, 4]);
        assert_eq!(variable.construct(&[1, 2], 0, &mut buffer), Some((3, 2)));
        assert_eq!(buffer[..3], [0xE5, 1, 2]);

        assert_eq!(AccessServiceDataUnitConstruction::new(TransferFrameType::FixedLength, 3, 5, &IDLE_PATTERN), Err(TransferFrameDataFieldConstructionError::InvalidTransferFrameDataFieldLength));
        assert_eq!(AccessServiceDataUnitConstruction::new(TransferFrameType::FixedLength, 6, 32, &IDLE_PATTERN), Err(TransferFrameDataFieldConstructionError::InvalidUnifiedSpaceDataLinkProtocolIdentifier));
        assert_eq!(AccessServiceDataUnitConstruction::new(TransferFrameType::FixedLength, 6, 5, &[]), Err(TransferFrameDataFieldConstructionError::InvalidIdlePattern));
    }

    fn build_packet_extraction(buffer: &mut [u8]) -> PacketExtraction<'static, '_, SpacePacketAndEncapsulationPacket> {
        match PacketExtraction::new(PACKET_TRANSFER, SpacePacketAndEncapsulationPacket, buffer) {
            Ok(packet_extraction) => packet_extraction,
            Err(transfer_frame_data_field_extraction_error) => panic!("{transfer_frame_data_field_extraction_error:?}"),
        }
    }

    fn complete(packet: &[u8]) -> Option<Result<PacketExtractionOutput<'_>, TransferFrameDataFieldExtractionError>> {
        Some(Ok(PacketExtractionOutput { packet, packet_version_number: 0, packet_quality_indicator: PacketQualityIndicator::Complete }))
    }

    #[test]
    fn extracts_fixed_length_packet_transfer_frame_data_fields() {
        let mut buffer = [0u8; 64];
        let mut packet_extraction = build_packet_extraction(&mut buffer);
        let first = space_packet::<7>(0x11);
        let second = space_packet::<8>(0x22);

        match packet_extraction.extract(&[0x00, 0x00, 0x00, 0x08, 0x01, 0xC0, 0x00, 0x00, 0x00, 0x11, 0x08, 0x01, 0xC0], false) {
            Ok(mut packet_extraction_progress) => {
                assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), complete(&first));
                assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), None);
            },
            Err(transfer_frame_data_field_extraction_error) => panic!("{transfer_frame_data_field_extraction_error:?}"),
        }

        match packet_extraction.extract(&[0x00, 0x00, 0x05, 0x00, 0x00, 0x01, 0x22, 0x22, 0xE1, 0x05, 0x00, 0x00, 0x00], false) {
            Ok(mut packet_extraction_progress) => {
                assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), complete(&second));
                assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), None);
            },
            Err(transfer_frame_data_field_extraction_error) => panic!("{transfer_frame_data_field_extraction_error:?}"),
        }

        match packet_extraction.extract(&[0x00, 0xFF, 0xFF, 0xE0, 0xE0], false) {
            Ok(mut packet_extraction_progress) => assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), None),
            Err(transfer_frame_data_field_extraction_error) => panic!("{transfer_frame_data_field_extraction_error:?}"),
        }

        assert_eq!(packet_extraction.extract(&[0x00, 0x00, 0x05, 0x00], false).err(), Some(TransferFrameDataFieldExtractionError::InvalidFirstHeaderOrLastValidOctetPointer));
        assert_eq!(packet_extraction.extract(&[0x60, 0x00], false).err(), Some(TransferFrameDataFieldExtractionError::InvalidTransferFrameDataZoneConstructionRules));
    }

    #[test]
    fn reassembles_fixed_length_packets_across_transfer_frame_data_fields() {
        let mut buffer = [0u8; 64];
        let mut packet_extraction = build_packet_extraction(&mut buffer);
        let second = space_packet::<8>(0x22);

        match packet_extraction.extract(&[0x00, 0x00, 0x02, 0xE0, 0xE0, 0x08, 0x01, 0xC0], false) {
            Ok(mut packet_extraction_progress) => assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), None),
            Err(transfer_frame_data_field_extraction_error) => panic!("{transfer_frame_data_field_extraction_error:?}"),
        }

        match packet_extraction.extract(&[0x00, 0x00, 0x05, 0x00, 0x00, 0x01, 0x22, 0x22, 0xE0, 0xE0], false) {
            Ok(mut packet_extraction_progress) => {
                assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), complete(&second));
                assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), None);
            },
            Err(transfer_frame_data_field_extraction_error) => panic!("{transfer_frame_data_field_extraction_error:?}"),
        }

        match packet_extraction.extract(&[0x00, 0x00, 0x00, 0x08, 0x01, 0xC0], false) {
            Ok(mut packet_extraction_progress) => assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), None),
            Err(transfer_frame_data_field_extraction_error) => panic!("{transfer_frame_data_field_extraction_error:?}"),
        }

        match packet_extraction.extract(&[0x00, 0x00, 0x00, 0xE0, 0xE0], true) {
            Ok(mut packet_extraction_progress) => assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), None),
            Err(transfer_frame_data_field_extraction_error) => panic!("{transfer_frame_data_field_extraction_error:?}"),
        }
    }

    #[test]
    fn extracts_variable_length_packet_transfer_frame_data_fields() {
        let mut buffer = [0u8; 64];
        let mut packet_extraction = build_packet_extraction(&mut buffer);
        let packet = space_packet::<9>(0x33);
        let blocked = space_packet::<7>(0x44);
        let mut blocked_transfer_frame_data_field = [0xE0u8; 15];
        let first_start = 1usize;
        let first_end = first_start + blocked.len();
        let second_start = first_end;
        let second_end = second_start + blocked.len();

        blocked_transfer_frame_data_field[first_start..first_end].copy_from_slice(&blocked);
        blocked_transfer_frame_data_field[second_start..second_end].copy_from_slice(&blocked);

        for (transfer_frame_data_field, expected) in [(&[0x80, 0x08, 0x01, 0xC0, 0x00][..], None), (&[0xA0, 0x00, 0x02, 0x33, 0x33][..], None), (&[0xC0, 0x33][..], complete(&packet))] {
            match packet_extraction.extract(transfer_frame_data_field, false) {
                Ok(mut packet_extraction_progress) => {
                    assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), expected);
                    assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), None);
                },
                Err(transfer_frame_data_field_extraction_error) => panic!("{transfer_frame_data_field_extraction_error:?}"),
            }
        }

        match packet_extraction.extract(&blocked_transfer_frame_data_field, false) {
            Ok(mut packet_extraction_progress) => {
                assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), complete(&blocked));
                assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), complete(&blocked));
                assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), None);
            },
            Err(transfer_frame_data_field_extraction_error) => panic!("{transfer_frame_data_field_extraction_error:?}"),
        }

        match packet_extraction.extract(&[0xC0, 0x33], false) {
            Ok(mut packet_extraction_progress) => assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), None),
            Err(transfer_frame_data_field_extraction_error) => panic!("{transfer_frame_data_field_extraction_error:?}"),
        }

        match packet_extraction.extract(&[0xE0, 0x08, 0x01], false) {
            Ok(mut packet_extraction_progress) => assert_eq!(packet_extraction.next_packet(&mut packet_extraction_progress).map(|extracted_packet| extracted_packet.map(|extracted_packet| packet_extraction.packet(extracted_packet))), Some(Err(TransferFrameDataFieldExtractionError::InvalidPacketLength))),
            Err(transfer_frame_data_field_extraction_error) => panic!("{transfer_frame_data_field_extraction_error:?}"),
        }
    }

    #[test]
    fn extracts_access_service_data_units() {
        let mut buffer = [0u8; 8];

        let mut access_service_data_unit_extraction = match AccessServiceDataUnitExtraction::new(&mut buffer) {
            Ok(access_service_data_unit_extraction) => access_service_data_unit_extraction,
            Err(transfer_frame_data_field_extraction_error) => panic!("{transfer_frame_data_field_extraction_error:?}"),
        };

        assert_eq!(access_service_data_unit_extraction.extract(&[0x25, 0xFF, 0xFF, 1, 2, 3], false), Ok(None));
        assert_eq!(access_service_data_unit_extraction.extract(&[0x45, 0x00, 0x01, 4, 5, 0x55], false), Ok(Some(&[1u8, 2, 3, 4, 5][..])));
        assert_eq!(access_service_data_unit_extraction.extract(&[0x45, 0x00, 0x01, 4, 5, 0x55], false), Ok(None));
        assert_eq!(access_service_data_unit_extraction.extract(&[0x25, 0x00, 0x00, 7, 0x55, 0xAA], false), Ok(Some(&[7u8][..])));
        assert_eq!(access_service_data_unit_extraction.extract(&[0x85, 1, 2, 3], false), Ok(None));
        assert_eq!(access_service_data_unit_extraction.extract(&[0xA5, 4], false), Ok(None));
        assert_eq!(access_service_data_unit_extraction.extract(&[0xC5, 5], false), Ok(Some(&[1u8, 2, 3, 4, 5][..])));
        assert_eq!(access_service_data_unit_extraction.extract(&[0x85, 1, 2, 3], false), Ok(None));
        assert_eq!(access_service_data_unit_extraction.extract(&[0xC5, 5], true), Ok(None));
        assert_eq!(access_service_data_unit_extraction.extract(&[0xE5, 9, 8], false), Ok(Some(&[9u8, 8][..])));
        assert_eq!(access_service_data_unit_extraction.extract(&[0x25, 0x00, 0x09, 1], false), Err(TransferFrameDataFieldExtractionError::InvalidFirstHeaderOrLastValidOctetPointer));
        assert_eq!(access_service_data_unit_extraction.extract(&[0x65, 1], false), Err(TransferFrameDataFieldExtractionError::InvalidTransferFrameDataZoneConstructionRules));
        assert_eq!(access_service_data_unit_extraction.extract(&[0xE5, 1, 2, 3, 4, 5, 6, 7, 8, 9], false), Ok(Some(&[1u8, 2, 3, 4, 5, 6, 7, 8, 9][..])));
        assert_eq!(access_service_data_unit_extraction.extract(&[0x85, 1, 2, 3, 4, 5, 6, 7, 8, 9], false), Err(TransferFrameDataFieldExtractionError::InvalidServiceDataUnitLength));
    }

    #[test]
    fn counts_virtual_channel_frames() {
        assert_eq!(next_virtual_channel_frame_count(5, 0), 0);
        assert_eq!(next_virtual_channel_frame_count(0xFE, 1), 0xFF);
        assert_eq!(next_virtual_channel_frame_count(0xFF, 1), 0);
        assert_eq!(next_virtual_channel_frame_count(0xFFFF, 2), 0);
        assert_eq!(next_virtual_channel_frame_count(u64::MAX, 7), 0);
    }

    #[test]
    fn rejects_without_space_data_link_security() {
        let mut transfer_frame = [0u8; 8];
        let global_virtual_channel_identifier = global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1);

        assert_eq!(ApplySecurity::apply_security(&mut NoSpaceDataLinkSecurity, &mut transfer_frame, 5, 8, &global_virtual_channel_identifier, None).map(|secured| secured.len()), Err(NoSpaceDataLinkSecurityError::SpaceDataLinkSecurityNotSupported));
        assert_eq!(ProcessSecurity::process_security(&mut NoSpaceDataLinkSecurity, &mut transfer_frame, 5, &global_virtual_channel_identifier, None).map(|user_data| user_data.len()), Err(NoSpaceDataLinkSecurityError::SpaceDataLinkSecurityNotSupported));
    }
}
