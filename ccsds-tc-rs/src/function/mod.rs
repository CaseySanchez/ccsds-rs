pub mod managed_parameters;
pub mod all_frames_generation_function;
pub mod virtual_channel_generation_function;
pub mod multiplexer_access_point_packet_processing_function;
pub mod multiplexer_access_point_generation_function;
pub mod multiplexer_access_point_multiplexing_function;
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

use ccsds_sdls_rs::function::CryptographicFunction;
use ccsds_sdls_rs::function::apply_security_function::ApplySecurityFunctionError;
use ccsds_sdls_rs::function::apply_security_function::apply_security_function::ApplySecurityFunction;
use ccsds_sdls_rs::function::process_security_function::ProcessSecurityFunctionError;
use ccsds_sdls_rs::function::process_security_function::process_security_function::ProcessSecurityFunction;
use ccsds_sdls_rs::service::security_association_management_service::SpaceDataLinkSecurityParameters;

use crate::function::managed_parameters::Blocking;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::TcSpaceDataLinkProtocolParameters;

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

impl<'p, 'c, 's, 'k, 'm, Parameters, Cryptography> ApplySecurity for ApplySecurityFunction<'p, 'c, 's, 'k, 'm, Parameters, Cryptography>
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

impl<'p, 'c, 's, 'k, 'm, Parameters, Cryptography> ProcessSecurity for ProcessSecurityFunction<'p, 'c, 's, 'k, 'm, Parameters, Cryptography>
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

/// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentHeaderParameters {
    pub sequence_flags: SequenceFlags,
    pub multiplexer_access_point_identifier: u8,
}

/// CCSDS 232.0-B-4 - 4.3.5.2 Frame Initialization Procedure
pub struct FrameDataUnitRequest<'a, Parameters: TcSpaceDataLinkProtocolParameters> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub segment_header: Option<SegmentHeaderParameters>,
    pub user_data: &'a [u8],
    pub service_type: ServiceType,
    pub service_data_unit_identifier: Option<Parameters::ServiceDataUnitIdentifier>,
}

impl<Parameters: TcSpaceDataLinkProtocolParameters> Clone for FrameDataUnitRequest<'_, Parameters> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Parameters: TcSpaceDataLinkProtocolParameters> Copy for FrameDataUnitRequest<'_, Parameters> {}

/// CCSDS 232.0-B-4 - 4.4.6 Frame Delivery Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameDataUnitIndication<'a> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub segment_header: Option<SegmentHeaderParameters>,
    pub user_data: &'a [u8],
    pub service_type: ServiceType,
}

/// CCSDS 232.0-B-4 - 4.3.2 MAP Generation Function
pub struct FrameDataUnitRequests<'a, Parameters: TcSpaceDataLinkProtocolParameters> {
    segments: Segments<'a>,
    global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    service_type: ServiceType,
    service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
}

impl<'a, Parameters: TcSpaceDataLinkProtocolParameters> FrameDataUnitRequests<'a, Parameters> {
    /// CCSDS 232.0-B-4 - 4.3.2 MAP Generation Function
    pub(crate) fn new(service_data_unit: &'a [u8], maximum_length: usize, global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier, service_type: ServiceType, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier) -> Self {
        Self {
            segments: Segments::new(service_data_unit, maximum_length),
            global_multiplexer_access_point_identifier,
            service_type,
            service_data_unit_identifier,
        }
    }
}

impl<'a, Parameters: TcSpaceDataLinkProtocolParameters> Iterator for FrameDataUnitRequests<'a, Parameters> {
    type Item = FrameDataUnitRequest<'a, Parameters>;

    /// CCSDS 232.0-B-4 - 4.3.2 MAP Generation Function
    fn next(&mut self) -> Option<Self::Item> {
        let (sequence_flags, user_data) = match self.segments.next() {
            Some(segment) => segment,
            None => return None,
        };

        Some(FrameDataUnitRequest {
            global_virtual_channel_identifier: self.global_multiplexer_access_point_identifier.global_virtual_channel_identifier,
            segment_header: Some(SegmentHeaderParameters {
                sequence_flags,
                multiplexer_access_point_identifier: self.global_multiplexer_access_point_identifier.multiplexer_access_point_identifier,
            }),
            user_data,
            service_type: self.service_type,
            service_data_unit_identifier: Some(self.service_data_unit_identifier),
        })
    }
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
    buffer: &'b mut [u8],
    length: usize,
    in_progress: bool,
}

impl<'b> ReassemblyBuffer<'b> {
    /// CCSDS 232.0-B-4 - 4.4.2 MAP Reception Function
    pub fn new(buffer: &'b mut [u8]) -> Self {
        Self { buffer, length: 0, in_progress: false }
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
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;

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

    use crate::function::ApplySecurity;
    use crate::function::NoSpaceDataLinkSecurity;
    use crate::function::NoSpaceDataLinkSecurityError;
    use crate::function::PacketLengthField;
    use crate::function::Packets;
    use crate::function::ProcessSecurity;
    use crate::function::ReassemblyBuffer;
    use crate::function::Segments;
    use crate::function::managed_parameters::Blocking;
    use crate::function::managed_parameters::SpaceDataLinkSecurityManagedParameters;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::virtual_channel_generation_function::virtual_channel_generation_function::TcFrameOperationProcedure;
    use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
    use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
    use crate::service::GlobalMultiplexerAccessPointIdentifier;
    use crate::service::GlobalVirtualChannelIdentifier;
    use crate::service::communications_operation_procedure_management_service::RequestIdentifier;
    use crate::service::communications_operation_procedure_management_service::TcCommunicationsOperationProcedureParameters;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;

    const PACKET_PRIMARY_HEADER_LENGTH: usize = 6;
    pub(crate) const TOY_SECURITY_HEADER: [u8; 2] = [0x00, 0x01];
    pub(crate) const TOY_KEY: u8 = 0x5A;
    pub(crate) const SPACE_DATA_LINK_SECURITY: SpaceDataLinkSecurityManagedParameters = SpaceDataLinkSecurityManagedParameters { length_of_space_data_link_security_header: TOY_SECURITY_HEADER.len(), length_of_space_data_link_security_trailer: None };
    pub(crate) const FRAME_DATA_UNIT_LENGTH: usize = 256;
    pub(crate) const SENT_QUEUE_LENGTH: usize = 8;
    pub(crate) const TRANSFER_FRAME_BUFFER_LENGTH: usize = 2048;

    pub(crate) type TestCommunicationsOperationProcedureParameters = TcCommunicationsOperationProcedureParameters<TestParameters>;
    pub(crate) type TestFrameOperationProcedure<'q, 's> = TcFrameOperationProcedure<'q, 's, TestParameters, TestTimer>;
    pub(crate) type TestSentQueueEntry<'s> = SentQueueEntry<'s, RequestIdentifier<u32, u32>>;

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
        let packet_identification_start = 0usize;
        let packet_identification_end = 4usize;
        let packet_data_length_start = packet_identification_end;
        let packet_data_length_end = PACKET_PRIMARY_HEADER_LENGTH;

        packet[packet_identification_start..packet_identification_end].copy_from_slice(&[(packet_version_number << 5) | 0x08, 0x01, 0xC0, 0x00]);
        packet[packet_data_length_start..packet_data_length_end].copy_from_slice(&packet_data_length.to_be_bytes());
        packet
    }

    pub(crate) fn transfer_frame<const LENGTH: usize>(spacecraft_identifier: u16, virtual_channel_identifier: u8, presence_of_frame_error_control: bool) -> [u8; LENGTH] {
        let mut transfer_frame = [0xC3u8; LENGTH];
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let frame_length = (LENGTH - 1) as u16;

        transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end].fill(0);

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => panic!("{transfer_frame_primary_header_error:?}"),
        };

        transfer_frame_primary_header.set_transfer_frame_type(TransferFrameType::TypeBD);
        assert_eq!(transfer_frame_primary_header.set_spacecraft_identifier(spacecraft_identifier), Ok(()));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_identifier(virtual_channel_identifier), Ok(()));
        assert_eq!(transfer_frame_primary_header.set_frame_length(frame_length), Ok(()));

        if presence_of_frame_error_control {
            let (encoded, frame_error_control_field) = transfer_frame.split_at_mut(LENGTH - FRAME_ERROR_CONTROL_FIELD_LENGTH);

            match FrameErrorControlFieldMut::new(frame_error_control_field) {
                Ok(mut frame_error_control_field) => frame_error_control_field.frame_error_control_field_encoding_procedure(encoded),
                Err(frame_error_control_field_error) => panic!("{frame_error_control_field_error:?}"),
            }
        }

        transfer_frame
    }

    pub(crate) const ENCODED_TRANSFER_FRAME_LENGTH: usize = 64;

    pub(crate) fn encoded_transfer_frame(virtual_channel_identifier: u8, transfer_frame_type: TransferFrameType, frame_sequence_number: u8, transfer_frame_data_field: &[u8]) -> ([u8; ENCODED_TRANSFER_FRAME_LENGTH], usize) {
        let mut transfer_frame = [0u8; ENCODED_TRANSFER_FRAME_LENGTH];
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_data_field_start = transfer_frame_primary_header_end;
        let transfer_frame_data_field_end = transfer_frame_data_field_start + transfer_frame_data_field.len();
        let frame_error_control_field_start = transfer_frame_data_field_end;
        let frame_error_control_field_end = frame_error_control_field_start + FRAME_ERROR_CONTROL_FIELD_LENGTH;
        let frame_length = (frame_error_control_field_end - 1) as u16;

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => panic!("{transfer_frame_primary_header_error:?}"),
        };

        transfer_frame_primary_header.set_transfer_frame_type(transfer_frame_type);
        transfer_frame_primary_header.set_frame_sequence_number(frame_sequence_number);
        assert_eq!(transfer_frame_primary_header.set_spacecraft_identifier(SPACECRAFT_IDENTIFIER), Ok(()));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_identifier(virtual_channel_identifier), Ok(()));
        assert_eq!(transfer_frame_primary_header.set_frame_length(frame_length), Ok(()));
        transfer_frame[transfer_frame_data_field_start..transfer_frame_data_field_end].copy_from_slice(transfer_frame_data_field);

        let (encoded, remainder) = transfer_frame.split_at_mut(frame_error_control_field_start);
        let frame_error_control_field_offset = 0usize;

        match FrameErrorControlFieldMut::new(&mut remainder[frame_error_control_field_offset..FRAME_ERROR_CONTROL_FIELD_LENGTH]) {
            Ok(mut frame_error_control_field) => frame_error_control_field.frame_error_control_field_encoding_procedure(encoded),
            Err(frame_error_control_field_error) => panic!("{frame_error_control_field_error:?}"),
        }

        (transfer_frame, frame_error_control_field_end)
    }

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

    #[test]
    fn segments_service_data_units() {
        let service_data_unit = [1u8, 2, 3, 4, 5];
        let first_start = 0usize;
        let first_end = 2usize;
        let continuing_start = first_end;
        let continuing_end = 4usize;
        let last_start = continuing_end;
        let last_end = service_data_unit.len();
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
        let mut reassembly_buffer = ReassemblyBuffer::new(&mut buffer);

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
        reassembly_buffer.reset();
        assert!(!reassembly_buffer.in_progress());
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

        assert_eq!(packets.next(), Some((first.as_slice(), true)));
        assert_eq!(packets.next(), Some((second.as_slice(), true)));
        assert_eq!(packets.next(), Some((&user_data[partial_start..partial_end], false)));
        assert_eq!(packets.next(), None);

        let mut prohibited = Packets::new(&user_data, Blocking::Prohibited, &SpacePacketLengthField);

        assert_eq!(prohibited.next(), Some((&user_data[first_start..partial_end], true)));
        assert_eq!(prohibited.next(), None);
    }

    #[test]
    fn rejects_without_space_data_link_security() {
        let mut transfer_frame = [0u8; 8];
        let global_virtual_channel_identifier = global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1);

        assert_eq!(ApplySecurity::apply_security(&mut NoSpaceDataLinkSecurity, &mut transfer_frame, 5, 8, &global_virtual_channel_identifier, None).map(|secured| secured.len()), Err(NoSpaceDataLinkSecurityError::SpaceDataLinkSecurityNotSupported));
        assert_eq!(ProcessSecurity::process_security(&mut NoSpaceDataLinkSecurity, &mut transfer_frame, 5, &global_virtual_channel_identifier, None).map(|user_data| user_data.len()), Err(NoSpaceDataLinkSecurityError::SpaceDataLinkSecurityNotSupported));
    }
}
