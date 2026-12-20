pub use crate::function::packet_extraction_function::PacketExtractionFunctionError;
pub use crate::function::packet_extraction_function::PacketExtractionOutput;

use crate::function::PacketLengthField;
use crate::function::managed_parameters::PacketTransferManagedParameters;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit::MultiplexingProtocolDataUnit;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::FIRST_HEADER_POINTER_NO_PACKET_START;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::FIRST_HEADER_POINTER_ONLY_IDLE_DATA;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::PacketQualityIndicator;

/// CCSDS 732.0-B-5 - 4.3.2 Packet Extraction Function
pub struct PacketExtractionFunction<'c, 'b, Length> {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    packet_transfer: PacketTransferManagedParameters<'c>,
    packet_length_field: Length,
    buffer: &'b mut [u8],
    length: usize,
}

impl<'c, 'b, Length: PacketLengthField> PacketExtractionFunction<'c, 'b, Length> {
    /// CCSDS 732.0-B-5 - 4.3.2 Packet Extraction Function
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, packet_transfer: PacketTransferManagedParameters<'c>, packet_length_field: Length, buffer: &'b mut [u8]) -> Result<Self, PacketExtractionFunctionError> {
        if buffer.len() < packet_transfer.maximum_packet_length {
            return Err(PacketExtractionFunctionError::InvalidBufferLength);
        }

        Ok(Self { global_virtual_channel_identifier, packet_transfer, packet_length_field, buffer, length: 0 })
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier == *global_virtual_channel_identifier
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn global_virtual_channel_identifier(&self) -> GlobalVirtualChannelIdentifier {
        self.global_virtual_channel_identifier
    }

    /// CCSDS 732.0-B-5 - 4.3.2.2 Packet Extraction Function
    pub fn extract<'p>(&self, multiplexing_protocol_data_unit: &'p [u8], loss_flag: bool) -> Result<PacketExtraction<'p>, PacketExtractionFunctionError> {
        let first_header_pointer = match MultiplexingProtocolDataUnit::new(multiplexing_protocol_data_unit) {
            Ok(multiplexing_protocol_data_unit) => multiplexing_protocol_data_unit.multiplexing_protocol_data_unit_header().first_header_pointer(),
            Err(multiplexing_protocol_data_unit_error) => return Err(PacketExtractionFunctionError::MultiplexingProtocolDataUnitError(multiplexing_protocol_data_unit_error)),
        };

        let multiplexing_protocol_data_unit_packet_zone_start = MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let multiplexing_protocol_data_unit_packet_zone_end = multiplexing_protocol_data_unit.len();
        let multiplexing_protocol_data_unit_packet_zone = &multiplexing_protocol_data_unit[multiplexing_protocol_data_unit_packet_zone_start..multiplexing_protocol_data_unit_packet_zone_end];
        let only_idle_data = first_header_pointer == FIRST_HEADER_POINTER_ONLY_IDLE_DATA;

        let first_header_pointer = match first_header_pointer {
            FIRST_HEADER_POINTER_NO_PACKET_START | FIRST_HEADER_POINTER_ONLY_IDLE_DATA => None,
            first_header_pointer => {
                let first_header_pointer = usize::from(first_header_pointer);

                if first_header_pointer >= multiplexing_protocol_data_unit_packet_zone.len() {
                    return Err(PacketExtractionFunctionError::InvalidFirstHeaderPointer);
                }

                Some(first_header_pointer)
            },
        };

        Ok(PacketExtraction { multiplexing_protocol_data_unit_packet_zone, first_header_pointer, only_idle_data, loss_flag, offset: 0, continued: false })
    }

    /// CCSDS 732.0-B-5 - 4.3.2.5 Packet Extraction Function
    fn packet_version_number(octet: u8) -> u8 {
        let mut packet_version_number = 0u8;

        packet_version_number |= (octet & 0b1110_0000) >> 5;

        packet_version_number
    }

    /// CCSDS 732.0-B-5 - 4.3.2.2 Packet Extraction Function
    fn required_length(&self, packet: &[u8]) -> Result<(usize, bool), PacketExtractionFunctionError> {
        let first_octet = match packet.first() {
            Some(first_octet) => *first_octet,
            None => return Ok((1, false)),
        };

        let packet_version_number = Self::packet_version_number(first_octet);

        if !self.packet_transfer.valid_packet_version_numbers.contains(&packet_version_number) {
            return Err(PacketExtractionFunctionError::InvalidPacketVersionNumber);
        }

        let packet_header_length = match self.packet_length_field.packet_header_length(packet_version_number, first_octet) {
            Some(packet_header_length) => packet_header_length,
            None => return Err(PacketExtractionFunctionError::InvalidPacketVersionNumber),
        };

        let packet_header_start = 0usize;
        let packet_header_end = packet_header_start + packet_header_length;

        let packet_header = match packet.get(packet_header_start..packet_header_end) {
            Some(packet_header) => packet_header,
            None => return Ok((packet_header_length, false)),
        };

        match self.packet_length_field.packet_length(packet_version_number, packet_header) {
            Some(packet_length) if packet_length >= packet_header_length && packet_length <= self.packet_transfer.maximum_packet_length => Ok((packet_length, true)),
            _ => Err(PacketExtractionFunctionError::InvalidPacketLength),
        }
    }

    /// CCSDS 732.0-B-5 - 4.3.2.3 Packet Extraction Function
    fn append(&mut self, octets: &[u8]) -> Result<(usize, bool), PacketExtractionFunctionError> {
        let mut consumed = 0usize;

        loop {
            let packet_start = 0usize;
            let packet_end = self.length;

            let (required_length, complete) = match self.required_length(&self.buffer[packet_start..packet_end]) {
                Ok(required_length) => required_length,
                Err(packet_extraction_function_error) => return Err(packet_extraction_function_error),
            };

            if self.length >= required_length && complete {
                return Ok((consumed, true));
            }

            let copied_length = (required_length - self.length).min(octets.len() - consumed);

            if copied_length == 0 {
                return Ok((consumed, false));
            }

            let buffer_start = self.length;
            let buffer_end = buffer_start + copied_length;
            let octets_start = consumed;
            let octets_end = octets_start + copied_length;

            match self.buffer.get_mut(buffer_start..buffer_end) {
                Some(buffer) => buffer.copy_from_slice(&octets[octets_start..octets_end]),
                None => return Err(PacketExtractionFunctionError::InvalidPacketLength),
            }

            self.length = buffer_end;
            consumed = octets_end;
        }
    }

    /// CCSDS 732.0-B-5 - 4.3.2.5 Packet Extraction Function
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

    /// CCSDS 732.0-B-5 - 4.3.2.2 Packet Extraction Function
    pub fn poll<'a, 'p: 'a>(&'a mut self, packet_extraction: &mut PacketExtraction<'p>) -> Option<Result<PacketExtractionOutput<'a>, PacketExtractionFunctionError>> {
        match self.next_packet(packet_extraction) {
            Some(Ok(extracted_packet)) => Some(Ok(self.packet(extracted_packet))),
            Some(Err(packet_extraction_function_error)) => Some(Err(packet_extraction_function_error)),
            None => None,
        }
    }

    /// CCSDS 732.0-B-5 - 4.3.2.5 Packet Extraction Function
    pub(crate) fn packet<'a>(&'a self, extracted_packet: ExtractedPacket<'a>) -> PacketExtractionOutput<'a> {
        let packet = match extracted_packet.packet_location {
            PacketLocation::MultiplexingProtocolDataUnitPacketZone(packet) => packet,
            PacketLocation::Buffer { packet_end } => {
                let packet_start = 0usize;

                &self.buffer[packet_start..packet_end]
            },
        };

        PacketExtractionOutput { packet, packet_version_number: extracted_packet.packet_version_number, packet_quality_indicator: extracted_packet.packet_quality_indicator }
    }

    /// CCSDS 732.0-B-5 - 4.3.2.2 Packet Extraction Function
    pub(crate) fn next_packet<'p>(&mut self, packet_extraction: &mut PacketExtraction<'p>) -> Option<Result<ExtractedPacket<'p>, PacketExtractionFunctionError>> {
        let multiplexing_protocol_data_unit_packet_zone_length = packet_extraction.multiplexing_protocol_data_unit_packet_zone.len();

        if !packet_extraction.continued {
            packet_extraction.continued = true;

            let continuation_end = if packet_extraction.only_idle_data { multiplexing_protocol_data_unit_packet_zone_length } else { packet_extraction.first_header_pointer.unwrap_or(multiplexing_protocol_data_unit_packet_zone_length) };

            packet_extraction.offset = continuation_end;

            if self.length > 0 {
                let complete = if packet_extraction.only_idle_data || packet_extraction.loss_flag {
                    false
                } else {
                    let continuation_start = 0usize;

                    match self.append(&packet_extraction.multiplexing_protocol_data_unit_packet_zone[continuation_start..continuation_end]) {
                        Ok((_, complete)) => complete,
                        Err(packet_extraction_function_error) => {
                            self.length = 0;

                            return Some(Err(packet_extraction_function_error));
                        },
                    }
                };

                if !complete && packet_extraction.first_header_pointer.is_none() && !packet_extraction.only_idle_data && !packet_extraction.loss_flag {
                    return None;
                }

                let packet_end = self.length;

                self.length = 0;

                if complete || self.packet_transfer.incomplete_packets_required {
                    let packet_start = 0usize;
                    let packet = &self.buffer[packet_start..packet_end];

                    if !self.idle_packet(packet) {
                        let packet_version_number = Self::packet_version_number(packet[packet_start]);
                        let packet_quality_indicator = if complete { PacketQualityIndicator::Complete } else { PacketQualityIndicator::Partial };

                        return Some(Ok(ExtractedPacket { packet_location: PacketLocation::Buffer { packet_end }, packet_version_number, packet_quality_indicator }));
                    }
                }
            }
        }

        while packet_extraction.offset < multiplexing_protocol_data_unit_packet_zone_length {
            let packet_start = packet_extraction.offset;
            let remaining = &packet_extraction.multiplexing_protocol_data_unit_packet_zone[packet_start..multiplexing_protocol_data_unit_packet_zone_length];

            let (required_length, complete) = match self.required_length(remaining) {
                Ok(required_length) => required_length,
                Err(packet_extraction_function_error) => {
                    packet_extraction.offset = multiplexing_protocol_data_unit_packet_zone_length;

                    return Some(Err(packet_extraction_function_error));
                },
            };

            if !complete || required_length > remaining.len() {
                packet_extraction.offset = multiplexing_protocol_data_unit_packet_zone_length;

                if let Err(packet_extraction_function_error) = self.append(remaining) {
                    self.length = 0;

                    return Some(Err(packet_extraction_function_error));
                }

                return None;
            }

            let packet_end = packet_start + required_length;
            let packet = &packet_extraction.multiplexing_protocol_data_unit_packet_zone[packet_start..packet_end];

            packet_extraction.offset = packet_end;

            if !self.idle_packet(packet) {
                let packet_version_number = Self::packet_version_number(packet_extraction.multiplexing_protocol_data_unit_packet_zone[packet_start]);

                return Some(Ok(ExtractedPacket { packet_location: PacketLocation::MultiplexingProtocolDataUnitPacketZone(packet), packet_version_number, packet_quality_indicator: PacketQualityIndicator::Complete }));
            }
        }

        None
    }
}

/// CCSDS 732.0-B-5 - 4.3.2.2 Packet Extraction Function
pub struct PacketExtraction<'p> {
    multiplexing_protocol_data_unit_packet_zone: &'p [u8],
    first_header_pointer: Option<usize>,
    only_idle_data: bool,
    loss_flag: bool,
    offset: usize,
    continued: bool,
}

/// CCSDS 732.0-B-5 - 4.3.2.2 Packet Extraction Function
enum PacketLocation<'p> {
    MultiplexingProtocolDataUnitPacketZone(&'p [u8]),
    Buffer { packet_end: usize },
}

/// CCSDS 732.0-B-5 - 4.3.2.5 Packet Extraction Function
pub(crate) struct ExtractedPacket<'p> {
    packet_location: PacketLocation<'p>,
    packet_version_number: u8,
    packet_quality_indicator: PacketQualityIndicator,
}

#[cfg(test)]
mod test {
    use crate::function::SpacePacketAndEncapsulationPacket;
    use crate::function::managed_parameters::IdlePacket;
    use crate::function::managed_parameters::PacketTransferManagedParameters;
    use crate::function::packet_extraction_function::PacketExtractionFunctionError;
    use crate::function::packet_extraction_function::PacketExtractionOutput;
    use crate::function::packet_extraction_function::packet_extraction_function::PacketExtraction;
    use crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
    use crate::service::PacketQualityIndicator;
    use crate::service::test::global_virtual_channel_identifier;

    const VALID_PACKET_VERSION_NUMBERS: [u8; 2] = [0, 7];
    const SPACE_PACKET: [u8; 8] = [0x00, 0x01, 0xC0, 0x00, 0x00, 0x01, 0xAA, 0xBB];
    const IDLE_SPACE_PACKET: [u8; 7] = [0x07, 0xFF, 0xC0, 0x00, 0x00, 0x00, 0x00];
    const ENCAPSULATION_PACKET: [u8; 3] = [0xE9, 0x03, 0xCC];

    fn packet_transfer(incomplete_packets_required: bool) -> PacketTransferManagedParameters<'static> {
        PacketTransferManagedParameters { valid_packet_version_numbers: &VALID_PACKET_VERSION_NUMBERS, maximum_packet_length: 16, incomplete_packets_required, idle_packet: IdlePacket::SpacePacket }
    }

    fn packet_extraction_function(buffer: &mut [u8], incomplete_packets_required: bool) -> PacketExtractionFunction<'static, '_, SpacePacketAndEncapsulationPacket> {
        match PacketExtractionFunction::new(global_virtual_channel_identifier(1, 1), packet_transfer(incomplete_packets_required), SpacePacketAndEncapsulationPacket, buffer) {
            Ok(packet_extraction_function) => packet_extraction_function,
            Err(packet_extraction_function_error) => panic!("invalid packet extraction function: {:?}", packet_extraction_function_error),
        }
    }

    fn multiplexing_protocol_data_unit<'p>(buffer: &'p mut [u8; 32], multiplexing_protocol_data_unit_packet_zone: &[u8], first_header_pointer: u16) -> &'p [u8] {
        let multiplexing_protocol_data_unit_header_start = 0usize;
        let multiplexing_protocol_data_unit_header_end = multiplexing_protocol_data_unit_header_start + 2;
        let multiplexing_protocol_data_unit_packet_zone_start = multiplexing_protocol_data_unit_header_end;
        let multiplexing_protocol_data_unit_packet_zone_end = multiplexing_protocol_data_unit_packet_zone_start + multiplexing_protocol_data_unit_packet_zone.len();

        buffer[multiplexing_protocol_data_unit_header_start..multiplexing_protocol_data_unit_header_end].copy_from_slice(&first_header_pointer.to_be_bytes());
        buffer[multiplexing_protocol_data_unit_packet_zone_start..multiplexing_protocol_data_unit_packet_zone_end].copy_from_slice(multiplexing_protocol_data_unit_packet_zone);

        &buffer[multiplexing_protocol_data_unit_header_start..multiplexing_protocol_data_unit_packet_zone_end]
    }

    fn extraction<'p>(packet_extraction_function: &PacketExtractionFunction<'static, '_, SpacePacketAndEncapsulationPacket>, multiplexing_protocol_data_unit: &'p [u8], loss_flag: bool) -> PacketExtraction<'p> {
        match packet_extraction_function.extract(multiplexing_protocol_data_unit, loss_flag) {
            Ok(packet_extraction) => packet_extraction,
            Err(packet_extraction_function_error) => panic!("extract failed: {:?}", packet_extraction_function_error),
        }
    }

    fn complete(packet: &[u8]) -> Option<Result<PacketExtractionOutput<'_>, PacketExtractionFunctionError>> {
        Some(Ok(PacketExtractionOutput { packet, packet_version_number: packet[0] >> 5, packet_quality_indicator: PacketQualityIndicator::Complete }))
    }

    #[test]
    fn rejects_invalid_parameters() {
        let mut buffer = [0u8; 16];

        assert!(matches!(PacketExtractionFunction::new(global_virtual_channel_identifier(1, 1), packet_transfer(false), SpacePacketAndEncapsulationPacket, &mut buffer[..15]), Err(PacketExtractionFunctionError::InvalidBufferLength)));

        let packet_extraction_function = packet_extraction_function(&mut buffer, false);

        assert!(packet_extraction_function.matches(&global_virtual_channel_identifier(1, 1)));
        assert!(!packet_extraction_function.matches(&global_virtual_channel_identifier(1, 0)));
        assert_eq!(packet_extraction_function.global_virtual_channel_identifier(), global_virtual_channel_identifier(1, 1));
        assert!(matches!(packet_extraction_function.extract(&[0x00, 0x08, 0, 0, 0, 0, 0, 0, 0, 0], false), Err(PacketExtractionFunctionError::InvalidFirstHeaderPointer)));
        assert!(matches!(packet_extraction_function.extract(&[0x00], false), Err(PacketExtractionFunctionError::MultiplexingProtocolDataUnitError(_))));
    }

    #[test]
    fn extracts_packets() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, false);
        let mut transfer_frame_data_field = [0u8; 18];

        transfer_frame_data_field[0..8].copy_from_slice(&SPACE_PACKET);
        transfer_frame_data_field[8..15].copy_from_slice(&IDLE_SPACE_PACKET);
        transfer_frame_data_field[15..18].copy_from_slice(&ENCAPSULATION_PACKET);

        let mut multiplexing_protocol_data_unit_buffer_1 = [0u8; 32];
        let mut packet_extraction = extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_1, &transfer_frame_data_field, 0), false);

        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), complete(&ENCAPSULATION_PACKET));
        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), None);
    }

    #[test]
    fn reassembles_packets_across_transfer_frame_data_fields() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, false);
        let mut first = [0u8; 12];
        let mut second = [0u8; 12];

        first[0..8].copy_from_slice(&SPACE_PACKET);
        first[8..12].copy_from_slice(&SPACE_PACKET[0..4]);
        second[0..4].copy_from_slice(&SPACE_PACKET[4..8]);
        second[4..12].copy_from_slice(&SPACE_PACKET);

        let mut multiplexing_protocol_data_unit_buffer_2 = [0u8; 32];
        let mut packet_extraction = extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_2, &first, 0), false);

        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), None);

        let mut multiplexing_protocol_data_unit_buffer_3 = [0u8; 32];
        let mut packet_extraction = extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_3, &second, 4), false);

        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), None);
    }

    #[test]
    fn reassembles_packet_headers_across_transfer_frame_data_fields() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, false);

        let mut multiplexing_protocol_data_unit_buffer_4 = [0u8; 32];
        assert_eq!(packet_extraction_function.poll(&mut extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_4, &SPACE_PACKET[0..3], 0), false)), None);
        let mut multiplexing_protocol_data_unit_buffer_5 = [0u8; 32];
        assert_eq!(packet_extraction_function.poll(&mut extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_5, &SPACE_PACKET[3..6], 0xFFFF), false)), None);

        let mut multiplexing_protocol_data_unit_buffer_6 = [0u8; 32];
        let mut packet_extraction = extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_6, &SPACE_PACKET[6..8], 0xFFFF), false);

        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), None);
    }

    #[test]
    fn discards_only_idle_data() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, true);

        let mut multiplexing_protocol_data_unit_buffer_7 = [0u8; 32];
        assert_eq!(packet_extraction_function.poll(&mut extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_7, &[0x00; 8], 0xFFFE), false)), None);
        let mut multiplexing_protocol_data_unit_buffer_8 = [0u8; 32];
        assert_eq!(packet_extraction_function.poll(&mut extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_8, &SPACE_PACKET[0..4], 0), false)), None);

        let mut multiplexing_protocol_data_unit_buffer_9 = [0u8; 32];
        let mut packet_extraction = extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_9, &[0x00; 8], 0xFFFE), false);

        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), Some(Ok(PacketExtractionOutput { packet: &SPACE_PACKET[0..4], packet_version_number: 0, packet_quality_indicator: PacketQualityIndicator::Partial })));
        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), None);
    }

    #[test]
    fn discards_incomplete_packets_on_loss() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, false);
        let mut second = [0u8; 12];

        second[0..4].copy_from_slice(&SPACE_PACKET[4..8]);
        second[4..12].copy_from_slice(&SPACE_PACKET);

        let mut multiplexing_protocol_data_unit_buffer_10 = [0u8; 32];
        assert_eq!(packet_extraction_function.poll(&mut extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_10, &SPACE_PACKET[0..4], 0), false)), None);

        let mut multiplexing_protocol_data_unit_buffer_11 = [0u8; 32];
        let mut packet_extraction = extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_11, &second, 4), true);

        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), None);
    }

    #[test]
    fn delivers_incomplete_packets_on_loss() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, true);
        let mut second = [0u8; 12];

        second[0..4].copy_from_slice(&SPACE_PACKET[4..8]);
        second[4..12].copy_from_slice(&SPACE_PACKET);

        let mut multiplexing_protocol_data_unit_buffer_12 = [0u8; 32];
        assert_eq!(packet_extraction_function.poll(&mut extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_12, &SPACE_PACKET[0..4], 0), false)), None);

        let mut multiplexing_protocol_data_unit_buffer_13 = [0u8; 32];
        let mut packet_extraction = extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_13, &second, 4), true);

        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), Some(Ok(PacketExtractionOutput { packet: &SPACE_PACKET[0..4], packet_version_number: 0, packet_quality_indicator: PacketQualityIndicator::Partial })));
        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), None);
    }

    #[test]
    fn assumes_first_header_pointer_is_correct() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, false);
        let mut second = [0u8; 10];

        second[0..2].copy_from_slice(&SPACE_PACKET[4..6]);
        second[2..10].copy_from_slice(&SPACE_PACKET);

        let mut multiplexing_protocol_data_unit_buffer_14 = [0u8; 32];
        assert_eq!(packet_extraction_function.poll(&mut extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_14, &SPACE_PACKET[0..4], 0), false)), None);

        let mut multiplexing_protocol_data_unit_buffer_15 = [0u8; 32];
        let mut packet_extraction = extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_15, &second, 2), false);

        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), None);
    }

    #[test]
    fn rejects_invalid_packets() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, false);

        let mut multiplexing_protocol_data_unit_buffer_16 = [0u8; 32];
        let mut packet_extraction = extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_16, &[0x20, 0x00, 0x00, 0x00], 0), false);

        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), Some(Err(PacketExtractionFunctionError::InvalidPacketVersionNumber)));
        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), None);

        let mut multiplexing_protocol_data_unit_buffer_17 = [0u8; 32];
        let mut packet_extraction = extraction(&packet_extraction_function, multiplexing_protocol_data_unit(&mut multiplexing_protocol_data_unit_buffer_17, &[0x00, 0x01, 0xC0, 0x00, 0x00, 0x10, 0x00, 0x00], 0), false);

        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), Some(Err(PacketExtractionFunctionError::InvalidPacketLength)));
        assert_eq!(packet_extraction_function.poll(&mut packet_extraction), None);
    }
}
