pub mod managed_parameters;
pub mod packet_processing_function;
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
pub mod packet_extraction_function;

use core::convert::Infallible;

use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE;
use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET;
use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::packet_header::PacketHeader;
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

use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 132.0-B-3 - 3.2.2 Packet
pub trait PacketLengthField {
    /// CCSDS 132.0-B-3 - 3.2.2.3 Packet Length Field
    fn packet_header_length(&self, packet_version_number: u8, first_octet: u8) -> Option<usize>;

    /// CCSDS 132.0-B-3 - 3.2.2.3 Packet Length Field
    fn packet_length(&self, packet_version_number: u8, packet_header: &[u8]) -> Option<usize>;

    /// CCSDS 132.0-B-3 - 4.3.2.5 Packet Extraction Function
    fn idle_packet(&self, packet_version_number: u8, packet_header: &[u8]) -> bool;
}

/// CCSDS 132.0-B-3 - 4.2.2.5 Packet Processing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SpacePacketAndEncapsulationPacket;

impl PacketLengthField for SpacePacketAndEncapsulationPacket {
    /// CCSDS 132.0-B-3 - 3.2.2.3 Packet Length Field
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

    /// CCSDS 132.0-B-3 - 3.2.2.3 Packet Length Field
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

    /// CCSDS 132.0-B-3 - 4.3.2.5 Packet Extraction Function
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

/// CCSDS 132.0-B-3 - 6.4.3 Virtual Channel Generation Function with SDLS
pub trait ApplySecurity {
    type Error;

    /// CCSDS 132.0-B-3 - 6.4.3 Virtual Channel Generation Function with SDLS
    fn apply_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, transfer_frame_data_field_end: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<&'b mut [u8], Self::Error>;
}

/// CCSDS 132.0-B-3 - 6.5.4 Virtual Channel Reception Function with SDLS
pub trait ProcessSecurity {
    type Error;

    /// CCSDS 132.0-B-3 - 6.5.4 Virtual Channel Reception Function with SDLS
    fn process_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<&'b mut [u8], Self::Error>;
}

impl<'p, 'c, 's, 'k, 'm, Parameters, Cryptography> ApplySecurity for ApplySecurityFunction<'p, 'c, 's, 'k, 'm, Parameters, Cryptography>
where
    Parameters: SpaceDataLinkSecurityParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier, GlobalMultiplexerAccessPointIdentifier = Infallible>,
    Cryptography: CryptographicFunction<Parameters>,
{
    type Error = ApplySecurityFunctionError<Cryptography::Error>;

    /// CCSDS 132.0-B-3 - 6.4.3 Virtual Channel Generation Function with SDLS
    fn apply_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, transfer_frame_data_field_end: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<&'b mut [u8], Self::Error> {
        ApplySecurityFunction::apply_security(self, transfer_frame, security_header_start, transfer_frame_data_field_end, global_virtual_channel_identifier, None)
    }
}

impl<'p, 'c, 's, 'k, 'm, Parameters, Cryptography> ProcessSecurity for ProcessSecurityFunction<'p, 'c, 's, 'k, 'm, Parameters, Cryptography>
where
    Parameters: SpaceDataLinkSecurityParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier, GlobalMultiplexerAccessPointIdentifier = Infallible>,
    Cryptography: CryptographicFunction<Parameters>,
{
    type Error = ProcessSecurityFunctionError<Cryptography::Error>;

    /// CCSDS 132.0-B-3 - 6.5.4 Virtual Channel Reception Function with SDLS
    fn process_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<&'b mut [u8], Self::Error> {
        ProcessSecurityFunction::process_security(self, transfer_frame, security_header_start, global_virtual_channel_identifier, None)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoSpaceDataLinkSecurityError {
    SpaceDataLinkSecurityNotSupported,
}

/// CCSDS 132.0-B-3 - 4 Protocol Specification without SDLS Option
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoSpaceDataLinkSecurity;

impl ApplySecurity for NoSpaceDataLinkSecurity {
    type Error = NoSpaceDataLinkSecurityError;

    /// CCSDS 132.0-B-3 - 4 Protocol Specification without SDLS Option
    fn apply_security<'b>(&mut self, _transfer_frame: &'b mut [u8], _security_header_start: usize, _transfer_frame_data_field_end: usize, _global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<&'b mut [u8], Self::Error> {
        Err(NoSpaceDataLinkSecurityError::SpaceDataLinkSecurityNotSupported)
    }
}

impl ProcessSecurity for NoSpaceDataLinkSecurity {
    type Error = NoSpaceDataLinkSecurityError;

    /// CCSDS 132.0-B-3 - 4 Protocol Specification without SDLS Option
    fn process_security<'b>(&mut self, _transfer_frame: &'b mut [u8], _security_header_start: usize, _global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<&'b mut [u8], Self::Error> {
        Err(NoSpaceDataLinkSecurityError::SpaceDataLinkSecurityNotSupported)
    }
}

/// CCSDS 132.0-B-3 - 4.2.2 Packet Processing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferFrameDataFieldRequest<'a> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub transfer_frame_data_field: &'a [u8],
    pub first_header_pointer: u16,
}

/// CCSDS 132.0-B-3 - 4.2.4 Virtual Channel Multiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexingFunctionOutput<'a> {
    TransferFrame(&'a [u8]),
    OnlyIdleDataTransferFrameDataField(TransferFrameDataFieldRequest<'a>),
}

/// CCSDS 132.0-B-3 - 4.3.3 Virtual Channel Reception Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferFrameDataFieldIndication<'a> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub transfer_frame_data_field: &'a [u8],
    pub first_header_pointer: u16,
    pub loss_flag: bool,
}
