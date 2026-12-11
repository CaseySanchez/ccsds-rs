pub use crate::function::packet_extraction_function::PacketExtractionFunctionError;
pub use crate::function::packet_extraction_function::PacketExtractionOutput;

use crate::function::PacketLengthField;
use crate::function::TransferFrameDataFieldIndication;
use crate::function::managed_parameters::PacketTransferManagedParameters;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::FIRST_HEADER_POINTER_NO_PACKET_START;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::FIRST_HEADER_POINTER_ONLY_IDLE_DATA;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::PacketQualityIndicator;

/// CCSDS 132.0-B-3 - 4.3.2 Packet Extraction Function
pub struct PacketExtractionFunction<'c, 'b, Length> {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    packet_transfer: PacketTransferManagedParameters<'c>,
    packet_length_field: Length,
    buffer: &'b mut [u8],
    length: usize,
}

impl<'c, 'b, Length: PacketLengthField> PacketExtractionFunction<'c, 'b, Length> {
    /// CCSDS 132.0-B-3 - 4.3.2 Packet Extraction Function
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, packet_transfer: PacketTransferManagedParameters<'c>, packet_length_field: Length, buffer: &'b mut [u8]) -> Result<Self, PacketExtractionFunctionError> {
        if buffer.len() < packet_transfer.maximum_packet_length {
            return Err(PacketExtractionFunctionError::InvalidBufferLength);
        }

        Ok(Self { global_virtual_channel_identifier, packet_transfer, packet_length_field, buffer, length: 0 })
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier == *global_virtual_channel_identifier
    }

    /// CCSDS 132.0-B-3 - 4.3.2.2 Packet Extraction Function
    pub fn extract<'f, 'p>(&'f mut self, transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'p>) -> Result<PacketExtraction<'f, 'c, 'b, 'p, Length>, PacketExtractionFunctionError> {
        if transfer_frame_data_field_indication.global_virtual_channel_identifier != self.global_virtual_channel_identifier {
            return Err(PacketExtractionFunctionError::InvalidGlobalVirtualChannelIdentifier);
        }

        let first_header_pointer = transfer_frame_data_field_indication.first_header_pointer;
        let transfer_frame_data_field_length = transfer_frame_data_field_indication.transfer_frame_data_field.len();

        let first_header_pointer = match first_header_pointer {
            FIRST_HEADER_POINTER_NO_PACKET_START | FIRST_HEADER_POINTER_ONLY_IDLE_DATA => None,
            first_header_pointer => {
                let first_header_pointer = usize::from(first_header_pointer);

                if first_header_pointer >= transfer_frame_data_field_length {
                    return Err(PacketExtractionFunctionError::InvalidFirstHeaderPointer);
                }

                Some(first_header_pointer)
            },
        };

        let only_idle_data = transfer_frame_data_field_indication.first_header_pointer == FIRST_HEADER_POINTER_ONLY_IDLE_DATA;

        Ok(PacketExtraction { packet_extraction_function: self, transfer_frame_data_field: transfer_frame_data_field_indication.transfer_frame_data_field, first_header_pointer, only_idle_data, loss_flag: transfer_frame_data_field_indication.loss_flag, offset: 0, continued: false })
    }

    /// CCSDS 132.0-B-3 - 4.3.2.5 Packet Extraction Function
    fn packet_version_number(octet: u8) -> u8 {
        let mut packet_version_number = 0u8;

        packet_version_number |= (octet & 0b1110_0000) >> 5;

        packet_version_number
    }

    /// CCSDS 132.0-B-3 - 4.3.2.2 Packet Extraction Function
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

    /// CCSDS 132.0-B-3 - 4.3.2.3 Packet Extraction Function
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

    /// CCSDS 132.0-B-3 - 4.3.2.5 Packet Extraction Function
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
}

/// CCSDS 132.0-B-3 - 4.3.2.2 Packet Extraction Function
pub struct PacketExtraction<'f, 'c, 'b, 'p, Length> {
    packet_extraction_function: &'f mut PacketExtractionFunction<'c, 'b, Length>,
    transfer_frame_data_field: &'p [u8],
    first_header_pointer: Option<usize>,
    only_idle_data: bool,
    loss_flag: bool,
    offset: usize,
    continued: bool,
}

impl<Length: PacketLengthField> PacketExtraction<'_, '_, '_, '_, Length> {
    /// CCSDS 132.0-B-3 - 4.3.2.2 Packet Extraction Function
    pub fn next_packet(&mut self) -> Option<Result<PacketExtractionOutput<'_>, PacketExtractionFunctionError>> {
        let transfer_frame_data_field_length = self.transfer_frame_data_field.len();

        if !self.continued {
            self.continued = true;

            let continuation_end = if self.only_idle_data { transfer_frame_data_field_length } else { self.first_header_pointer.unwrap_or(transfer_frame_data_field_length) };

            self.offset = continuation_end;

            if self.packet_extraction_function.length > 0 {
                let complete = if self.only_idle_data || self.loss_flag {
                    false
                } else {
                    let continuation_start = 0usize;

                    match self.packet_extraction_function.append(&self.transfer_frame_data_field[continuation_start..continuation_end]) {
                        Ok((_, complete)) => complete,
                        Err(packet_extraction_function_error) => {
                            self.packet_extraction_function.length = 0;

                            return Some(Err(packet_extraction_function_error));
                        },
                    }
                };

                if !complete && self.first_header_pointer.is_none() && !self.only_idle_data && !self.loss_flag {
                    return None;
                }

                let packet_end = self.packet_extraction_function.length;

                self.packet_extraction_function.length = 0;

                if complete || self.packet_extraction_function.packet_transfer.incomplete_packets_required {
                    let packet_start = 0usize;
                    let packet = &self.packet_extraction_function.buffer[packet_start..packet_end];

                    if !self.packet_extraction_function.idle_packet(packet) {
                        let packet_version_number = PacketExtractionFunction::<Length>::packet_version_number(packet[packet_start]);
                        let packet_quality_indicator = if complete { PacketQualityIndicator::Complete } else { PacketQualityIndicator::Partial };

                        return Some(Ok(PacketExtractionOutput { packet: &self.packet_extraction_function.buffer[packet_start..packet_end], packet_version_number, packet_quality_indicator }));
                    }
                }
            }
        }

        while self.offset < transfer_frame_data_field_length {
            let packet_start = self.offset;
            let remaining = &self.transfer_frame_data_field[packet_start..transfer_frame_data_field_length];

            let (required_length, complete) = match self.packet_extraction_function.required_length(remaining) {
                Ok(required_length) => required_length,
                Err(packet_extraction_function_error) => {
                    self.offset = transfer_frame_data_field_length;

                    return Some(Err(packet_extraction_function_error));
                },
            };

            if !complete || required_length > remaining.len() {
                self.offset = transfer_frame_data_field_length;

                if let Err(packet_extraction_function_error) = self.packet_extraction_function.append(remaining) {
                    self.packet_extraction_function.length = 0;

                    return Some(Err(packet_extraction_function_error));
                }

                return None;
            }

            let packet_end = packet_start + required_length;
            let packet = &self.transfer_frame_data_field[packet_start..packet_end];

            self.offset = packet_end;

            if !self.packet_extraction_function.idle_packet(packet) {
                let packet_version_number = PacketExtractionFunction::<Length>::packet_version_number(self.transfer_frame_data_field[packet_start]);

                return Some(Ok(PacketExtractionOutput { packet, packet_version_number, packet_quality_indicator: PacketQualityIndicator::Complete }));
            }
        }

        None
    }
}

#[cfg(test)]
mod test {
    use crate::function::SpacePacketAndEncapsulationPacket;
    use crate::function::TransferFrameDataFieldIndication;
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

    fn indication(transfer_frame_data_field: &[u8], first_header_pointer: u16, loss_flag: bool) -> TransferFrameDataFieldIndication<'_> {
        TransferFrameDataFieldIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), transfer_frame_data_field, first_header_pointer, loss_flag }
    }

    fn extraction<'f, 'b, 'p>(packet_extraction_function: &'f mut PacketExtractionFunction<'static, 'b, SpacePacketAndEncapsulationPacket>, transfer_frame_data_field: &'p [u8], first_header_pointer: u16, loss_flag: bool) -> PacketExtraction<'f, 'static, 'b, 'p, SpacePacketAndEncapsulationPacket> {
        match packet_extraction_function.extract(indication(transfer_frame_data_field, first_header_pointer, loss_flag)) {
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

        let mut packet_extraction_function = packet_extraction_function(&mut buffer, false);

        assert!(packet_extraction_function.matches(&global_virtual_channel_identifier(1, 1)));
        assert!(!packet_extraction_function.matches(&global_virtual_channel_identifier(1, 0)));
        assert!(matches!(packet_extraction_function.extract(indication(&[0u8; 8], 8, false)), Err(PacketExtractionFunctionError::InvalidFirstHeaderPointer)));
        assert!(matches!(packet_extraction_function.extract(TransferFrameDataFieldIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), ..indication(&[0u8; 8], 0, false) }), Err(PacketExtractionFunctionError::InvalidGlobalVirtualChannelIdentifier)));
    }

    #[test]
    fn extracts_packets() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, false);
        let mut transfer_frame_data_field = [0u8; 18];

        transfer_frame_data_field[0..8].copy_from_slice(&SPACE_PACKET);
        transfer_frame_data_field[8..15].copy_from_slice(&IDLE_SPACE_PACKET);
        transfer_frame_data_field[15..18].copy_from_slice(&ENCAPSULATION_PACKET);

        let mut packet_extraction = extraction(&mut packet_extraction_function, &transfer_frame_data_field, 0, false);

        assert_eq!(packet_extraction.next_packet(), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction.next_packet(), complete(&ENCAPSULATION_PACKET));
        assert_eq!(packet_extraction.next_packet(), None);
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

        let mut packet_extraction = extraction(&mut packet_extraction_function, &first, 0, false);

        assert_eq!(packet_extraction.next_packet(), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction.next_packet(), None);

        let mut packet_extraction = extraction(&mut packet_extraction_function, &second, 4, false);

        assert_eq!(packet_extraction.next_packet(), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction.next_packet(), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction.next_packet(), None);
    }

    #[test]
    fn reassembles_packet_headers_across_transfer_frame_data_fields() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, false);

        assert_eq!(extraction(&mut packet_extraction_function, &SPACE_PACKET[0..3], 0, false).next_packet(), None);
        assert_eq!(extraction(&mut packet_extraction_function, &SPACE_PACKET[3..6], 0x7FF, false).next_packet(), None);

        let mut packet_extraction = extraction(&mut packet_extraction_function, &SPACE_PACKET[6..8], 0x7FF, false);

        assert_eq!(packet_extraction.next_packet(), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction.next_packet(), None);
    }

    #[test]
    fn discards_only_idle_data() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, true);

        assert_eq!(extraction(&mut packet_extraction_function, &[0x00; 8], 0x7FE, false).next_packet(), None);
        assert_eq!(extraction(&mut packet_extraction_function, &SPACE_PACKET[0..4], 0, false).next_packet(), None);

        let mut packet_extraction = extraction(&mut packet_extraction_function, &[0x00; 8], 0x7FE, false);

        assert_eq!(packet_extraction.next_packet(), Some(Ok(PacketExtractionOutput { packet: &SPACE_PACKET[0..4], packet_version_number: 0, packet_quality_indicator: PacketQualityIndicator::Partial })));
        assert_eq!(packet_extraction.next_packet(), None);
    }

    #[test]
    fn discards_incomplete_packets_on_loss() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, false);
        let mut second = [0u8; 12];

        second[0..4].copy_from_slice(&SPACE_PACKET[4..8]);
        second[4..12].copy_from_slice(&SPACE_PACKET);

        assert_eq!(extraction(&mut packet_extraction_function, &SPACE_PACKET[0..4], 0, false).next_packet(), None);

        let mut packet_extraction = extraction(&mut packet_extraction_function, &second, 4, true);

        assert_eq!(packet_extraction.next_packet(), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction.next_packet(), None);
    }

    #[test]
    fn delivers_incomplete_packets_on_loss() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, true);
        let mut second = [0u8; 12];

        second[0..4].copy_from_slice(&SPACE_PACKET[4..8]);
        second[4..12].copy_from_slice(&SPACE_PACKET);

        assert_eq!(extraction(&mut packet_extraction_function, &SPACE_PACKET[0..4], 0, false).next_packet(), None);

        let mut packet_extraction = extraction(&mut packet_extraction_function, &second, 4, true);

        assert_eq!(packet_extraction.next_packet(), Some(Ok(PacketExtractionOutput { packet: &SPACE_PACKET[0..4], packet_version_number: 0, packet_quality_indicator: PacketQualityIndicator::Partial })));
        assert_eq!(packet_extraction.next_packet(), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction.next_packet(), None);
    }

    #[test]
    fn assumes_first_header_pointer_is_correct() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, false);
        let mut second = [0u8; 10];

        second[0..2].copy_from_slice(&SPACE_PACKET[4..6]);
        second[2..10].copy_from_slice(&SPACE_PACKET);

        assert_eq!(extraction(&mut packet_extraction_function, &SPACE_PACKET[0..4], 0, false).next_packet(), None);

        let mut packet_extraction = extraction(&mut packet_extraction_function, &second, 2, false);

        assert_eq!(packet_extraction.next_packet(), complete(&SPACE_PACKET));
        assert_eq!(packet_extraction.next_packet(), None);
    }

    #[test]
    fn rejects_invalid_packets() {
        let mut buffer = [0u8; 16];
        let mut packet_extraction_function = packet_extraction_function(&mut buffer, false);

        let mut packet_extraction = extraction(&mut packet_extraction_function, &[0x20, 0x00, 0x00, 0x00], 0, false);

        assert_eq!(packet_extraction.next_packet(), Some(Err(PacketExtractionFunctionError::InvalidPacketVersionNumber)));
        assert_eq!(packet_extraction.next_packet(), None);

        let mut packet_extraction = extraction(&mut packet_extraction_function, &[0x00, 0x01, 0xC0, 0x00, 0x00, 0x10, 0x00, 0x00], 0, false);

        assert_eq!(packet_extraction.next_packet(), Some(Err(PacketExtractionFunctionError::InvalidPacketLength)));
        assert_eq!(packet_extraction.next_packet(), None);
    }
}
