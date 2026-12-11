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

use crate::function::TransferFrameDataFieldRequest;
use crate::function::managed_parameters::IdlePacket;
use crate::function::managed_parameters::PacketTransferManagedParameters;
use crate::function::packet_processing_function::SPACE_PACKET_IDLE_PACKET_MINIMUM_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::FIRST_HEADER_POINTER_NO_PACKET_START;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::FIRST_HEADER_POINTER_ONLY_IDLE_DATA;
use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 132.0-B-3 - 4.2.2 Packet Processing Function
pub struct PacketProcessingFunction<'c, 'b> {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    packet_transfer: PacketTransferManagedParameters<'c>,
    buffer: &'b mut [u8],
    length: usize,
    first_header_pointer: Option<u16>,
    released: bool,
    remainder: [u8; SPACE_PACKET_IDLE_PACKET_MINIMUM_LENGTH],
    remainder_length: usize,
}

impl<'c, 'b> PacketProcessingFunction<'c, 'b> {
    /// CCSDS 132.0-B-3 - 4.2.2 Packet Processing Function
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, packet_transfer: PacketTransferManagedParameters<'c>, buffer: &'b mut [u8]) -> Result<Self, PacketProcessingFunctionError> {
        if buffer.is_empty() || buffer.len() > usize::from(FIRST_HEADER_POINTER_ONLY_IDLE_DATA) {
            return Err(PacketProcessingFunctionError::InvalidTransferFrameDataFieldLength);
        }

        Ok(Self {
            global_virtual_channel_identifier,
            packet_transfer,
            buffer,
            length: 0,
            first_header_pointer: None,
            released: false,
            remainder: [0u8; SPACE_PACKET_IDLE_PACKET_MINIMUM_LENGTH],
            remainder_length: 0,
        })
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier == *global_virtual_channel_identifier
    }

    /// CCSDS 132.0-B-3 - 4.2.2.2 Packet Processing Function
    pub fn process<'f, 'p>(&'f mut self, packet_version_number: u8, packet: &'p [u8]) -> Result<PacketProcessing<'f, 'c, 'b, 'p>, PacketProcessingFunctionError> {
        if !self.packet_transfer.valid_packet_version_numbers.contains(&packet_version_number) {
            return Err(PacketProcessingFunctionError::InvalidPacketVersionNumber);
        }

        if packet.is_empty() || packet.len() > self.packet_transfer.maximum_packet_length {
            return Err(PacketProcessingFunctionError::InvalidPacketLength);
        }

        Ok(PacketProcessing { packet_processing_function: self, packet, packet_offset: 0 })
    }

    /// CCSDS 132.0-B-3 - 4.2.2.5 Packet Processing Function
    pub fn release(&mut self) -> Result<Option<TransferFrameDataFieldRequest<'_>>, PacketProcessingFunctionError> {
        self.restart();

        if self.length == 0 {
            return Ok(None);
        }

        let idle_packet_start = self.length;
        let idle_packet_length = self.buffer.len() - idle_packet_start;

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

        self.length = self.buffer.len();
        self.released = true;

        Ok(Some(self.transfer_frame_data_field_request()))
    }

    /// CCSDS 132.0-B-3 - 4.2.2.2 Packet Processing Function
    fn restart(&mut self) {
        if self.released {
            self.length = 0;
            self.first_header_pointer = None;
            self.released = false;
        }

        let copied_length = self.remainder_length.min(self.buffer.len() - self.length);
        let buffer_start = self.length;
        let buffer_end = buffer_start + copied_length;
        let remainder_start = 0usize;
        let remainder_end = remainder_start + copied_length;
        let remaining_start = remainder_end;
        let remaining_end = self.remainder_length;

        self.buffer[buffer_start..buffer_end].copy_from_slice(&self.remainder[remainder_start..remainder_end]);
        self.remainder.copy_within(remaining_start..remaining_end, remainder_start);
        self.remainder_length -= copied_length;
        self.length = buffer_end;
    }

    /// CCSDS 132.0-B-3 - 4.2.2.4 Packet Processing Function
    fn transfer_frame_data_field_request(&self) -> TransferFrameDataFieldRequest<'_> {
        TransferFrameDataFieldRequest {
            global_virtual_channel_identifier: self.global_virtual_channel_identifier,
            transfer_frame_data_field: self.buffer,
            first_header_pointer: self.first_header_pointer.unwrap_or(FIRST_HEADER_POINTER_NO_PACKET_START),
        }
    }

    /// CCSDS 132.0-B-3 - 4.2.2.5 Packet Processing Function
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

        for index in 0..idle_packet_length {
            let idle_octet = match packet_primary_header_buffer.get(index) {
                Some(octet) => *octet,
                None => 0,
            };

            let position = idle_packet_start + index;

            if position < self.buffer.len() {
                self.buffer[position] = idle_octet;
            } else {
                self.remainder[self.remainder_length] = idle_octet;
                self.remainder_length += 1;
            }
        }

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.2.2.5 Packet Processing Function
    fn encapsulation_packet_idle_packets(&mut self, idle_packet_start: usize) -> Result<(), PacketProcessingFunctionError> {
        for position in idle_packet_start..self.buffer.len() {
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

            self.buffer[position] = packet_header_buffer[0];
        }

        Ok(())
    }
}

/// CCSDS 132.0-B-3 - 4.2.2.2 Packet Processing Function
pub struct PacketProcessing<'f, 'c, 'b, 'p> {
    packet_processing_function: &'f mut PacketProcessingFunction<'c, 'b>,
    packet: &'p [u8],
    packet_offset: usize,
}

impl PacketProcessing<'_, '_, '_, '_> {
    /// CCSDS 132.0-B-3 - 4.2.2.2 Packet Processing Function
    pub fn next_transfer_frame_data_field(&mut self) -> Option<TransferFrameDataFieldRequest<'_>> {
        let packet_processing_function = &mut *self.packet_processing_function;

        packet_processing_function.restart();

        while packet_processing_function.length < packet_processing_function.buffer.len() && self.packet_offset < self.packet.len() {
            if self.packet_offset == 0 && packet_processing_function.first_header_pointer.is_none() {
                packet_processing_function.first_header_pointer = u16::try_from(packet_processing_function.length).ok();
            }

            let copied_length = (packet_processing_function.buffer.len() - packet_processing_function.length).min(self.packet.len() - self.packet_offset);
            let buffer_start = packet_processing_function.length;
            let buffer_end = buffer_start + copied_length;
            let packet_start = self.packet_offset;
            let packet_end = packet_start + copied_length;

            packet_processing_function.buffer[buffer_start..buffer_end].copy_from_slice(&self.packet[packet_start..packet_end]);
            packet_processing_function.length = buffer_end;
            self.packet_offset = packet_end;
        }

        if packet_processing_function.length < packet_processing_function.buffer.len() {
            return None;
        }

        packet_processing_function.released = true;

        Some(packet_processing_function.transfer_frame_data_field_request())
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

    fn packet_transfer(idle_packet: IdlePacket) -> PacketTransferManagedParameters<'static> {
        PacketTransferManagedParameters { valid_packet_version_numbers: &VALID_PACKET_VERSION_NUMBERS, maximum_packet_length: 16, incomplete_packets_required: false, idle_packet }
    }

    fn packet_processing_function(buffer: &mut [u8], idle_packet: IdlePacket) -> PacketProcessingFunction<'static, '_> {
        match PacketProcessingFunction::new(global_virtual_channel_identifier(1, 1), packet_transfer(idle_packet), buffer) {
            Ok(packet_processing_function) => packet_processing_function,
            Err(packet_processing_function_error) => panic!("invalid packet processing function: {:?}", packet_processing_function_error),
        }
    }

    #[test]
    fn concatenates_packets() {
        let mut buffer = [0u8; 8];
        let mut packet_processing_function = packet_processing_function(&mut buffer, IdlePacket::SpacePacket);

        match packet_processing_function.process(0, &[0xA0; 3]) {
            Ok(mut packet_processing) => assert!(packet_processing.next_transfer_frame_data_field().is_none()),
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }

        match packet_processing_function.process(0, &[0xB0; 5]) {
            Ok(mut packet_processing) => {
                match packet_processing.next_transfer_frame_data_field() {
                    Some(transfer_frame_data_field_request) => {
                        assert_eq!(transfer_frame_data_field_request.first_header_pointer, 0);
                        assert_eq!(transfer_frame_data_field_request.transfer_frame_data_field, &[0xA0, 0xA0, 0xA0, 0xB0, 0xB0, 0xB0, 0xB0, 0xB0]);
                        assert_eq!(transfer_frame_data_field_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 1));
                    },
                    None => panic!("missing transfer frame data field"),
                }

                assert!(packet_processing.next_transfer_frame_data_field().is_none());
            },
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }
    }

    #[test]
    fn splits_packets_across_data_fields() {
        let mut buffer = [0u8; 4];
        let mut packet_processing_function = packet_processing_function(&mut buffer, IdlePacket::SpacePacket);

        match packet_processing_function.process(0, &[0xA0; 2]) {
            Ok(mut packet_processing) => assert!(packet_processing.next_transfer_frame_data_field().is_none()),
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }

        match packet_processing_function.process(0, &[0xB0, 0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8]) {
            Ok(mut packet_processing) => {
                match packet_processing.next_transfer_frame_data_field() {
                    Some(transfer_frame_data_field_request) => {
                        assert_eq!(transfer_frame_data_field_request.first_header_pointer, 0);
                        assert_eq!(transfer_frame_data_field_request.transfer_frame_data_field, &[0xA0, 0xA0, 0xB0, 0xB1]);
                    },
                    None => panic!("missing first transfer frame data field"),
                }

                match packet_processing.next_transfer_frame_data_field() {
                    Some(transfer_frame_data_field_request) => {
                        assert_eq!(transfer_frame_data_field_request.first_header_pointer, 0x7FF);
                        assert_eq!(transfer_frame_data_field_request.transfer_frame_data_field, &[0xB2, 0xB3, 0xB4, 0xB5]);
                    },
                    None => panic!("missing second transfer frame data field"),
                }

                assert!(packet_processing.next_transfer_frame_data_field().is_none());
            },
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }

        match packet_processing_function.process(0, &[0xC0]) {
            Ok(mut packet_processing) => match packet_processing.next_transfer_frame_data_field() {
                Some(transfer_frame_data_field_request) => {
                    assert_eq!(transfer_frame_data_field_request.first_header_pointer, 3);
                    assert_eq!(transfer_frame_data_field_request.transfer_frame_data_field, &[0xB6, 0xB7, 0xB8, 0xC0]);
                },
                None => panic!("missing third transfer frame data field"),
            },
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }
    }

    #[test]
    fn completes_data_field_with_space_packet_idle_packet() {
        let mut buffer = [0u8; 10];
        let mut packet_processing_function = packet_processing_function(&mut buffer, IdlePacket::SpacePacket);

        match packet_processing_function.process(0, &[0xA0; 2]) {
            Ok(mut packet_processing) => assert!(packet_processing.next_transfer_frame_data_field().is_none()),
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }

        match packet_processing_function.release() {
            Ok(Some(transfer_frame_data_field_request)) => {
                assert_eq!(transfer_frame_data_field_request.first_header_pointer, 0);
                assert_eq!(transfer_frame_data_field_request.transfer_frame_data_field, &[0xA0, 0xA0, 0x07, 0xFF, 0xC0, 0x00, 0x00, 0x01, 0x00, 0x00]);
            },
            Ok(None) => panic!("missing transfer frame data field"),
            Err(packet_processing_function_error) => panic!("release failed: {:?}", packet_processing_function_error),
        }

        assert!(matches!(packet_processing_function.release(), Ok(None)));
    }

    #[test]
    fn spills_space_packet_idle_packet_into_next_data_field() {
        let mut buffer = [0u8; 6];
        let mut packet_processing_function = packet_processing_function(&mut buffer, IdlePacket::SpacePacket);

        match packet_processing_function.process(0, &[0xA0; 2]) {
            Ok(mut packet_processing) => assert!(packet_processing.next_transfer_frame_data_field().is_none()),
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }

        match packet_processing_function.release() {
            Ok(Some(transfer_frame_data_field_request)) => assert_eq!(transfer_frame_data_field_request.transfer_frame_data_field, &[0xA0, 0xA0, 0x07, 0xFF, 0xC0, 0x00]),
            Ok(None) => panic!("missing transfer frame data field"),
            Err(packet_processing_function_error) => panic!("release failed: {:?}", packet_processing_function_error),
        }

        match packet_processing_function.process(0, &[0xB0; 3]) {
            Ok(mut packet_processing) => match packet_processing.next_transfer_frame_data_field() {
                Some(transfer_frame_data_field_request) => {
                    assert_eq!(transfer_frame_data_field_request.first_header_pointer, 3);
                    assert_eq!(transfer_frame_data_field_request.transfer_frame_data_field, &[0x00, 0x00, 0x00, 0xB0, 0xB0, 0xB0]);
                },
                None => panic!("missing transfer frame data field"),
            },
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }
    }

    #[test]
    fn completes_data_field_with_encapsulation_idle_packets() {
        let mut buffer = [0u8; 4];
        let mut packet_processing_function = packet_processing_function(&mut buffer, IdlePacket::EncapsulationPacket);

        assert!(matches!(packet_processing_function.release(), Ok(None)));

        match packet_processing_function.process(7, &[0xE0]) {
            Ok(mut packet_processing) => assert!(packet_processing.next_transfer_frame_data_field().is_none()),
            Err(packet_processing_function_error) => panic!("process failed: {:?}", packet_processing_function_error),
        }

        match packet_processing_function.release() {
            Ok(Some(transfer_frame_data_field_request)) => assert_eq!(transfer_frame_data_field_request.transfer_frame_data_field, &[0xE0, 0xE0, 0xE0, 0xE0]),
            Ok(None) => panic!("missing transfer frame data field"),
            Err(packet_processing_function_error) => panic!("release failed: {:?}", packet_processing_function_error),
        }
    }

    #[test]
    fn rejects_invalid_packets() {
        let mut buffer = [0u8; 4];
        let mut packet_processing_function = packet_processing_function(&mut buffer, IdlePacket::SpacePacket);

        assert!(matches!(packet_processing_function.process(1, &[0u8; 2]), Err(PacketProcessingFunctionError::InvalidPacketVersionNumber)));
        assert!(matches!(packet_processing_function.process(0, &[]), Err(PacketProcessingFunctionError::InvalidPacketLength)));
        assert!(matches!(packet_processing_function.process(0, &[0u8; 17]), Err(PacketProcessingFunctionError::InvalidPacketLength)));
        assert!(packet_processing_function.matches(&global_virtual_channel_identifier(1, 1)));
        assert!(!packet_processing_function.matches(&global_virtual_channel_identifier(1, 2)));
    }

    #[test]
    fn rejects_invalid_data_field_length() {
        assert!(matches!(PacketProcessingFunction::new(global_virtual_channel_identifier(1, 1), packet_transfer(IdlePacket::SpacePacket), &mut []), Err(PacketProcessingFunctionError::InvalidTransferFrameDataFieldLength)));
        assert!(matches!(PacketProcessingFunction::new(global_virtual_channel_identifier(1, 1), packet_transfer(IdlePacket::SpacePacket), &mut [0u8; 2047]), Err(PacketProcessingFunctionError::InvalidTransferFrameDataFieldLength)));
    }
}
