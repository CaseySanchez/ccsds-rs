pub mod managed_parameters;
pub mod all_frames_generation_function;
pub mod virtual_channel_generation_function;
pub mod multiplexer_access_point_packet_processing_function;
pub mod multiplexer_access_point_generation_function;
pub mod virtual_channel_packet_processing_function;
pub mod virtual_channel_multiplexing_function;
pub mod master_channel_multiplexing_function;
pub mod all_frames_reception_function;
pub mod master_channel_demultiplexing_function;
pub mod virtual_channel_demultiplexing_function;
pub mod virtual_channel_reception_function;
pub mod multiplexer_access_point_demultiplexing_function;
pub mod multiplexer_access_point_packet_extraction_function;
pub mod multiplexer_access_point_reception_function;
pub mod virtual_channel_packet_extraction_function;
pub mod receiving_end;

use ccsds_sdls_rs::function::CryptographicFunction;
use ccsds_sdls_rs::function::apply_security_function::ApplySecurityFunctionError;
use ccsds_sdls_rs::function::apply_security_function::apply_security_function::ApplySecurityFunction;
use ccsds_sdls_rs::function::process_security_function::ProcessSecurityFunctionError;
use ccsds_sdls_rs::function::process_security_function::process_security_function::ProcessSecurityFunction;
use ccsds_sdls_rs::service::security_association_management_service::SpaceDataLinkSecurityParameters;

use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommand;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
use crate::function::managed_parameters::Blocking;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::TcSpaceDataLinkProtocolParameters;
use crate::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;

/// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
pub trait FrameOperationProcedure<Parameters: TcSpaceDataLinkProtocolParameters> {
    type Error;

    /// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
    fn frame_operation_procedure(&mut self, tc_transfer_frame: &TcTransferFrame<'_>, service_data_unit_identifier: Option<&Parameters::ServiceDataUnitIdentifier>) -> Result<Option<u8>, Self::Error>;

    /// CCSDS 232.0-B-4 - 3.9.3.2 Directive.request
    fn directive(&mut self, directive_request: &DirectiveRequest<Parameters>) -> Result<Option<ControlCommand>, Self::Error>;
}

/// CCSDS 232.0-B-4 - 4.4.5 Virtual Channel Reception Function
pub trait FrameAcceptanceAndReportingMechanism {
    type Error;

    /// CCSDS 232.0-B-4 - 4.4.5.3 Frame Acceptance and Reporting Mechanism
    fn frame_acceptance_and_reporting_mechanism(&mut self, tc_transfer_frame: &TcTransferFrame<'_>) -> Result<bool, Self::Error>;
}

/// CCSDS 232.0-B-4 - 3.2.2 Packet
pub trait PacketLengthField {
    /// CCSDS 232.0-B-4 - 4.4.1.4 Packet Version Number
    fn packet_version_number(&self, packet: &[u8]) -> Option<u8>;

    /// CCSDS 232.0-B-4 - 3.2.2.3 Packet Length Field
    fn packet_length(&self, packet_version_number: u8, packet: &[u8]) -> Option<usize>;
}

/// CCSDS 232.0-B-4 - 6.4.2.4 SDLS ApplySecurity Function
pub trait ApplySecurity {
    type Error;

    /// CCSDS 232.0-B-4 - 6.4.2.4 SDLS ApplySecurity Function
    fn apply_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, transfer_frame_data_field_end: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error>;
}

/// CCSDS 232.0-B-4 - 6.5.2 Order of Processing Between TC, COP-1, and SDLS Protocols
pub trait ProcessSecurity {
    type Error;

    /// CCSDS 232.0-B-4 - 6.5.2 Order of Processing Between TC, COP-1, and SDLS Protocols
    fn process_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error>;
}

impl<'p, 'c, 's, Parameters, Cryptography> ApplySecurity for ApplySecurityFunction<'p, 'c, 's, Parameters, Cryptography>
where
    Parameters: SpaceDataLinkSecurityParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier, GlobalMultiplexerAccessPointIdentifier = GlobalMultiplexerAccessPointIdentifier>,
    Cryptography: CryptographicFunction<Parameters>,
{
    type Error = ApplySecurityFunctionError<Cryptography::Error>;

    /// CCSDS 232.0-B-4 - 6.4.2.4 SDLS ApplySecurity Function
    fn apply_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, transfer_frame_data_field_end: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error> {
        ApplySecurityFunction::apply_security(self, transfer_frame, security_header_start, transfer_frame_data_field_end, global_virtual_channel_identifier, global_multiplexer_access_point_identifier)
    }
}

impl<'p, 'c, 's, Parameters, Cryptography> ProcessSecurity for ProcessSecurityFunction<'p, 'c, 's, Parameters, Cryptography>
where
    Parameters: SpaceDataLinkSecurityParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier, GlobalMultiplexerAccessPointIdentifier = GlobalMultiplexerAccessPointIdentifier>,
    Cryptography: CryptographicFunction<Parameters>,
{
    type Error = ProcessSecurityFunctionError<Cryptography::Error>;

    /// CCSDS 232.0-B-4 - 6.5.2 Order of Processing Between TC, COP-1, and SDLS Protocols
    fn process_security<'b>(&mut self, transfer_frame: &'b mut [u8], security_header_start: usize, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error> {
        ProcessSecurityFunction::process_security(self, transfer_frame, security_header_start, global_virtual_channel_identifier, global_multiplexer_access_point_identifier)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoSpaceDataLinkSecurityError {
    SpaceDataLinkSecurityNotSupported,
}

/// CCSDS 232.0-B-4 - 4 Protocol Specification without SDLS Option
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoSpaceDataLinkSecurity;

impl ApplySecurity for NoSpaceDataLinkSecurity {
    type Error = NoSpaceDataLinkSecurityError;

    /// CCSDS 232.0-B-4 - 4 Protocol Specification without SDLS Option
    fn apply_security<'b>(&mut self, _transfer_frame: &'b mut [u8], _security_header_start: usize, _transfer_frame_data_field_end: usize, _global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, _global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error> {
        Err(NoSpaceDataLinkSecurityError::SpaceDataLinkSecurityNotSupported)
    }
}

impl ProcessSecurity for NoSpaceDataLinkSecurity {
    type Error = NoSpaceDataLinkSecurityError;

    /// CCSDS 232.0-B-4 - 4 Protocol Specification without SDLS Option
    fn process_security<'b>(&mut self, _transfer_frame: &'b mut [u8], _security_header_start: usize, _global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, _global_multiplexer_access_point_identifier: Option<&GlobalMultiplexerAccessPointIdentifier>) -> Result<&'b mut [u8], Self::Error> {
        Err(NoSpaceDataLinkSecurityError::SpaceDataLinkSecurityNotSupported)
    }
}

/// CCSDS 232.0-B-4 - 4.3.8 All Frames Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelCodingRequest<'a> {
    pub data_unit: &'a [u8],
    pub repetitions: Option<u32>,
}

/// CCSDS 232.0-B-4 - 4.3.2 MAP Generation Function
pub(crate) struct Segments<'a> {
    service_data_unit: &'a [u8],
    maximum_length: usize,
    offset: usize,
    complete: bool,
}

impl<'a> Segments<'a> {
    /// CCSDS 232.0-B-4 - 4.3.2 MAP Generation Function
    pub(crate) fn new(service_data_unit: &'a [u8], maximum_length: usize) -> Self {
        Self { service_data_unit, maximum_length, offset: 0, complete: false }
    }
}

impl<'a> Iterator for Segments<'a> {
    type Item = (SequenceFlags, &'a [u8]);

    /// CCSDS 232.0-B-4 - 4.3.2 MAP Generation Function
    fn next(&mut self) -> Option<Self::Item> {
        if self.complete {
            return None;
        }

        if self.service_data_unit.len() <= self.maximum_length {
            self.complete = true;

            return Some((SequenceFlags::NoSegmentation, self.service_data_unit));
        }

        if self.maximum_length == 0 {
            self.complete = true;

            return None;
        }

        let portion_start = self.offset;
        let portion_end = (portion_start + self.maximum_length).min(self.service_data_unit.len());

        let sequence_flags = if portion_start == 0 {
            SequenceFlags::FirstPortion
        } else if portion_end == self.service_data_unit.len() {
            SequenceFlags::LastPortion
        } else {
            SequenceFlags::ContinuingPortion
        };

        self.offset = portion_end;
        self.complete = portion_end == self.service_data_unit.len();

        Some((sequence_flags, &self.service_data_unit[portion_start..portion_end]))
    }
}

/// CCSDS 232.0-B-4 - 4.4.2 MAP Reception Function
pub struct ReassemblyBuffer<'b> {
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    buffer: &'b mut [u8],
    length: usize,
    in_progress: bool,
}

impl<'b> ReassemblyBuffer<'b> {
    /// CCSDS 232.0-B-4 - 4.4.2 MAP Reception Function
    pub fn new(global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier, buffer: &'b mut [u8]) -> Self {
        Self { global_multiplexer_access_point_identifier, buffer, length: 0, in_progress: false }
    }

    /// CCSDS 232.0-B-4 - 4.4.2.3 MAP Reception Function
    pub(crate) fn in_progress(&self) -> bool {
        self.in_progress
    }

    /// CCSDS 232.0-B-4 - 4.4.2.3 MAP Reception Function
    pub(crate) fn reassembled(&self) -> &[u8] {
        let reassembled_start = 0usize;
        let reassembled_end = self.length;

        &self.buffer[reassembled_start..reassembled_end]
    }

    /// CCSDS 232.0-B-4 - 4.4.2.3 MAP Reception Function
    pub(crate) fn reset(&mut self) {
        self.length = 0;
        self.in_progress = false;
    }

    /// CCSDS 232.0-B-4 - 4.4.2.3 MAP Reception Function
    pub(crate) fn append(&mut self, portion: &[u8], maximum_length: usize) -> bool {
        let portion_start = self.length;
        let portion_end = portion_start + portion.len();

        if portion_end > self.buffer.len() || portion_end > maximum_length {
            self.reset();

            return false;
        }

        self.buffer[portion_start..portion_end].copy_from_slice(portion);
        self.length = portion_end;
        self.in_progress = true;

        true
    }
}

/// CCSDS 232.0-B-4 - 4.4.4 VC Packet Extraction Function
pub(crate) struct Packets<'a, 'l, Length> {
    user_data: &'a [u8],
    blocking: Blocking,
    packet_length_field: &'l Length,
    offset: usize,
}

impl<'a, 'l, Length> Packets<'a, 'l, Length> {
    /// CCSDS 232.0-B-4 - 4.4.4 VC Packet Extraction Function
    pub(crate) fn new(user_data: &'a [u8], blocking: Blocking, packet_length_field: &'l Length) -> Self {
        Self { user_data, blocking, packet_length_field, offset: 0 }
    }
}

impl<'a, 'l, Length: PacketLengthField> Iterator for Packets<'a, 'l, Length> {
    type Item = (&'a [u8], bool);

    /// CCSDS 232.0-B-4 - 4.4.4.3 VC Packet Extraction Function
    fn next(&mut self) -> Option<Self::Item> {
        let remainder_start = self.offset;
        let remainder_end = self.user_data.len();

        if remainder_start >= remainder_end {
            return None;
        }

        let remainder = &self.user_data[remainder_start..remainder_end];

        if self.blocking == Blocking::Prohibited {
            self.offset = remainder_end;

            return Some((remainder, true));
        }

        let packet_length = self.packet_length_field.packet_version_number(remainder).and_then(|packet_version_number| self.packet_length_field.packet_length(packet_version_number, remainder));

        match packet_length {
            Some(packet_length) if packet_length > 0 && packet_length <= remainder.len() => {
                let packet_start = remainder_start;
                let packet_end = packet_start + packet_length;

                self.offset = packet_end;

                Some((&self.user_data[packet_start..packet_end], true))
            },
            _ => {
                self.offset = remainder_end;

                Some((remainder, false))
            },
        }
    }
}

#[cfg(test)]
pub(crate) mod test {
    use core::convert::Infallible;
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;

    use ccsds_io_rs::async_sender::AsyncSender;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::function::ApplySecurity;
    use crate::function::ChannelCodingRequest;
    use crate::function::FrameAcceptanceAndReportingMechanism;
    use crate::function::FrameOperationProcedure;
    use crate::function::PacketLengthField;
    use crate::function::Packets;
    use crate::function::ProcessSecurity;
    use crate::function::ReassemblyBuffer;
    use crate::function::Segments;
    use crate::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
    use crate::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
    use crate::function::all_frames_reception_function::all_frames_reception_function::DelimitedTransferFrames;
    use crate::function::managed_parameters::Blocking;
    use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
    use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
    use crate::function::managed_parameters::PresenceOfSegmentHeader;
    use crate::function::managed_parameters::SpaceDataLinkSecurityManagedParameters;
    use crate::function::managed_parameters::VirtualChannelDataFieldContent;
    use crate::function::managed_parameters::VirtualChannelManagedParameters;
    use crate::function::managed_parameters::test::PACKET_TRANSFER;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::multiplexer_access_point_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::managed_parameters::test::virtual_channel;
    use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
    use crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction;
    use crate::function::multiplexer_access_point_demultiplexing_function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunction;
    use crate::function::multiplexer_access_point_generation_function::multiplexer_access_point_generation_function::multiplexer_access_point_generation_function_async;
    use crate::function::multiplexer_access_point_generation_function::multiplexer_access_point_generation_function::multiplexer_access_point_generation_function_sync;
    use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction;
    use crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function_async;
    use crate::function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function::multiplexer_access_point_packet_processing_function_sync;
    use crate::function::multiplexer_access_point_reception_function::multiplexer_access_point_reception_function::MultiplexerAccessPointReceptionFunction;
    use crate::function::receiving_end::receiving_end::ReceivingEnd;
    use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
    use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
    use crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
    use crate::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function_async;
    use crate::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function_sync;
    use crate::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
    use crate::function::managed_parameters::MasterChannelManagedParameters;
    use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
    use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommand;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
    use crate::service::GlobalMultiplexerAccessPointIdentifier;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::MasterChannelIdentifier;
    use crate::service::PacketQualityIndicator;
    use crate::service::ServiceType;
    use crate::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;
    use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_indication::MultiplexerAccessPointAccessIndication;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_indication::MultiplexerAccessPointPacketIndication;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
    use crate::service_data_unit::multiplexer_access_point_service_data_unit::multiplexer_access_point_service_data_unit::MultiplexerAccessPointServiceDataUnit;
    use crate::service_data_unit::packet::packet::Packet;
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

    const PACKET_PRIMARY_HEADER_LENGTH: usize = 6;
    const TOY_SECURITY_HEADER: [u8; 2] = [0x00, 0x01];
    const TOY_KEY: u8 = 0x5A;
    const LOOPBACK_LENGTH: usize = 4096;
    const RECORD_DATA_LENGTH: usize = 128;
    const RECORD_COUNT: usize = 16;
    const REASSEMBLY_BUFFER_LENGTH: usize = 64;
    const SPACE_DATA_LINK_SECURITY: SpaceDataLinkSecurityManagedParameters = SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: TOY_SECURITY_HEADER.len(), length_of_space_data_link_security_trailer: None };

    pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        let mut context = Context::from_waker(Waker::noop());

        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
                return output;
            }
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.3.5 Packet Data Length
    pub(crate) struct SpacePacketLengthField;

    impl PacketLengthField for SpacePacketLengthField {
        fn packet_version_number(&self, packet: &[u8]) -> Option<u8> {
            packet.first().map(|octet| octet >> 5)
        }

        fn packet_length(&self, _packet_version_number: u8, packet: &[u8]) -> Option<usize> {
            match (packet.get(4), packet.get(5)) {
                (Some(high), Some(low)) => Some(usize::from(u16::from_be_bytes([*high, *low])) + PACKET_PRIMARY_HEADER_LENGTH + 1),
                _ => None,
            }
        }
    }

    pub(crate) fn space_packet<const LENGTH: usize>(fill: u8) -> [u8; LENGTH] {
        versioned_space_packet::<LENGTH>(0, fill)
    }

    pub(crate) fn versioned_space_packet<const LENGTH: usize>(packet_version_number: u8, fill: u8) -> [u8; LENGTH] {
        let mut packet = [fill; LENGTH];
        let packet_data_length = (LENGTH - PACKET_PRIMARY_HEADER_LENGTH - 1) as u16;
        let packet_data_length_start = 4usize;
        let packet_data_length_end = PACKET_PRIMARY_HEADER_LENGTH;
        let packet_identification_start = 0usize;
        let packet_identification_end = packet_data_length_start;

        packet[packet_identification_start..packet_identification_end].copy_from_slice(&[(packet_version_number << 5) | 0x08, 0x01, 0xC0, 0x00]);
        packet[packet_data_length_start..packet_data_length_end].copy_from_slice(&packet_data_length.to_be_bytes());
        packet
    }

    #[derive(Debug, Default)]
    pub(crate) struct ToyFrameOperationProcedure {
        pub(crate) frame_sequence_number: u8,
    }

    impl FrameOperationProcedure<TestParameters> for ToyFrameOperationProcedure {
        type Error = Infallible;

        fn frame_operation_procedure(&mut self, tc_transfer_frame: &TcTransferFrame<'_>, _service_data_unit_identifier: Option<&u32>) -> Result<Option<u8>, Self::Error> {
            match tc_transfer_frame.transfer_frame_primary_header.transfer_frame_type() {
                Err(_) => panic!("reserved transfer frame type"),
                Ok(TransferFrameType::TypeAD) => {
                    let frame_sequence_number = self.frame_sequence_number;

                    self.frame_sequence_number = self.frame_sequence_number.wrapping_add(1);

                    Ok(Some(frame_sequence_number))
                },
                Ok(TransferFrameType::TypeBD | TransferFrameType::TypeBC) => Ok(Some(0)),
            }
        }

        fn directive(&mut self, _directive_request: &DirectiveRequest<TestParameters>) -> Result<Option<ControlCommand>, Self::Error> {
            Ok(Some(ControlCommand::Unlock))
        }
    }

    #[derive(Debug, Default)]
    pub(crate) struct ToyFrameAcceptanceAndReportingMechanism {
        pub(crate) frame_sequence_numbers: [u8; RECORD_COUNT],
        pub(crate) count: usize,
        pub(crate) control_commands: usize,
        pub(crate) reject: bool,
    }

    impl FrameAcceptanceAndReportingMechanism for ToyFrameAcceptanceAndReportingMechanism {
        type Error = Infallible;

        fn frame_acceptance_and_reporting_mechanism(&mut self, tc_transfer_frame: &TcTransferFrame<'_>) -> Result<bool, Self::Error> {
            match tc_transfer_frame.transfer_frame_primary_header.transfer_frame_type() {
                Err(_) => panic!("reserved transfer frame type"),
                Ok(TransferFrameType::TypeAD) => {
                    self.frame_sequence_numbers[self.count] = tc_transfer_frame.transfer_frame_primary_header.frame_sequence_number();
                    self.count += 1;
                },
                Ok(TransferFrameType::TypeBC) => self.control_commands += 1,
                Ok(TransferFrameType::TypeBD) => {},
            }

            Ok(!self.reject)
        }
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

    pub(crate) struct Loopback {
        pub(crate) buffer: [u8; LOOPBACK_LENGTH],
        pub(crate) length: usize,
        pub(crate) repetitions: [Option<u32>; RECORD_COUNT],
        pub(crate) count: usize,
    }

    impl Loopback {
        pub(crate) fn new() -> Self {
            Self { buffer: [0; LOOPBACK_LENGTH], length: 0, repetitions: [None; RECORD_COUNT], count: 0 }
        }

        fn store(&mut self, channel_coding_request: &ChannelCodingRequest<'_>) {
            let data_unit_start = self.length;
            let data_unit_end = data_unit_start + channel_coding_request.data_unit.len();

            self.buffer[data_unit_start..data_unit_end].copy_from_slice(channel_coding_request.data_unit);
            self.length = data_unit_end;
            self.repetitions[self.count] = channel_coding_request.repetitions;
            self.count += 1;
        }
    }

    impl<'a> SyncSender<ChannelCodingRequest<'a>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, channel_coding_request: &ChannelCodingRequest<'a>) -> Result<(), Self::Error> {
            self.store(channel_coding_request);

            Ok(())
        }
    }

    impl<'a> AsyncSender<ChannelCodingRequest<'a>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, channel_coding_request: &ChannelCodingRequest<'a>) -> impl Future<Output = Result<(), Self::Error>> {
            self.store(channel_coding_request);

            async { Ok(()) }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum Indication {
        MultiplexerAccessPointPacket,
        VirtualChannelPacket,
        MultiplexerAccessPointAccess,
        VirtualChannelAccess,
        VirtualChannelFrame,
        MasterChannelFrame,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) struct Record {
        pub(crate) indication: Indication,
        pub(crate) virtual_channel_identifier: Option<u8>,
        pub(crate) multiplexer_access_point_identifier: Option<u8>,
        pub(crate) service_type: Option<ServiceType>,
        pub(crate) packet_quality_indicator: Option<PacketQualityIndicator>,
        pub(crate) data: [u8; RECORD_DATA_LENGTH],
        pub(crate) length: usize,
    }

    impl Record {
        pub(crate) fn data(&self) -> &[u8] {
            let data_start = 0usize;
            let data_end = self.length;

            &self.data[data_start..data_end]
        }
    }

    pub(crate) struct Recorder {
        pub(crate) records: [Option<Record>; RECORD_COUNT],
        pub(crate) count: usize,
    }

    impl Recorder {
        pub(crate) fn new() -> Self {
            Self { records: [None; RECORD_COUNT], count: 0 }
        }

        fn record(&mut self, indication: Indication, virtual_channel_identifier: Option<u8>, multiplexer_access_point_identifier: Option<u8>, service_type: Option<ServiceType>, packet_quality_indicator: Option<PacketQualityIndicator>, data: &[u8]) {
            let mut record = Record { indication, virtual_channel_identifier, multiplexer_access_point_identifier, service_type, packet_quality_indicator, data: [0; RECORD_DATA_LENGTH], length: data.len() };
            let data_start = 0usize;
            let data_end = data.len();

            record.data[data_start..data_end].copy_from_slice(data);
            self.records[self.count] = Some(record);
            self.count += 1;
        }

        pub(crate) fn find(&self, indication: Indication) -> impl Iterator<Item = &Record> {
            self.records.iter().flatten().filter(move |record| record.indication == indication)
        }
    }

    macro_rules! recorder_senders {
        ($indication:ty, $record:expr) => {
            impl<'a> SyncSender<$indication> for Recorder {
                type Error = Infallible;

                fn send(&mut self, indication: &$indication) -> Result<(), Self::Error> {
                    let record: fn(&mut Recorder, &$indication) = $record;

                    record(self, indication);

                    Ok(())
                }
            }

            impl<'a> AsyncSender<$indication> for Recorder {
                type Error = Infallible;

                fn send(&mut self, indication: &$indication) -> impl Future<Output = Result<(), Self::Error>> {
                    let record: fn(&mut Recorder, &$indication) = $record;

                    record(self, indication);

                    async { Ok(()) }
                }
            }
        };
    }

    recorder_senders!(MultiplexerAccessPointPacketIndication<'a>, |recorder, indication| recorder.record(Indication::MultiplexerAccessPointPacket, Some(indication.global_virtual_channel_identifier.virtual_channel_identifier), Some(indication.multiplexer_access_point_identifier), indication.service_type, indication.packet_quality_indicator, indication.packet.buffer));
    recorder_senders!(VirtualChannelPacketIndication<'a>, |recorder, indication| recorder.record(Indication::VirtualChannelPacket, Some(indication.global_virtual_channel_identifier.virtual_channel_identifier), None, indication.service_type, indication.packet_quality_indicator, indication.packet.buffer));
    recorder_senders!(MultiplexerAccessPointAccessIndication<'a>, |recorder, indication| recorder.record(Indication::MultiplexerAccessPointAccess, Some(indication.global_virtual_channel_identifier.virtual_channel_identifier), Some(indication.multiplexer_access_point_identifier), indication.service_type, None, indication.multiplexer_access_point_service_data_unit.buffer));
    recorder_senders!(VirtualChannelAccessIndication<'a>, |recorder, indication| recorder.record(Indication::VirtualChannelAccess, Some(indication.global_virtual_channel_identifier.virtual_channel_identifier), None, indication.service_type, None, indication.virtual_channel_access_service_data_unit.buffer));
    recorder_senders!(VirtualChannelFrameIndication<'a>, |recorder, indication| recorder.record(Indication::VirtualChannelFrame, Some(indication.global_virtual_channel_identifier.virtual_channel_identifier), None, None, None, indication.frame.buffer));
    recorder_senders!(MasterChannelFrameIndication<'a>, |recorder, indication| recorder.record(Indication::MasterChannelFrame, None, None, None, None, indication.frame.buffer));

    macro_rules! failing_senders {
        ($($indication:ty),*) => {
            $(
                impl<'a> SyncSender<$indication> for FailingUser {
                    type Error = ();

                    fn send(&mut self, _indication: &$indication) -> Result<(), Self::Error> {
                        Err(())
                    }
                }

                impl<'a> AsyncSender<$indication> for FailingUser {
                    type Error = ();

                    fn send(&mut self, _indication: &$indication) -> impl Future<Output = Result<(), Self::Error>> {
                        async { Err(()) }
                    }
                }
            )*
        };
    }

    pub(crate) struct FailingUser;

    failing_senders!(MultiplexerAccessPointPacketIndication<'a>, VirtualChannelPacketIndication<'a>, MultiplexerAccessPointAccessIndication<'a>, VirtualChannelAccessIndication<'a>, VirtualChannelFrameIndication<'a>, MasterChannelFrameIndication<'a>);

    pub(crate) fn transfer_frames(loopback: &mut Loopback) -> DelimitedTransferFrames<'_> {
        let all_frames_reception = match AllFramesReceptionFunction::new(physical_channel(true)) {
            Ok(all_frames_reception) => all_frames_reception,
            Err(all_frames_reception_function_error) => panic!("{:?}", all_frames_reception_function_error),
        };

        let received_start = 0usize;
        let received_end = loopback.length;

        all_frames_reception.frame_delimiting_and_fill_removal_procedure(&mut loopback.buffer[received_start..received_end])
    }

    pub(crate) fn segment_header(transfer_frame: &[u8]) -> Option<(SequenceFlags, u8)> {
        let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(tc_transfer_frame_error) => panic!("{:?}", tc_transfer_frame_error),
        };

        match tc_transfer_frame.transfer_frame_data_field.frame_data_unit(true) {
            Ok(frame_data_unit) => frame_data_unit.segment_header.map(|segment_header| (segment_header.sequence_flags(), segment_header.multiplexer_access_point_identifier())),
            Err(transfer_frame_data_field_error) => panic!("{:?}", transfer_frame_data_field_error),
        }
    }

    pub(crate) fn global_multiplexer_access_point_identifier(virtual_channel_identifier: u8, multiplexer_access_point_identifier: u8) -> GlobalMultiplexerAccessPointIdentifier {
        GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier), multiplexer_access_point_identifier }
    }

    pub(crate) fn virtual_channels() -> [VirtualChannelManagedParameters<'static>; 4] {
        [
            virtual_channel(1, PresenceOfSegmentHeader::Present { valid_multiplexer_access_point_identifiers: &VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS }),
            virtual_channel(2, PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::Packets { blocking: Blocking::Permitted, packet_transfer: PACKET_TRANSFER }, space_data_link_security: None }),
            virtual_channel(3, PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit, space_data_link_security: Some(SPACE_DATA_LINK_SECURITY) }),
            virtual_channel(4, PresenceOfSegmentHeader::Absent { data_field_content: VirtualChannelDataFieldContent::VirtualChannelAccessServiceDataUnit, space_data_link_security: None }),
        ]
    }

    pub(crate) fn multiplexer_access_point_channels() -> [MultiplexerAccessPointChannelManagedParameters<'static>; 2] {
        [
            multiplexer_access_point_channel(VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS[0], MultiplexerAccessPointDataFieldContent::Packets { blocking: Blocking::Permitted, packet_transfer: PACKET_TRANSFER }, 32, None),
            multiplexer_access_point_channel(VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS[1], MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 16, Some(SPACE_DATA_LINK_SECURITY)),
        ]
    }

    pub(crate) fn virtual_channel_frame(virtual_channel_identifier: u8) -> [u8; 12] {
        let mut transfer_frame = [0xC3u8; 12];
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let frame_length = (transfer_frame.len() - 1) as u16;

        transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end].fill(0);

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => panic!("{:?}", transfer_frame_primary_header_error),
        };

        transfer_frame_primary_header.set_transfer_frame_type(TransferFrameType::TypeBD);
        assert_eq!(transfer_frame_primary_header.set_spacecraft_identifier(SPACECRAFT_IDENTIFIER), Ok(()));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_identifier(virtual_channel_identifier), Ok(()));
        assert_eq!(transfer_frame_primary_header.set_frame_length(frame_length), Ok(()));
        transfer_frame
    }

    pub(crate) fn virtual_channel_generation<'c, 'b>(master_channels: &'c [MasterChannelManagedParameters<'c>], virtual_channels: &'c [VirtualChannelManagedParameters<'c>], multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>], transfer_frame_buffer: &'b mut [u8]) -> VirtualChannelGenerationFunction<'c, 'b, TestParameters, ToyFrameOperationProcedure, ToySecurity> {
        let all_frames_generation = match AllFramesGenerationFunction::new::<Infallible>(physical_channel(true)) {
            Ok(all_frames_generation) => all_frames_generation,
            Err(all_frames_generation_function_error) => panic!("{:?}", all_frames_generation_function_error),
        };

        match VirtualChannelGenerationFunction::new::<Infallible>(all_frames_generation, master_channels, virtual_channels, multiplexer_access_point_channels, ToyFrameOperationProcedure::default(), ToySecurity, transfer_frame_buffer) {
            Ok(virtual_channel_generation) => virtual_channel_generation,
            Err(virtual_channel_generation_function_error) => panic!("{:?}", virtual_channel_generation_function_error),
        }
    }

    pub(crate) fn virtual_channel_reception<'c>(virtual_channels: &'c [VirtualChannelManagedParameters<'c>], multiplexer_access_point_channels: &'c [MultiplexerAccessPointChannelManagedParameters<'c>]) -> VirtualChannelReceptionFunction<'c, ToyFrameAcceptanceAndReportingMechanism, ToySecurity> {
        match VirtualChannelReceptionFunction::new(physical_channel(true), virtual_channels, multiplexer_access_point_channels, ToyFrameAcceptanceAndReportingMechanism::default(), ToySecurity) {
            Ok(virtual_channel_reception) => virtual_channel_reception,
            Err(virtual_channel_reception_function_error) => panic!("{:?}", virtual_channel_reception_function_error),
        }
    }

    #[test]
    fn segments_service_data_units() {
        let service_data_unit = [1u8, 2, 3, 4, 5];
        let first_end = 2usize;
        let continuing_end = 4usize;
        let last_end = service_data_unit.len();
        let first_start = 0usize;
        let continuing_start = first_end;
        let last_start = continuing_end;
        let mut segments = Segments::new(&service_data_unit, 2);

        assert_eq!(segments.next(), Some((SequenceFlags::FirstPortion, &service_data_unit[first_start..first_end])));
        assert_eq!(segments.next(), Some((SequenceFlags::ContinuingPortion, &service_data_unit[continuing_start..continuing_end])));
        assert_eq!(segments.next(), Some((SequenceFlags::LastPortion, &service_data_unit[last_start..last_end])));
        assert_eq!(segments.next(), None);

        let mut unsegmented = Segments::new(&service_data_unit, 5);

        assert_eq!(unsegmented.next(), Some((SequenceFlags::NoSegmentation, &service_data_unit[first_start..last_end])));
        assert_eq!(unsegmented.next(), None);
        assert_eq!(Segments::new(&service_data_unit, 0).next(), None);
    }

    #[test]
    fn reassembles_portions() {
        let mut buffer = [0u8; 4];
        let mut reassembly_buffer = ReassemblyBuffer::new(global_multiplexer_access_point_identifier(1, 5), &mut buffer);

        assert!(!reassembly_buffer.in_progress());
        assert!(reassembly_buffer.append(&[1, 2], 4));
        assert!(reassembly_buffer.in_progress());
        assert!(reassembly_buffer.append(&[3], 4));
        assert_eq!(reassembly_buffer.reassembled(), &[1, 2, 3]);
        assert!(!reassembly_buffer.append(&[4, 5], 4));
        assert!(!reassembly_buffer.in_progress());
        assert_eq!(reassembly_buffer.reassembled(), &[] as &[u8]);
        assert!(reassembly_buffer.append(&[1, 2, 3], 4));
        assert!(!reassembly_buffer.append(&[4], 3));
    }

    #[test]
    fn delimits_packets() {
        let first = space_packet::<8>(0x11);
        let second = space_packet::<7>(0x22);
        let mut user_data = [0u8; 18];
        let first_start = 0usize;
        let first_end = first.len();
        let second_start = first_end;
        let second_end = second_start + second.len();
        let partial_start = second_end;
        let partial_end = user_data.len();

        user_data[first_start..first_end].copy_from_slice(&first);
        user_data[second_start..second_end].copy_from_slice(&second);

        let mut packets = Packets::new(&user_data, Blocking::Permitted, &SpacePacketLengthField);

        assert_eq!(packets.next(), Some((&first[first_start..first_end], true)));
        assert_eq!(packets.next(), Some((second.as_slice(), true)));
        assert_eq!(packets.next(), Some((&user_data[partial_start..partial_end], false)));
        assert_eq!(packets.next(), None);

        let mut prohibited = Packets::new(&user_data, Blocking::Prohibited, &SpacePacketLengthField);

        assert_eq!(prohibited.next(), Some((&user_data[first_start..partial_end], true)));
        assert_eq!(prohibited.next(), None);
    }

    fn assert_loopback(asynchronous: bool) {
        let physical_channel = physical_channel(true);
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let virtual_channel_frame_service_access_points = [global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4)];
        let mut transfer_frame_buffer = [0u8; 1024];
        let mut multiplexing_buffer = [0u8; 1024];
        let mut loopback = Loopback::new();

        let all_frames_generation = match AllFramesGenerationFunction::new::<Infallible>(physical_channel) {
            Ok(all_frames_generation) => all_frames_generation,
            Err(all_frames_generation_function_error) => panic!("{:?}", all_frames_generation_function_error),
        };

        let mut virtual_channel_generation = match VirtualChannelGenerationFunction::new::<Infallible>(all_frames_generation, &master_channels, &virtual_channels, &multiplexer_access_point_channels, ToyFrameOperationProcedure::default(), ToySecurity, &mut transfer_frame_buffer) {
            Ok(virtual_channel_generation) => virtual_channel_generation,
            Err(virtual_channel_generation_function_error) => panic!("{:?}", virtual_channel_generation_function_error),
        };

        let mut virtual_channel_multiplexing = match VirtualChannelMultiplexingFunction::new::<Infallible>(all_frames_generation, &master_channels, &mut multiplexing_buffer) {
            Ok(virtual_channel_multiplexing) => virtual_channel_multiplexing,
            Err(virtual_channel_multiplexing_function_error) => panic!("{:?}", virtual_channel_multiplexing_function_error),
        };

        let segmented_packet = space_packet::<40>(0x11);
        let unsegmented_packet = space_packet::<10>(0x22);
        let virtual_channel_packet = space_packet::<12>(0x33);
        let multiplexer_access_point_service_data_unit = [0x44u8; 20];
        let virtual_channel_access_service_data_unit = [0x55u8; 8];
        let virtual_channel_frame = virtual_channel_frame(4);

        let multiplexer_access_point_packet_requests = [
            MultiplexerAccessPointPacketRequest::<TestParameters>::new(Packet::new(&segmented_packet), global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), 5, 0, 1, ServiceType::SequenceControlled),
            MultiplexerAccessPointPacketRequest::<TestParameters>::new(Packet::new(&unsegmented_packet), global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), 5, 0, 2, ServiceType::SequenceControlled),
        ];

        let multiplexer_access_point_access_request = match MultiplexerAccessPointAccessRequest::<TestParameters>::new(MultiplexerAccessPointServiceDataUnit::new(&multiplexer_access_point_service_data_unit), global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), 6, 3, ServiceType::SequenceControlled) {
            Ok(multiplexer_access_point_access_request) => multiplexer_access_point_access_request,
            Err(service_error) => panic!("{:?}", service_error),
        };

        let virtual_channel_packet_request = VirtualChannelPacketRequest::<TestParameters> { packet: Packet::new(&virtual_channel_packet), global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), packet_version_number: 0, service_data_unit_identifier: 4, service_type: ServiceType::SequenceControlled };
        let virtual_channel_access_request = VirtualChannelAccessRequest::<TestParameters> { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&virtual_channel_access_service_data_unit), global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3), service_data_unit_identifier: 5, service_type: ServiceType::Expedited };
        let directive_request = DirectiveRequest::<TestParameters> { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), directive_identifier: 6, directive_type: 0, directive_qualifier: 0 };

        let tc_transfer_frame = match TcTransferFrame::new(&virtual_channel_frame, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(tc_transfer_frame_error) => panic!("{:?}", tc_transfer_frame_error),
        };

        let virtual_channel_frame_request = VirtualChannelFrameRequest { frame: tc_transfer_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4) };

        for multiplexer_access_point_packet_request in multiplexer_access_point_packet_requests {
            let multiplexer_access_point_packet_request = match multiplexer_access_point_packet_request {
                Ok(multiplexer_access_point_packet_request) => multiplexer_access_point_packet_request,
                Err(service_error) => panic!("{:?}", service_error),
            };

            let result = if asynchronous { block_on(multiplexer_access_point_packet_processing_function_async(&mut virtual_channel_generation, &multiplexer_access_point_packet_request, &mut loopback)) } else { multiplexer_access_point_packet_processing_function_sync(&mut virtual_channel_generation, &multiplexer_access_point_packet_request, &mut loopback) };

            assert_eq!(result, Ok(()));
        }

        let result = if asynchronous { block_on(multiplexer_access_point_generation_function_async(&mut virtual_channel_generation, &multiplexer_access_point_access_request, &mut loopback)) } else { multiplexer_access_point_generation_function_sync(&mut virtual_channel_generation, &multiplexer_access_point_access_request, &mut loopback) };

        assert_eq!(result, Ok(()));

        let result = if asynchronous { block_on(virtual_channel_packet_processing_function_async(&mut virtual_channel_generation, &virtual_channel_packet_request, &mut loopback)) } else { virtual_channel_packet_processing_function_sync(&mut virtual_channel_generation, &virtual_channel_packet_request, &mut loopback) };

        assert_eq!(result, Ok(()));

        let result = if asynchronous { block_on(virtual_channel_generation.virtual_channel_access_request_async(&virtual_channel_access_request, &mut loopback)) } else { virtual_channel_generation.virtual_channel_access_request_sync(&virtual_channel_access_request, &mut loopback) };

        assert_eq!(result, Ok(()));

        let result = if asynchronous { block_on(virtual_channel_generation.directive_request_async(&directive_request, &mut loopback)) } else { virtual_channel_generation.directive_request_sync(&directive_request, &mut loopback) };

        assert_eq!(result, Ok(()));

        let result = if asynchronous { block_on(virtual_channel_multiplexing.virtual_channel_frame_request_async(&virtual_channel_frame_request, &mut loopback)) } else { virtual_channel_multiplexing.virtual_channel_frame_request_sync(&virtual_channel_frame_request, &mut loopback) };

        assert_eq!(result, Ok(()));

        let all_frames_reception = match AllFramesReceptionFunction::new(physical_channel) {
            Ok(all_frames_reception) => all_frames_reception,
            Err(all_frames_reception_function_error) => panic!("{:?}", all_frames_reception_function_error),
        };

        let virtual_channel_reception = match VirtualChannelReceptionFunction::new(physical_channel, &virtual_channels, &multiplexer_access_point_channels, ToyFrameAcceptanceAndReportingMechanism::default(), ToySecurity) {
            Ok(virtual_channel_reception) => virtual_channel_reception,
            Err(virtual_channel_reception_function_error) => panic!("{:?}", virtual_channel_reception_function_error),
        };

        let mut packet_reassembly_buffer = [0u8; REASSEMBLY_BUFFER_LENGTH];
        let mut service_data_unit_reassembly_buffer = [0u8; REASSEMBLY_BUFFER_LENGTH];
        let mut packet_reassembly_buffers = [ReassemblyBuffer::new(global_multiplexer_access_point_identifier(1, 5), &mut packet_reassembly_buffer)];
        let mut service_data_unit_reassembly_buffers = [ReassemblyBuffer::new(global_multiplexer_access_point_identifier(1, 6), &mut service_data_unit_reassembly_buffer)];

        let mut receiving_end = ReceivingEnd {
            all_frames_reception,
            master_channel_demultiplexing: MasterChannelDemultiplexingFunction::new(&[]),
            virtual_channel_demultiplexing: VirtualChannelDemultiplexingFunction::new(&master_channels, &virtual_channel_frame_service_access_points),
            virtual_channel_reception,
            multiplexer_access_point_demultiplexing: MultiplexerAccessPointDemultiplexingFunction::new(&multiplexer_access_point_channels),
            multiplexer_access_point_packet_extraction: MultiplexerAccessPointPacketExtractionFunction::new(&mut packet_reassembly_buffers),
            multiplexer_access_point_reception: MultiplexerAccessPointReceptionFunction::new(&mut service_data_unit_reassembly_buffers),
            packet_length_field: SpacePacketLengthField,
        };

        let mut recorder = Recorder::new();
        let received_start = 0usize;
        let received_end = loopback.length;

        let result = if asynchronous { block_on(receiving_end.receive_async(&mut loopback.buffer[received_start..received_end], &mut recorder)) } else { receiving_end.receive_sync(&mut loopback.buffer[received_start..received_end], &mut recorder) };

        assert_eq!(result, Ok(()));

        let mut multiplexer_access_point_packets = recorder.find(Indication::MultiplexerAccessPointPacket);

        for packet in [segmented_packet.as_slice(), unsegmented_packet.as_slice()] {
            match multiplexer_access_point_packets.next() {
                Some(record) => {
                    assert_eq!(record.data(), packet);
                    assert_eq!(record.virtual_channel_identifier, Some(1));
                    assert_eq!(record.multiplexer_access_point_identifier, Some(5));
                    assert_eq!(record.service_type, Some(ServiceType::SequenceControlled));
                    assert_eq!(record.packet_quality_indicator, None);
                },
                None => panic!("missing MAP packet indication"),
            }
        }

        assert_eq!(multiplexer_access_point_packets.next(), None);

        let expected = [
            (Indication::MultiplexerAccessPointAccess, Some(1), Some(6), Some(ServiceType::SequenceControlled), multiplexer_access_point_service_data_unit.as_slice()),
            (Indication::VirtualChannelPacket, Some(2), None, Some(ServiceType::SequenceControlled), virtual_channel_packet.as_slice()),
            (Indication::VirtualChannelAccess, Some(3), None, Some(ServiceType::Expedited), virtual_channel_access_service_data_unit.as_slice()),
        ];

        for (indication, virtual_channel_identifier, multiplexer_access_point_identifier, service_type, data) in expected {
            let records = recorder.find(indication).collect::<heapless_records::Records>();

            assert_eq!(records.count, 1);
            assert_eq!(records.first.map(|record| (record.virtual_channel_identifier, record.multiplexer_access_point_identifier, record.service_type)), Some((virtual_channel_identifier, multiplexer_access_point_identifier, service_type)));
            assert_eq!(records.first.map(|record| record.data() == data), Some(true));
        }

        let virtual_channel_frames = recorder.find(Indication::VirtualChannelFrame).collect::<heapless_records::Records>();

        assert_eq!(virtual_channel_frames.count, 1);
        assert_eq!(virtual_channel_frames.first.map(|record| record.virtual_channel_identifier), Some(Some(4)));
        assert_eq!(virtual_channel_frames.first.map(|record| record.length), Some(virtual_channel_frame.len()));
        assert_eq!(recorder.find(Indication::MasterChannelFrame).count(), 0);

        let frame_acceptance_and_reporting_mechanism = &receiving_end.virtual_channel_reception.frame_acceptance_and_reporting_mechanism;
        let frame_sequence_numbers_start = 0usize;
        let frame_sequence_numbers_end = frame_acceptance_and_reporting_mechanism.count;

        assert_eq!(&frame_acceptance_and_reporting_mechanism.frame_sequence_numbers[frame_sequence_numbers_start..frame_sequence_numbers_end], &[0, 1, 2, 3, 4, 5]);
        assert_eq!(frame_acceptance_and_reporting_mechanism.control_commands, 1);

        let repetitions_start = 0usize;
        let repetitions_end = loopback.count;

        assert_eq!(&loopback.repetitions[repetitions_start..repetitions_end], &[Some(2), Some(2), Some(2), Some(2), Some(2), Some(2), None, Some(3), None]);
    }

    mod heapless_records {
        use crate::function::test::Record;

        pub(crate) struct Records {
            pub(crate) first: Option<Record>,
            pub(crate) count: usize,
        }

        impl<'r> FromIterator<&'r Record> for Records {
            fn from_iter<I: IntoIterator<Item = &'r Record>>(iterator: I) -> Self {
                let mut records = Records { first: None, count: 0 };

                for record in iterator {
                    if records.first.is_none() {
                        records.first = Some(*record);
                    }

                    records.count += 1;
                }

                records
            }
        }
    }

    #[test]
    fn transfers_service_data_units_through_loopback_synchronously() {
        assert_loopback(false);
    }

    #[test]
    fn transfers_service_data_units_through_loopback_asynchronously() {
        assert_loopback(true);
    }

    fn assert_master_channel_frame_loopback(asynchronous: bool) {
        let physical_channel = physical_channel(true);
        let master_channels = [master_channel()];
        let virtual_channels = virtual_channels();
        let multiplexer_access_point_channels = multiplexer_access_point_channels();
        let master_channel_frame_service_access_points = [MasterChannelIdentifier { transfer_frame_version_number: 0, spacecraft_identifier: SPACECRAFT_IDENTIFIER }];
        let mut multiplexing_buffer = [0u8; 1024];
        let mut loopback = Loopback::new();
        let master_channel_frame = virtual_channel_frame(2);

        let all_frames_generation = match AllFramesGenerationFunction::new::<Infallible>(physical_channel) {
            Ok(all_frames_generation) => all_frames_generation,
            Err(all_frames_generation_function_error) => panic!("{:?}", all_frames_generation_function_error),
        };

        let mut master_channel_multiplexing = match MasterChannelMultiplexingFunction::new::<Infallible>(all_frames_generation, &mut multiplexing_buffer) {
            Ok(master_channel_multiplexing) => master_channel_multiplexing,
            Err(master_channel_multiplexing_function_error) => panic!("{:?}", master_channel_multiplexing_function_error),
        };

        let tc_transfer_frame = match TcTransferFrame::new(&master_channel_frame, true) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(tc_transfer_frame_error) => panic!("{:?}", tc_transfer_frame_error),
        };

        let master_channel_frame_request = MasterChannelFrameRequest { frame: tc_transfer_frame, master_channel_identifier: master_channel_frame_service_access_points[0] };

        let result = if asynchronous { block_on(master_channel_multiplexing.master_channel_frame_request_async(&master_channel_frame_request, &mut loopback)) } else { master_channel_multiplexing.master_channel_frame_request_sync(&master_channel_frame_request, &mut loopback) };

        assert_eq!(result, Ok(()));

        let all_frames_reception = match AllFramesReceptionFunction::new(physical_channel) {
            Ok(all_frames_reception) => all_frames_reception,
            Err(all_frames_reception_function_error) => panic!("{:?}", all_frames_reception_function_error),
        };

        let virtual_channel_reception = match VirtualChannelReceptionFunction::new(physical_channel, &virtual_channels, &multiplexer_access_point_channels, ToyFrameAcceptanceAndReportingMechanism::default(), ToySecurity) {
            Ok(virtual_channel_reception) => virtual_channel_reception,
            Err(virtual_channel_reception_function_error) => panic!("{:?}", virtual_channel_reception_function_error),
        };

        let mut receiving_end = ReceivingEnd {
            all_frames_reception,
            master_channel_demultiplexing: MasterChannelDemultiplexingFunction::new(&master_channel_frame_service_access_points),
            virtual_channel_demultiplexing: VirtualChannelDemultiplexingFunction::new(&master_channels, &[]),
            virtual_channel_reception,
            multiplexer_access_point_demultiplexing: MultiplexerAccessPointDemultiplexingFunction::new(&multiplexer_access_point_channels),
            multiplexer_access_point_packet_extraction: MultiplexerAccessPointPacketExtractionFunction::new(&mut []),
            multiplexer_access_point_reception: MultiplexerAccessPointReceptionFunction::new(&mut []),
            packet_length_field: SpacePacketLengthField,
        };

        let mut recorder = Recorder::new();
        let received_start = 0usize;
        let received_end = loopback.length;

        let result = if asynchronous { block_on(receiving_end.receive_async(&mut loopback.buffer[received_start..received_end], &mut recorder)) } else { receiving_end.receive_sync(&mut loopback.buffer[received_start..received_end], &mut recorder) };

        assert_eq!(result, Ok(()));

        let master_channel_frames = recorder.find(Indication::MasterChannelFrame).collect::<heapless_records::Records>();
        let header_start = 0usize;
        let header_end = master_channel_frame.len() - FRAME_ERROR_CONTROL_FIELD_LENGTH;

        assert_eq!(master_channel_frames.count, 1);
        assert_eq!(master_channel_frames.first.map(|record| record.data[header_start..header_end] == master_channel_frame[header_start..header_end]), Some(true));
        assert_eq!(recorder.count, 1);
        assert_eq!(receiving_end.virtual_channel_reception.frame_acceptance_and_reporting_mechanism.count, 0);
    }

    #[test]
    fn transfers_master_channel_frames_through_loopback_synchronously() {
        assert_master_channel_frame_loopback(false);
    }

    #[test]
    fn transfers_master_channel_frames_through_loopback_asynchronously() {
        assert_master_channel_frame_loopback(true);
    }
}
