use crate::function::FrameDataUnitIndication;
use crate::function::PacketLengthField;
use crate::function::Packets;
use crate::function::managed_parameters::Blocking;
use crate::function::managed_parameters::MultiplexerAccessPointChannelManagedParameters;
use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
use crate::function::managed_parameters::PacketTransferManagedParameters;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::PacketQualityIndicator;
use crate::service::ServiceType;
use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_indication::MultiplexerAccessPointPacketIndication;

pub use crate::function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunctionError;

/// CCSDS 232.0-B-4 - 4.4.1 MAP Packet Extraction Function
pub struct MultiplexerAccessPointPacketExtractionFunction<'c, 'b, Length> {
    multiplexer_access_point_channel: MultiplexerAccessPointChannelManagedParameters<'c>,
    blocking: Blocking,
    packet_transfer: PacketTransferManagedParameters<'c>,
    packet_length_field: Length,
    reassembly_buffer: &'b mut [u8],
    reassembly_start: usize,
    reassembly_end: usize,
    in_progress: bool,
    reset_pending: bool,
}

impl<'c, 'b, Length: PacketLengthField> MultiplexerAccessPointPacketExtractionFunction<'c, 'b, Length> {
    /// CCSDS 232.0-B-4 - 4.4.1 MAP Packet Extraction Function
    pub fn new(multiplexer_access_point_channel: MultiplexerAccessPointChannelManagedParameters<'c>, packet_length_field: Length, reassembly_buffer: &'b mut [u8]) -> Result<Self, MultiplexerAccessPointPacketExtractionFunctionError> {
        if let Err(managed_parameters_error) = multiplexer_access_point_channel.validate() {
            return Err(MultiplexerAccessPointPacketExtractionFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let (blocking, packet_transfer) = match multiplexer_access_point_channel.data_field_content {
            MultiplexerAccessPointDataFieldContent::Packets { blocking, packet_transfer } => (blocking, packet_transfer),
            MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit => return Err(MultiplexerAccessPointPacketExtractionFunctionError::InvalidDataFieldContent),
        };

        let reassembly_buffer_length = if packet_transfer.incomplete_packets_required { 2 * packet_transfer.maximum_packet_length } else { packet_transfer.maximum_packet_length };

        if reassembly_buffer.len() < reassembly_buffer_length {
            return Err(MultiplexerAccessPointPacketExtractionFunctionError::ReassemblyBufferTooSmall);
        }

        Ok(Self { multiplexer_access_point_channel, blocking, packet_transfer, packet_length_field, reassembly_buffer, reassembly_start: 0, reassembly_end: 0, in_progress: false, reset_pending: false })
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn matches(&self, global_multiplexer_access_point_identifier: &GlobalMultiplexerAccessPointIdentifier) -> bool {
        self.multiplexer_access_point_channel.matches(global_multiplexer_access_point_identifier)
    }

    /// CCSDS 232.0-B-4 - 4.4.1 MAP Packet Extraction Function
    pub fn extract<'a>(&mut self, frame_data_unit_indication: &FrameDataUnitIndication<'a>) -> Result<MultiplexerAccessPointPackets<'a>, MultiplexerAccessPointPacketExtractionFunctionError> {
        if self.reset_pending {
            self.reassembly_start = 0;
            self.reassembly_end = 0;
            self.in_progress = false;
            self.reset_pending = false;
        }

        if self.reassembly_start > 0 {
            self.reassembly_buffer.copy_within(self.reassembly_start..self.reassembly_end, 0);
            self.reassembly_end -= self.reassembly_start;
            self.reassembly_start = 0;
        }

        let segment_header = match frame_data_unit_indication.segment_header {
            Some(segment_header) => segment_header,
            None => return Err(MultiplexerAccessPointPacketExtractionFunctionError::UnmanagedServiceAccessPoint),
        };

        let global_multiplexer_access_point_identifier = GlobalMultiplexerAccessPointIdentifier { global_virtual_channel_identifier: frame_data_unit_indication.global_virtual_channel_identifier, multiplexer_access_point_identifier: segment_header.multiplexer_access_point_identifier };

        if !self.multiplexer_access_point_channel.matches(&global_multiplexer_access_point_identifier) {
            return Err(MultiplexerAccessPointPacketExtractionFunctionError::UnmanagedServiceAccessPoint);
        }

        let starts_packet = matches!(segment_header.sequence_flags, SequenceFlags::NoSegmentation | SequenceFlags::FirstPortion);
        let interrupted = starts_packet && self.in_progress;
        let partial_end = if interrupted && self.packet_transfer.incomplete_packets_required { Some(self.reassembly_end) } else { None };

        if interrupted && partial_end.is_none() {
            self.reassembly_end = 0;
            self.in_progress = false;
        }

        let mut packets = None;
        let mut reassembled_end = None;

        match segment_header.sequence_flags {
            SequenceFlags::NoSegmentation => {
                packets = Some(frame_data_unit_indication.user_data);

                if partial_end.is_some() {
                    self.reset_pending = true;
                }
            },
            SequenceFlags::FirstPortion => {
                let packet_start = partial_end.unwrap_or_default();

                if let Err(multiplexer_access_point_packet_extraction_function_error) = self.append(packet_start, packet_start, frame_data_unit_indication.user_data) {
                    return Err(multiplexer_access_point_packet_extraction_function_error);
                }
            },
            SequenceFlags::ContinuingPortion | SequenceFlags::LastPortion if !self.in_progress => {},
            SequenceFlags::ContinuingPortion => {
                if let Err(multiplexer_access_point_packet_extraction_function_error) = self.append(self.reassembly_start, self.reassembly_end, frame_data_unit_indication.user_data) {
                    return Err(multiplexer_access_point_packet_extraction_function_error);
                }
            },
            SequenceFlags::LastPortion => {
                if let Err(multiplexer_access_point_packet_extraction_function_error) = self.append(self.reassembly_start, self.reassembly_end, frame_data_unit_indication.user_data) {
                    return Err(multiplexer_access_point_packet_extraction_function_error);
                }

                reassembled_end = Some(self.reassembly_end);
                self.reset_pending = true;
            },
        }

        Ok(MultiplexerAccessPointPackets {
            partial_end,
            packets: packets.map(|user_data| Packets::new(user_data, self.blocking)),
            reassembled_end,
            global_virtual_channel_identifier: frame_data_unit_indication.global_virtual_channel_identifier,
            multiplexer_access_point_identifier: segment_header.multiplexer_access_point_identifier,
            service_type: frame_data_unit_indication.service_type,
        })
    }

    /// CCSDS 232.0-B-4 - 3.3.3.4 MAPP.indication
    pub fn poll<'a>(&'a self, multiplexer_access_point_packets: &mut MultiplexerAccessPointPackets<'a>) -> Option<MultiplexerAccessPointPacketIndication<&'a [u8]>> {
        self.next_packet(multiplexer_access_point_packets).map(|extracted_packet| self.indication(extracted_packet))
    }

    /// CCSDS 232.0-B-4 - 4.4.1.3 MAP Packet Extraction Function
    pub(crate) fn next_packet<'a>(&self, multiplexer_access_point_packets: &mut MultiplexerAccessPointPackets<'a>) -> Option<ExtractedPacket<'a>> {
        if let Some(partial_end) = multiplexer_access_point_packets.partial_end.take()
            && let Some(extracted_packet) = self.extracted_packet(multiplexer_access_point_packets, PacketLocation::ReassemblyBuffer { packet_end: partial_end }, false)
        {
            return Some(extracted_packet);
        }

        while let Some((packet, complete)) = multiplexer_access_point_packets.packets.as_mut().and_then(|packets| packets.extract(&self.packet_length_field)) {
            if let Some(extracted_packet) = self.extracted_packet(multiplexer_access_point_packets, PacketLocation::FrameDataUnit(packet), complete) {
                return Some(extracted_packet);
            }
        }

        match multiplexer_access_point_packets.reassembled_end.take() {
            Some(reassembled_end) => self.extracted_packet(multiplexer_access_point_packets, PacketLocation::ReassemblyBuffer { packet_end: reassembled_end }, true),
            None => None,
        }
    }

    /// CCSDS 232.0-B-4 - 3.3.3.4 MAPP.indication
    pub(crate) fn indication<'a>(&'a self, extracted_packet: ExtractedPacket<'a>) -> MultiplexerAccessPointPacketIndication<&'a [u8]> {
        MultiplexerAccessPointPacketIndication {
            packet: self.packet(extracted_packet.packet_location),
            global_virtual_channel_identifier: extracted_packet.global_virtual_channel_identifier,
            multiplexer_access_point_identifier: extracted_packet.multiplexer_access_point_identifier,
            packet_version_number: extracted_packet.packet_version_number,
            service_type: Some(extracted_packet.service_type),
            packet_quality_indicator: extracted_packet.packet_quality_indicator,
            verification_status_code: None,
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.1.3 MAP Packet Extraction Function
    fn packet<'a>(&'a self, packet_location: PacketLocation<'a>) -> &'a [u8] {
        match packet_location {
            PacketLocation::FrameDataUnit(packet) => packet,
            PacketLocation::ReassemblyBuffer { packet_end } => {
                let packet_start = 0usize;

                &self.reassembly_buffer[packet_start..packet_end]
            },
        }
    }

    /// CCSDS 232.0-B-4 - 4.4.1.3 MAP Packet Extraction Function
    fn extracted_packet<'a>(&self, multiplexer_access_point_packets: &MultiplexerAccessPointPackets<'a>, packet_location: PacketLocation<'a>, complete: bool) -> Option<ExtractedPacket<'a>> {
        if !complete && !self.packet_transfer.incomplete_packets_required {
            return None;
        }

        let packet_version_number = match self.packet_length_field.packet_version_number(self.packet(packet_location)) {
            Some(packet_version_number) if self.packet_transfer.valid_packet_version_numbers.contains(&packet_version_number) => packet_version_number,
            _ => return None,
        };

        let packet_quality_indicator = match (self.packet_transfer.incomplete_packets_required, complete) {
            (true, true) => Some(PacketQualityIndicator::Complete),
            (true, false) => Some(PacketQualityIndicator::Partial),
            (false, _) => None,
        };

        Some(ExtractedPacket {
            packet_location,
            global_virtual_channel_identifier: multiplexer_access_point_packets.global_virtual_channel_identifier,
            multiplexer_access_point_identifier: multiplexer_access_point_packets.multiplexer_access_point_identifier,
            packet_version_number,
            service_type: multiplexer_access_point_packets.service_type,
            packet_quality_indicator,
        })
    }

    /// CCSDS 232.0-B-4 - 4.4.1.3 MAP Packet Extraction Function
    fn append(&mut self, packet_start: usize, portion_start: usize, portion: &[u8]) -> Result<(), MultiplexerAccessPointPacketExtractionFunctionError> {
        let portion_end = portion_start + portion.len();

        if portion_end - packet_start > self.packet_transfer.maximum_packet_length || portion_end > self.reassembly_buffer.len() {
            self.reassembly_start = 0;
            self.reassembly_end = 0;
            self.in_progress = false;

            return Err(MultiplexerAccessPointPacketExtractionFunctionError::InvalidPacketLength);
        }

        self.reassembly_buffer[portion_start..portion_end].copy_from_slice(portion);
        self.reassembly_start = packet_start;
        self.reassembly_end = portion_end;
        self.in_progress = true;

        Ok(())
    }
}

/// CCSDS 232.0-B-4 - 4.4.1 MAP Packet Extraction Function
pub struct MultiplexerAccessPointPackets<'a> {
    partial_end: Option<usize>,
    packets: Option<Packets<'a>>,
    reassembled_end: Option<usize>,
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    multiplexer_access_point_identifier: u8,
    service_type: ServiceType,
}

/// CCSDS 232.0-B-4 - 4.4.1.3 MAP Packet Extraction Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PacketLocation<'a> {
    FrameDataUnit(&'a [u8]),
    ReassemblyBuffer { packet_end: usize },
}

/// CCSDS 232.0-B-4 - 4.4.1.3 MAP Packet Extraction Function
pub(crate) struct ExtractedPacket<'a> {
    packet_location: PacketLocation<'a>,
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    multiplexer_access_point_identifier: u8,
    packet_version_number: u8,
    service_type: ServiceType,
    packet_quality_indicator: Option<PacketQualityIndicator>,
}

#[cfg(test)]
mod test {
    use crate::function::FrameDataUnitIndication;
    use crate::function::SegmentHeaderParameters;
    use crate::function::managed_parameters::Blocking;
    use crate::function::managed_parameters::MultiplexerAccessPointDataFieldContent;
    use crate::function::managed_parameters::PacketTransferManagedParameters;
    use crate::function::managed_parameters::test::PACKET_TRANSFER;
    use crate::function::managed_parameters::test::VALID_PACKET_VERSION_NUMBERS;
    use crate::function::managed_parameters::test::multiplexer_access_point_channel;
    use crate::function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunctionError;
    use crate::function::multiplexer_access_point_packet_extraction_function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunction;
    use crate::function::test::SpacePacketLengthField;
    use crate::function::test::space_packet;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;
    use crate::service::PacketQualityIndicator;
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;

    const INCOMPLETE_PACKET_TRANSFER: PacketTransferManagedParameters<'static> = PacketTransferManagedParameters { valid_packet_version_numbers: &VALID_PACKET_VERSION_NUMBERS, maximum_packet_length: 64, incomplete_packets_required: true };

    fn frame_data_unit_indication(sequence_flags: SequenceFlags, multiplexer_access_point_identifier: u8, user_data: &[u8]) -> FrameDataUnitIndication<'_> {
        FrameDataUnitIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(0x2A, 1), segment_header: Some(SegmentHeaderParameters { sequence_flags, multiplexer_access_point_identifier }), user_data, service_type: ServiceType::SequenceControlled }
    }

    fn content(packet_transfer: PacketTransferManagedParameters<'static>) -> MultiplexerAccessPointDataFieldContent<'static> {
        MultiplexerAccessPointDataFieldContent::Packets { blocking: Blocking::Permitted, packet_transfer }
    }

    #[test]
    fn validates_managed_parameters() {
        let mut reassembly_buffer = [0u8; 64];

        assert!(matches!(MultiplexerAccessPointPacketExtractionFunction::new(multiplexer_access_point_channel(5, MultiplexerAccessPointDataFieldContent::MultiplexerAccessPointServiceDataUnit, 25, None), SpacePacketLengthField, &mut reassembly_buffer), Err(MultiplexerAccessPointPacketExtractionFunctionError::InvalidDataFieldContent)));
        assert!(matches!(MultiplexerAccessPointPacketExtractionFunction::new(multiplexer_access_point_channel(5, content(INCOMPLETE_PACKET_TRANSFER), 25, None), SpacePacketLengthField, &mut reassembly_buffer), Err(MultiplexerAccessPointPacketExtractionFunctionError::ReassemblyBufferTooSmall)));
    }

    #[test]
    fn extracts_and_reassembles_packets() {
        let mut reassembly_buffer = [0u8; 64];
        let packet = space_packet::<12>(0x11);
        let first_start = 0usize;
        let first_end = 5usize;
        let last_start = first_end;
        let last_end = packet.len();

        let mut function = match MultiplexerAccessPointPacketExtractionFunction::new(multiplexer_access_point_channel(5, content(PACKET_TRANSFER), 25, None), SpacePacketLengthField, &mut reassembly_buffer) {
            Ok(function) => function,
            Err(error) => panic!("{:?}", error),
        };

        match function.extract(&frame_data_unit_indication(SequenceFlags::NoSegmentation, 5, &packet)) {
            Ok(mut packets) => {
                match function.poll(&mut packets) {
                    Some(indication) => {
                        assert_eq!(indication.packet, &packet);
                        assert_eq!(indication.multiplexer_access_point_identifier, 5);
                        assert_eq!(indication.packet_quality_indicator, None);
                    },
                    None => panic!("missing packet"),
                }

                assert!(function.poll(&mut packets).is_none());
            },
            Err(error) => panic!("{:?}", error),
        }

        match function.extract(&frame_data_unit_indication(SequenceFlags::FirstPortion, 5, &packet[first_start..first_end])) {
            Ok(mut packets) => assert!(function.poll(&mut packets).is_none()),
            Err(error) => panic!("{:?}", error),
        }

        match function.extract(&frame_data_unit_indication(SequenceFlags::LastPortion, 5, &packet[last_start..last_end])) {
            Ok(mut packets) => {
                match function.poll(&mut packets) {
                    Some(indication) => assert_eq!(indication.packet, &packet),
                    None => panic!("missing reassembled packet"),
                }

                assert!(function.poll(&mut packets).is_none());
            },
            Err(error) => panic!("{:?}", error),
        }

        match function.extract(&frame_data_unit_indication(SequenceFlags::LastPortion, 5, &packet[last_start..last_end])) {
            Ok(mut packets) => assert!(function.poll(&mut packets).is_none()),
            Err(error) => panic!("{:?}", error),
        }
    }

    #[test]
    fn delivers_interrupted_partial_packets() {
        let mut reassembly_buffer = [0u8; 128];
        let interrupted = space_packet::<12>(0x22);
        let packet = space_packet::<10>(0x33);
        let interrupted_start = 0usize;
        let interrupted_end = 5usize;
        let first_start = 0usize;
        let first_end = 4usize;
        let last_start = first_end;
        let last_end = packet.len();

        let mut function = match MultiplexerAccessPointPacketExtractionFunction::new(multiplexer_access_point_channel(5, content(INCOMPLETE_PACKET_TRANSFER), 25, None), SpacePacketLengthField, &mut reassembly_buffer) {
            Ok(function) => function,
            Err(error) => panic!("{:?}", error),
        };

        assert!(function.extract(&frame_data_unit_indication(SequenceFlags::FirstPortion, 5, &interrupted[interrupted_start..interrupted_end])).is_ok());

        match function.extract(&frame_data_unit_indication(SequenceFlags::FirstPortion, 5, &packet[first_start..first_end])) {
            Ok(mut packets) => {
                match function.poll(&mut packets) {
                    Some(indication) => {
                        assert_eq!(indication.packet, &interrupted[interrupted_start..interrupted_end]);
                        assert_eq!(indication.packet_quality_indicator, Some(PacketQualityIndicator::Partial));
                    },
                    None => panic!("missing partial packet"),
                }

                assert!(function.poll(&mut packets).is_none());
            },
            Err(error) => panic!("{:?}", error),
        }

        match function.extract(&frame_data_unit_indication(SequenceFlags::LastPortion, 5, &packet[last_start..last_end])) {
            Ok(mut packets) => {
                match function.poll(&mut packets) {
                    Some(indication) => {
                        assert_eq!(indication.packet, &packet);
                        assert_eq!(indication.packet_quality_indicator, Some(PacketQualityIndicator::Complete));
                    },
                    None => panic!("missing reassembled packet"),
                }

                assert!(function.poll(&mut packets).is_none());
            },
            Err(error) => panic!("{:?}", error),
        }
    }

    #[test]
    fn rejects_invalid_frame_data_units() {
        let mut reassembly_buffer = [0u8; 64];
        let oversized = [0u8; 65];

        let mut function = match MultiplexerAccessPointPacketExtractionFunction::new(multiplexer_access_point_channel(5, content(PACKET_TRANSFER), 25, None), SpacePacketLengthField, &mut reassembly_buffer) {
            Ok(function) => function,
            Err(error) => panic!("{:?}", error),
        };

        assert!(matches!(function.extract(&frame_data_unit_indication(SequenceFlags::NoSegmentation, 6, &oversized)), Err(MultiplexerAccessPointPacketExtractionFunctionError::UnmanagedServiceAccessPoint)));
        assert!(matches!(function.extract(&frame_data_unit_indication(SequenceFlags::FirstPortion, 5, &oversized)), Err(MultiplexerAccessPointPacketExtractionFunctionError::InvalidPacketLength)));
    }
}
