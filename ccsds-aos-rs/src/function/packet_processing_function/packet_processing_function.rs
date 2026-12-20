pub use crate::function::packet_processing_function::PacketProcessingFunctionError;

use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE;
use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET;
use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::packet_header_mut::PacketHeaderMut;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::PacketVersionNumber;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_identification::APPLICATION_PROCESS_IDENTIFIER_IDLE;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_primary_header_mut::PacketPrimaryHeaderMut;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::SequenceFlags;

use crate::function::managed_parameters::IdlePacket;
use crate::function::managed_parameters::PacketTransferManagedParameters;
use crate::function::packet_processing_function::SPACE_PACKET_IDLE_PACKET_MINIMUM_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::FIRST_HEADER_POINTER_NO_PACKET_START;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::FIRST_HEADER_POINTER_ONLY_IDLE_DATA;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::multiplexing_protocol_data_unit_header_mut::MultiplexingProtocolDataUnitHeaderMut;
use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 732.0-B-5 - 4.2.2 Packet Processing Function
pub struct PacketProcessingFunction<'c, 'b> {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    packet_transfer: PacketTransferManagedParameters<'c>,
    idle_pattern: &'c [u8],
    buffer: &'b mut [u8],
    length: usize,
    first_header_pointer: Option<u16>,
    released: bool,
    remainder: [u8; SPACE_PACKET_IDLE_PACKET_MINIMUM_LENGTH],
    remainder_length: usize,
}

impl<'c, 'b> PacketProcessingFunction<'c, 'b> {
    /// CCSDS 732.0-B-5 - 4.2.2 Packet Processing Function
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, packet_transfer: PacketTransferManagedParameters<'c>, idle_pattern: &'c [u8], buffer: &'b mut [u8]) -> Result<Self, PacketProcessingFunctionError> {
        if buffer.len() <= MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH || buffer.len() > MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH + usize::from(FIRST_HEADER_POINTER_ONLY_IDLE_DATA) {
            return Err(PacketProcessingFunctionError::InvalidMultiplexingProtocolDataUnitLength);
        }

        if idle_pattern.is_empty() {
            return Err(PacketProcessingFunctionError::InvalidIdlePattern);
        }

        Ok(Self {
            global_virtual_channel_identifier,
            packet_transfer,
            idle_pattern,
            buffer,
            length: 0,
            first_header_pointer: None,
            released: false,
            remainder: [0u8; SPACE_PACKET_IDLE_PACKET_MINIMUM_LENGTH],
            remainder_length: 0,
        })
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier == *global_virtual_channel_identifier
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn global_virtual_channel_identifier(&self) -> GlobalVirtualChannelIdentifier {
        self.global_virtual_channel_identifier
    }

    /// CCSDS 732.0-B-5 - 4.2.2.5 Packet Processing Function
    pub fn is_empty(&self) -> bool {
        (self.released || self.length == 0) && self.remainder_length == 0
    }

    /// CCSDS 732.0-B-5 - 4.2.2.2 Packet Processing Function
    pub fn process<'f, 'p>(&'f mut self, packet_version_number: u8, packet: &'p [u8]) -> Result<PacketProcessing<'f, 'c, 'b, 'p>, PacketProcessingFunctionError> {
        if !self.packet_transfer.valid_packet_version_numbers.contains(&packet_version_number) {
            return Err(PacketProcessingFunctionError::InvalidPacketVersionNumber);
        }

        if packet.is_empty() || packet.len() > self.packet_transfer.maximum_packet_length {
            return Err(PacketProcessingFunctionError::InvalidPacketLength);
        }

        Ok(PacketProcessing { packet_processing_function: self, packet, packet_offset: 0 })
    }

    /// CCSDS 732.0-B-5 - 4.2.2.5 Packet Processing Function
    pub fn release(&mut self) -> Result<&[u8], PacketProcessingFunctionError> {
        self.restart();

        if self.length == 0 {
            let multiplexing_protocol_data_unit_packet_zone_start = MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
            let multiplexing_protocol_data_unit_packet_zone_end = self.buffer.len();

            for (index, octet) in self.buffer[multiplexing_protocol_data_unit_packet_zone_start..multiplexing_protocol_data_unit_packet_zone_end].iter_mut().enumerate() {
                *octet = self.idle_pattern[index % self.idle_pattern.len()];
            }

            self.first_header_pointer = Some(FIRST_HEADER_POINTER_ONLY_IDLE_DATA);
        } else {
            let idle_packet_start = self.length;
            let idle_packet_length = self.packet_zone_length() - idle_packet_start;

            let written = match self.packet_transfer.idle_packet {
                IdlePacket::SpacePacket => self.space_packet_idle_packet(idle_packet_start, idle_packet_length),
                IdlePacket::EncapsulationPacket => self.encapsulation_packet_idle_packets(idle_packet_start),
            };

            if let Err(packet_processing_function_error) = written {
                return Err(packet_processing_function_error);
            }

            if self.first_header_pointer.is_none() {
                self.first_header_pointer = u16::try_from(idle_packet_start).ok();
            }
        }

        self.length = self.packet_zone_length();
        self.released = true;

        Ok(self.multiplexing_protocol_data_unit())
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.3 M_PDU Packet Zone
    fn packet_zone_length(&self) -> usize {
        self.buffer.len() - MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH
    }

    /// CCSDS 732.0-B-5 - 4.2.2.2 Packet Processing Function
    fn restart(&mut self) {
        if self.released {
            self.length = 0;
            self.first_header_pointer = None;
            self.released = false;
        }

        let copied_length = self.remainder_length.min(self.packet_zone_length() - self.length);
        let buffer_start = MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH + self.length;
        let buffer_end = buffer_start + copied_length;
        let remainder_start = 0usize;
        let remainder_end = remainder_start + copied_length;
        let remaining_start = remainder_end;
        let remaining_end = self.remainder_length;

        self.buffer[buffer_start..buffer_end].copy_from_slice(&self.remainder[remainder_start..remainder_end]);
        self.remainder.copy_within(remaining_start..remaining_end, remainder_start);
        self.remainder_length -= copied_length;
        self.length += copied_length;
    }

    /// CCSDS 732.0-B-5 - 4.2.2.4 Packet Processing Function
    fn multiplexing_protocol_data_unit(&mut self) -> &[u8] {
        let first_header_pointer = self.first_header_pointer.unwrap_or(FIRST_HEADER_POINTER_NO_PACKET_START);

        match MultiplexingProtocolDataUnitHeaderMut::new(&mut self.buffer[..MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH]) {
            Ok(mut multiplexing_protocol_data_unit_header) => multiplexing_protocol_data_unit_header.set_first_header_pointer(first_header_pointer),
            Err(_) => unreachable!("multiplexing protocol data unit length is validated in new"),
        }

        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.2.2.5 Packet Processing Function
    fn space_packet_idle_packet(&mut self, idle_packet_start: usize, idle_packet_length: usize) -> Result<(), PacketProcessingFunctionError> {
        let idle_packet_length = idle_packet_length.max(SPACE_PACKET_IDLE_PACKET_MINIMUM_LENGTH);
        let mut packet_primary_header_buffer = [0u8; PACKET_PRIMARY_HEADER_LENGTH];

        let mut packet_primary_header = match PacketPrimaryHeaderMut::new(&mut packet_primary_header_buffer) {
            Ok(packet_primary_header) => packet_primary_header,
            Err(packet_primary_header_error) => return Err(PacketProcessingFunctionError::PacketPrimaryHeaderError(packet_primary_header_error)),
        };

        if let Err(packet_primary_header_error) = packet_primary_header.set_packet_version_number(PacketVersionNumber::Version1) {
            return Err(PacketProcessingFunctionError::PacketPrimaryHeaderError(packet_primary_header_error));
        }

        if let Err(packet_identification_error) = packet_primary_header.packet_identification_mut().set_application_process_identifier(APPLICATION_PROCESS_IDENTIFIER_IDLE) {
            return Err(PacketProcessingFunctionError::PacketIdentificationError(packet_identification_error));
        }

        packet_primary_header.packet_sequence_control_mut().set_sequence_flags(SequenceFlags::Unsegmented);

        let packet_data_length = idle_packet_length - PACKET_PRIMARY_HEADER_LENGTH - 1;

        let packet_data_length = match u16::try_from(packet_data_length) {
            Ok(packet_data_length) => packet_data_length,
            Err(_) => return Err(PacketProcessingFunctionError::InvalidPacketLength),
        };

        packet_primary_header.set_packet_data_length(packet_data_length);

        let packet_zone_length = self.packet_zone_length();

        for index in 0..idle_packet_length {
            let idle_octet = match packet_primary_header_buffer.get(index) {
                Some(octet) => *octet,
                None => 0,
            };

            let position = idle_packet_start + index;

            if position < packet_zone_length {
                self.buffer[MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH + position] = idle_octet;
            } else {
                self.remainder[self.remainder_length] = idle_octet;
                self.remainder_length += 1;
            }
        }

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.2.2.5 Packet Processing Function
    fn encapsulation_packet_idle_packets(&mut self, idle_packet_start: usize) -> Result<(), PacketProcessingFunctionError> {
        for position in idle_packet_start..self.packet_zone_length() {
            let mut packet_header_buffer = [0u8; 1];

            let mut packet_header = match PacketHeaderMut::new(&mut packet_header_buffer) {
                Ok(packet_header) => packet_header,
                Err(packet_header_error) => return Err(PacketProcessingFunctionError::PacketHeaderError(packet_header_error)),
            };

            if let Err(packet_header_error) = packet_header.set_packet_version_number(PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET) {
                return Err(PacketProcessingFunctionError::PacketHeaderError(packet_header_error));
            }

            if let Err(packet_header_error) = packet_header.set_encapsulation_protocol_identifier(ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE) {
                return Err(PacketProcessingFunctionError::PacketHeaderError(packet_header_error));
            }

            if let Err(packet_header_error) = packet_header.set_length_of_length(LengthOfLength::Absent) {
                return Err(PacketProcessingFunctionError::PacketHeaderError(packet_header_error));
            }

            self.buffer[MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH + position] = packet_header_buffer[0];
        }

        Ok(())
    }
}

/// CCSDS 732.0-B-5 - 4.2.2.2 Packet Processing Function
pub struct PacketProcessing<'f, 'c, 'b, 'p> {
    packet_processing_function: &'f mut PacketProcessingFunction<'c, 'b>,
    packet: &'p [u8],
    packet_offset: usize,
}

impl PacketProcessing<'_, '_, '_, '_> {
    /// CCSDS 732.0-B-5 - 4.2.2.2 Packet Processing Function
    pub fn next_multiplexing_protocol_data_unit(&mut self) -> Option<&[u8]> {
        let packet_processing_function = &mut *self.packet_processing_function;

        packet_processing_function.restart();

        let packet_zone_length = packet_processing_function.packet_zone_length();

        while packet_processing_function.length < packet_zone_length && self.packet_offset < self.packet.len() {
            if self.packet_offset == 0 && packet_processing_function.first_header_pointer.is_none() {
                packet_processing_function.first_header_pointer = u16::try_from(packet_processing_function.length).ok();
            }

            let copied_length = (packet_zone_length - packet_processing_function.length).min(self.packet.len() - self.packet_offset);
            let buffer_start = MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH + packet_processing_function.length;
            let buffer_end = buffer_start + copied_length;
            let packet_start = self.packet_offset;
            let packet_end = packet_start + copied_length;

            packet_processing_function.buffer[buffer_start..buffer_end].copy_from_slice(&self.packet[packet_start..packet_end]);
            packet_processing_function.length += copied_length;
            self.packet_offset = packet_end;
        }

        if packet_processing_function.length < packet_zone_length {
            return None;
        }

        packet_processing_function.released = true;

        Some(packet_processing_function.multiplexing_protocol_data_unit())
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::IdlePacket;
    use crate::function::managed_parameters::PacketTransferManagedParameters;
    use crate::function::packet_processing_function::PacketProcessingFunctionError;
    use crate::function::packet_processing_function::packet_processing_function::PacketProcessingFunction;
    use crate::service::test::global_virtual_channel_identifier;

    const VALID_PACKET_VERSION_NUMBERS: [u8; 2] = [0, 7];
    const IDLE_PATTERN: [u8; 2] = [0x55, 0xAA];

    fn packet_transfer(idle_packet: IdlePacket) -> PacketTransferManagedParameters<'static> {
        PacketTransferManagedParameters { valid_packet_version_numbers: &VALID_PACKET_VERSION_NUMBERS, maximum_packet_length: 16, incomplete_packets_required: false, idle_packet }
    }

    fn packet_processing_function(buffer: &mut [u8], idle_packet: IdlePacket) -> PacketProcessingFunction<'static, '_> {
        match PacketProcessingFunction::new(global_virtual_channel_identifier(1, 1), packet_transfer(idle_packet), &IDLE_PATTERN, buffer) {
            Ok(packet_processing_function) => packet_processing_function,
            Err(packet_processing_function_error) => panic!("invalid packet processing function: {:?}", packet_processing_function_error),
        }
    }

    #[test]
    fn concatenates_packets() {
        let mut buffer = [0u8; 10];
        let mut packet_processing_function = packet_processing_function(&mut buffer, IdlePacket::SpacePacket);

        match packet_processing_function.process(0, &[0xA0; 3]) {
            Ok(mut packet_processing) => assert!(packet_processing.next_multiplexing_protocol_data_unit().is_none()),
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }

        match packet_processing_function.process(0, &[0xB0; 5]) {
            Ok(mut packet_processing) => {
                assert_eq!(packet_processing.next_multiplexing_protocol_data_unit(), Some(&[0x00, 0x00, 0xA0, 0xA0, 0xA0, 0xB0, 0xB0, 0xB0, 0xB0, 0xB0][..]));
                assert!(packet_processing.next_multiplexing_protocol_data_unit().is_none());
            },
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }
    }

    #[test]
    fn splits_packets_across_multiplexing_protocol_data_units() {
        let mut buffer = [0u8; 6];
        let mut packet_processing_function = packet_processing_function(&mut buffer, IdlePacket::SpacePacket);

        match packet_processing_function.process(0, &[0xA0; 2]) {
            Ok(mut packet_processing) => assert!(packet_processing.next_multiplexing_protocol_data_unit().is_none()),
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }

        match packet_processing_function.process(0, &[0xB0, 0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8]) {
            Ok(mut packet_processing) => {
                assert_eq!(packet_processing.next_multiplexing_protocol_data_unit(), Some(&[0x00, 0x00, 0xA0, 0xA0, 0xB0, 0xB1][..]));
                assert_eq!(packet_processing.next_multiplexing_protocol_data_unit(), Some(&[0xFF, 0xFF, 0xB2, 0xB3, 0xB4, 0xB5][..]));
                assert!(packet_processing.next_multiplexing_protocol_data_unit().is_none());
            },
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }

        match packet_processing_function.process(0, &[0xC0]) {
            Ok(mut packet_processing) => assert_eq!(packet_processing.next_multiplexing_protocol_data_unit(), Some(&[0x00, 0x03, 0xB6, 0xB7, 0xB8, 0xC0][..])),
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }
    }

    #[test]
    fn completes_multiplexing_protocol_data_unit_with_space_packet_idle_packet() {
        let mut buffer = [0u8; 12];
        let mut packet_processing_function = packet_processing_function(&mut buffer, IdlePacket::SpacePacket);

        match packet_processing_function.process(0, &[0xA0; 2]) {
            Ok(mut packet_processing) => assert!(packet_processing.next_multiplexing_protocol_data_unit().is_none()),
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }

        assert_eq!(packet_processing_function.release(), Ok(&[0x00, 0x00, 0xA0, 0xA0, 0x07, 0xFF, 0xC0, 0x00, 0x00, 0x01, 0x00, 0x00][..]));
    }

    #[test]
    fn generates_only_idle_data_multiplexing_protocol_data_unit() {
        let mut buffer = [0u8; 7];
        let mut packet_processing_function = packet_processing_function(&mut buffer, IdlePacket::SpacePacket);

        assert!(packet_processing_function.is_empty());
        assert_eq!(packet_processing_function.release(), Ok(&[0xFF, 0xFE, 0x55, 0xAA, 0x55, 0xAA, 0x55][..]));
        assert_eq!(packet_processing_function.release(), Ok(&[0xFF, 0xFE, 0x55, 0xAA, 0x55, 0xAA, 0x55][..]));
    }

    #[test]
    fn spills_space_packet_idle_packet_into_next_multiplexing_protocol_data_unit() {
        let mut buffer = [0u8; 8];
        let mut packet_processing_function = packet_processing_function(&mut buffer, IdlePacket::SpacePacket);

        match packet_processing_function.process(0, &[0xA0; 2]) {
            Ok(mut packet_processing) => assert!(packet_processing.next_multiplexing_protocol_data_unit().is_none()),
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }

        assert!(!packet_processing_function.is_empty());
        assert_eq!(packet_processing_function.release(), Ok(&[0x00, 0x00, 0xA0, 0xA0, 0x07, 0xFF, 0xC0, 0x00][..]));
        assert!(!packet_processing_function.is_empty());

        match packet_processing_function.process(0, &[0xB0; 3]) {
            Ok(mut packet_processing) => assert_eq!(packet_processing.next_multiplexing_protocol_data_unit(), Some(&[0x00, 0x03, 0x00, 0x00, 0x00, 0xB0, 0xB0, 0xB0][..])),
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }
    }

    #[test]
    fn completes_multiplexing_protocol_data_unit_with_encapsulation_idle_packets() {
        let mut buffer = [0u8; 6];
        let mut packet_processing_function = packet_processing_function(&mut buffer, IdlePacket::EncapsulationPacket);

        match packet_processing_function.process(7, &[0xE0]) {
            Ok(mut packet_processing) => assert!(packet_processing.next_multiplexing_protocol_data_unit().is_none()),
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }

        assert_eq!(packet_processing_function.release(), Ok(&[0x00, 0x00, 0xE0, 0xE0, 0xE0, 0xE0][..]));
    }

    #[test]
    fn rejects_invalid_packets() {
        let mut buffer = [0u8; 6];
        let mut packet_processing_function = packet_processing_function(&mut buffer, IdlePacket::SpacePacket);

        assert!(matches!(packet_processing_function.process(1, &[0u8; 2]), Err(PacketProcessingFunctionError::InvalidPacketVersionNumber)));
        assert!(matches!(packet_processing_function.process(0, &[]), Err(PacketProcessingFunctionError::InvalidPacketLength)));
        assert!(matches!(packet_processing_function.process(0, &[0u8; 17]), Err(PacketProcessingFunctionError::InvalidPacketLength)));
        assert!(packet_processing_function.matches(&global_virtual_channel_identifier(1, 1)));
        assert!(!packet_processing_function.matches(&global_virtual_channel_identifier(1, 2)));
        assert_eq!(packet_processing_function.global_virtual_channel_identifier(), global_virtual_channel_identifier(1, 1));
    }

    #[test]
    fn rejects_invalid_construction() {
        assert!(matches!(PacketProcessingFunction::new(global_virtual_channel_identifier(1, 1), packet_transfer(IdlePacket::SpacePacket), &IDLE_PATTERN, &mut [0u8; 2]), Err(PacketProcessingFunctionError::InvalidMultiplexingProtocolDataUnitLength)));
        assert!(matches!(PacketProcessingFunction::new(global_virtual_channel_identifier(1, 1), packet_transfer(IdlePacket::SpacePacket), &IDLE_PATTERN, &mut [0u8; 0x1_0001]), Err(PacketProcessingFunctionError::InvalidMultiplexingProtocolDataUnitLength)));
        assert!(PacketProcessingFunction::new(global_virtual_channel_identifier(1, 1), packet_transfer(IdlePacket::SpacePacket), &IDLE_PATTERN, &mut [0u8; 0x1_0000]).is_ok());
        assert!(matches!(PacketProcessingFunction::new(global_virtual_channel_identifier(1, 1), packet_transfer(IdlePacket::SpacePacket), &[], &mut [0u8; 4]), Err(PacketProcessingFunctionError::InvalidIdlePattern)));
    }
}
