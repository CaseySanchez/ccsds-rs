pub mod managed_parameters;
pub mod packet_processing_function;
pub mod bitstream_processing_function;
pub mod virtual_channel_generation_function;
pub mod virtual_channel_multiplexing_function;
pub mod master_channel_multiplexing_function;
pub mod all_frames_generation_function;
pub mod all_frames_reception_function;
pub mod master_channel_demultiplexing_function;
pub mod virtual_channel_demultiplexing_function;
pub mod virtual_channel_reception_function;
pub mod packet_extraction_function;
pub mod bitstream_extraction_function;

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

use crate::function::managed_parameters::ManagedParametersError;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::managed_parameters::TransferFrameLayout;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::linear_feedback_shift_register::LinearFeedbackShiftRegister;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VirtualChannelFrameCountCycleUseFlag;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;

/// CCSDS 732.0-B-5 - 3.2.2 Packet
pub trait PacketLengthField {
    /// CCSDS 732.0-B-5 - 3.2.2 Packet
    fn packet_header_length(&self, packet_version_number: u8, first_octet: u8) -> Option<usize>;

    /// CCSDS 732.0-B-5 - 3.2.2 Packet
    fn packet_length(&self, packet_version_number: u8, packet_header: &[u8]) -> Option<usize>;

    /// CCSDS 732.0-B-5 - 4.3.2 Packet Extraction Function
    fn idle_packet(&self, packet_version_number: u8, packet_header: &[u8]) -> bool;
}

/// CCSDS 732.0-B-5 - 4.2.2 Packet Processing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SpacePacketAndEncapsulationPacket;

impl PacketLengthField for SpacePacketAndEncapsulationPacket {
    /// CCSDS 732.0-B-5 - 3.2.2 Packet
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

    /// CCSDS 732.0-B-5 - 3.2.2 Packet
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

    /// CCSDS 732.0-B-5 - 4.3.2 Packet Extraction Function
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

/// CCSDS 732.0-B-5 - 6.4.4 Virtual Channel Generation Function with SDLS
pub trait ApplySecurity {
    type Error;

    /// CCSDS 732.0-B-5 - 6.4.4 Virtual Channel Generation Function with SDLS
    fn apply_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, transfer_frame_data_field_end: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<&'b mut [u8], Self::Error>;
}

/// CCSDS 732.0-B-5 - 6.5.5 Virtual Channel Reception Function with SDLS
pub trait ProcessSecurity {
    type Error;

    /// CCSDS 732.0-B-5 - 6.5.5 Virtual Channel Reception Function with SDLS
    fn process_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<&'b mut [u8], Self::Error>;
}

impl<'p, 'c, 's, 'k, 'm, Parameters, Cryptography> ApplySecurity for ApplySecurityFunction<'p, 'c, 's, 'k, 'm, Parameters, Cryptography>
where
    Parameters: SpaceDataLinkSecurityParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier, GlobalMultiplexerAccessPointIdentifier = Infallible>,
    Cryptography: CryptographicFunction<Parameters>,
{
    type Error = ApplySecurityFunctionError<Cryptography::Error>;

    /// CCSDS 732.0-B-5 - 6.4.4 Virtual Channel Generation Function with SDLS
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

    /// CCSDS 732.0-B-5 - 6.5.5 Virtual Channel Reception Function with SDLS
    fn process_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<&'b mut [u8], Self::Error> {
        ProcessSecurityFunction::process_security(self, transfer_frame, security_header_start, global_virtual_channel_identifier, None)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoSpaceDataLinkSecurityError {
    SpaceDataLinkSecurityNotSupported,
}

/// CCSDS 732.0-B-5 - 4 Protocol Specification without SDLS Option
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoSpaceDataLinkSecurity;

impl ApplySecurity for NoSpaceDataLinkSecurity {
    type Error = NoSpaceDataLinkSecurityError;

    /// CCSDS 732.0-B-5 - 4 Protocol Specification without SDLS Option
    fn apply_security<'b>(&mut self, _transfer_frame: &'b mut [u8], _security_header_start: usize, _transfer_frame_data_field_end: usize, _global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<&'b mut [u8], Self::Error> {
        Err(NoSpaceDataLinkSecurityError::SpaceDataLinkSecurityNotSupported)
    }
}

impl ProcessSecurity for NoSpaceDataLinkSecurity {
    type Error = NoSpaceDataLinkSecurityError;

    /// CCSDS 732.0-B-5 - 4 Protocol Specification without SDLS Option
    fn process_security<'b>(&mut self, _transfer_frame: &'b mut [u8], _security_header_start: usize, _global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<&'b mut [u8], Self::Error> {
        Err(NoSpaceDataLinkSecurityError::SpaceDataLinkSecurityNotSupported)
    }
}

/// CCSDS 732.0-B-5 - 4.1.4.1.5 Overview
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnlyIdleDataTransferFrameGeneration {
    master_channel_identifier: MasterChannelIdentifier,
    transfer_frame_layout: TransferFrameLayout,
    linear_feedback_shift_register: LinearFeedbackShiftRegister,
}

impl OnlyIdleDataTransferFrameGeneration {
    /// CCSDS 732.0-B-5 - 4.1.4.1.5 Overview
    pub fn new(physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel_identifier: MasterChannelIdentifier) -> Result<Self, ManagedParametersError> {
        match TransferFrameLayout::new(physical_channel, None) {
            Ok(transfer_frame_layout) => Ok(Self { master_channel_identifier, transfer_frame_layout, linear_feedback_shift_register: LinearFeedbackShiftRegister::new() }),
            Err(managed_parameters_error) => Err(managed_parameters_error),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.1.5 Overview
    pub fn transfer_frame_length(&self) -> usize {
        self.transfer_frame_layout.transfer_frame_length
    }

    /// CCSDS 732.0-B-5 - 4.1.4.1.5 Overview
    pub fn generate<'b>(&mut self, buffer: &'b mut [u8]) -> Result<&'b [u8], TransferFramePrimaryHeaderError> {
        if buffer.len() != self.transfer_frame_layout.transfer_frame_length {
            return Err(TransferFramePrimaryHeaderError::InvalidLength);
        }

        buffer.fill(0);

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + self.transfer_frame_layout.transfer_frame_primary_header_length;
        let transfer_frame_data_field_start = self.transfer_frame_layout.transfer_frame_data_field_start();
        let transfer_frame_data_field_end = self.transfer_frame_layout.transfer_frame_data_field_end();

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut buffer[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(transfer_frame_primary_header_error),
        };

        for set in [
            transfer_frame_primary_header.set_transfer_frame_version_number(self.master_channel_identifier.transfer_frame_version_number),
            transfer_frame_primary_header.set_spacecraft_identifier(self.master_channel_identifier.spacecraft_identifier),
            transfer_frame_primary_header.set_virtual_channel_identifier(VIRTUAL_CHANNEL_IDENTIFIER_ONLY_IDLE_DATA),
        ] {
            if let Err(transfer_frame_primary_header_error) = set {
                return Err(transfer_frame_primary_header_error);
            }
        }

        self.linear_feedback_shift_register.generate(&mut buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]);

        Ok(buffer)
    }
}

/// CCSDS 732.0-B-5 - 4.1.2.5.5 Virtual Channel Frame Count Cycle
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelFrameCount {
    pub virtual_channel_frame_count: u32,
    pub virtual_channel_frame_count_cycle: Option<u8>,
}

impl VirtualChannelFrameCount {
    /// CCSDS 732.0-B-5 - 4.1.2.5.3 Virtual Channel Frame Count Cycle Use Flag
    pub fn from_transfer_frame_primary_header(transfer_frame_primary_header: &TransferFramePrimaryHeader<'_>) -> Self {
        let virtual_channel_frame_count_cycle = match transfer_frame_primary_header.virtual_channel_frame_count_cycle_use_flag() {
            VirtualChannelFrameCountCycleUseFlag::Used => Some(transfer_frame_primary_header.virtual_channel_frame_count_cycle()),
            VirtualChannelFrameCountCycleUseFlag::NotUsed => None,
        };

        Self { virtual_channel_frame_count: transfer_frame_primary_header.virtual_channel_frame_count(), virtual_channel_frame_count_cycle }
    }

    /// CCSDS 732.0-B-5 - 4.3.5.3 Virtual Channel Demultiplexing Function
    pub fn follows(&self, previous: &VirtualChannelFrameCount) -> bool {
        match (self.virtual_channel_frame_count_cycle, previous.virtual_channel_frame_count_cycle) {
            (Some(virtual_channel_frame_count_cycle), Some(previous_virtual_channel_frame_count_cycle)) => {
                let extended_virtual_channel_frame_count = (u32::from(virtual_channel_frame_count_cycle) << 24) | self.virtual_channel_frame_count;
                let previous_extended_virtual_channel_frame_count = (u32::from(previous_virtual_channel_frame_count_cycle) << 24) | previous.virtual_channel_frame_count;

                extended_virtual_channel_frame_count == (previous_extended_virtual_channel_frame_count + 1) & 0x0FFF_FFFF
            },
            _ => self.virtual_channel_frame_count == (previous.virtual_channel_frame_count + 1) & 0x00FF_FFFF,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::OnlyIdleDataTransferFrameGeneration;
    use crate::function::VirtualChannelFrameCount;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
    use crate::service::test::master_channel_identifier;

    #[test]
    fn generates_only_idle_data_transfer_frames() {
        let mut only_idle_data_transfer_frame_generation = match OnlyIdleDataTransferFrameGeneration::new(&physical_channel(14), master_channel_identifier(1)) {
            Ok(only_idle_data_transfer_frame_generation) => only_idle_data_transfer_frame_generation,
            Err(managed_parameters_error) => panic!("invalid only idle data transfer frame generation: {:?}", managed_parameters_error),
        };

        let mut buffer = [0xAAu8; 14];

        assert_eq!(only_idle_data_transfer_frame_generation.transfer_frame_length(), 14);
        assert_eq!(only_idle_data_transfer_frame_generation.generate(&mut buffer), Ok(&[0x40, 0x7F, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x6D, 0xB6, 0x00, 0x00][..]));
        assert_eq!(only_idle_data_transfer_frame_generation.generate(&mut buffer), Ok(&[0x40, 0x7F, 0x00, 0x00, 0x00, 0x00, 0xD8, 0x61, 0x45, 0x1F, 0x11, 0xF1, 0x00, 0x00][..]));
        assert_eq!(only_idle_data_transfer_frame_generation.generate(&mut buffer[..13]), Err(TransferFramePrimaryHeaderError::InvalidLength));
    }

    #[test]
    fn detects_virtual_channel_frame_count_gaps() {
        let count = |virtual_channel_frame_count: u32, virtual_channel_frame_count_cycle: Option<u8>| VirtualChannelFrameCount { virtual_channel_frame_count, virtual_channel_frame_count_cycle };

        assert!(count(1, None).follows(&count(0, None)));
        assert!(!count(2, None).follows(&count(0, None)));
        assert!(count(0, None).follows(&count(0xFF_FFFF, None)));
        assert!(count(0, Some(1)).follows(&count(0xFF_FFFF, Some(0))));
        assert!(!count(0, Some(0)).follows(&count(0xFF_FFFF, Some(0))));
        assert!(count(0, Some(0)).follows(&count(0xFF_FFFF, Some(0xF))));
        assert!(count(0, Some(3)).follows(&count(0xFF_FFFF, None)));
        assert!(!count(1, Some(3)).follows(&count(0xFF_FFFF, None)));
    }
}
