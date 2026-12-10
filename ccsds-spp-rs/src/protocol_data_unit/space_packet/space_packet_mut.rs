pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_primary_header_mut::PacketPrimaryHeaderMut;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_data_field_mut::PacketDataFieldMut;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_data_field_mut::PacketSecondaryHeaderMut;
pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_data_field_mut::UserDataFieldMut;

pub use crate::protocol_data_unit::space_packet::SpacePacketError;

use crate::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;

use crate::protocol_data_unit::space_packet::SPACE_PACKET_MAXIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::SPACE_PACKET_MINIMUM_LENGTH;

/// CCSDS 133.0-B-2 - 4.1.1 Space Packet Overview
pub struct SpacePacketMut<'a> {
    pub packet_primary_header: PacketPrimaryHeaderMut<'a>,
    pub packet_data_field: PacketDataFieldMut<'a>,
}

impl<'a> SpacePacketMut<'a> {
    /// CCSDS 133.0-B-2 - 4.1.2 Space Packet Requirements
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, SpacePacketError> {
        if buffer.len() < SPACE_PACKET_MINIMUM_LENGTH || buffer.len() > SPACE_PACKET_MAXIMUM_LENGTH {
            return Err(SpacePacketError::InvalidLength);
        }

        let (packet_primary_header_buffer, packet_data_field_buffer) = match buffer.split_at_mut_checked(PACKET_PRIMARY_HEADER_LENGTH) {
            Some(buffers) => buffers,
            None => return Err(SpacePacketError::InvalidLength),
        };

        let packet_primary_header = match PacketPrimaryHeaderMut::new(packet_primary_header_buffer) {
            Ok(packet_primary_header) => packet_primary_header,
            Err(packet_primary_header_error) => return Err(SpacePacketError::PacketPrimaryHeaderError(packet_primary_header_error)),
        };

        let packet_data_field = match PacketDataFieldMut::new(packet_data_field_buffer) {
            Ok(packet_data_field) => packet_data_field,
            Err(packet_data_field_error) => return Err(SpacePacketError::PacketDataFieldError(packet_data_field_error)),
        };

        Ok(Self {
            packet_primary_header,
            packet_data_field,
        })
    }

    /// CCSDS 133.0-B-2 - 4.1.2 Space Packet Requirements
    pub fn validate(&self) -> Result<(), SpacePacketError> {
        if let Err(packet_primary_header_error) = self.packet_primary_header.validate() {
            return Err(SpacePacketError::PacketPrimaryHeaderError(packet_primary_header_error));
        }

        if usize::from(self.packet_primary_header.packet_data_length()) + 1 != self.packet_data_field.buffer.len() {
            return Err(SpacePacketError::PacketDataLengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2 Packet Secondary Header
    pub fn packet_secondary_header_mut(&mut self, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Option<PacketSecondaryHeaderMut<'_>>, SpacePacketError> {
        let secondary_header_flag = self.packet_primary_header.packet_identification().secondary_header_flag();

        match self.packet_data_field.packet_secondary_header_mut(secondary_header_flag, time_code_field_length, ancillary_data_field_length) {
            Ok(packet_secondary_header) => Ok(packet_secondary_header),
            Err(packet_data_field_error) => Err(SpacePacketError::PacketDataFieldError(packet_data_field_error)),
        }
    }

    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn user_data_field_mut(&mut self, time_code_field_length: usize, ancillary_data_field_length: usize) -> Result<Option<UserDataFieldMut<'_>>, SpacePacketError> {
        let secondary_header_flag = self.packet_primary_header.packet_identification().secondary_header_flag();

        match self.packet_data_field.user_data_field_mut(secondary_header_flag, time_code_field_length, ancillary_data_field_length) {
            Ok(user_data_field) => Ok(user_data_field),
            Err(packet_data_field_error) => Err(SpacePacketError::PacketDataFieldError(packet_data_field_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::SpacePacketError;
    use crate::protocol_data_unit::space_packet::space_packet_mut::SpacePacketMut;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::SequenceFlags;

    #[test]
    fn writes_each_component_in_place() {
        let mut buffer = [0x19, 0x23, 0xC0, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        let mut space_packet = match SpacePacketMut::new(&mut buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        };

        let mut packet_sequence_control = space_packet.packet_primary_header.packet_sequence_control_mut();

        packet_sequence_control.set_sequence_flags(SequenceFlags::First);
        assert!(packet_sequence_control.set_packet_sequence_count_or_packet_name(0x0001).is_ok());

        match space_packet.packet_secondary_header_mut(2, 1) {
            Ok(Some(packet_secondary_header)) => {
                match packet_secondary_header.time_code_field {
                    Some(time_code_field) => time_code_field.buffer.copy_from_slice(&[0x11, 0x22]),
                    None => panic!("missing time code field"),
                }

                match packet_secondary_header.ancillary_data_field {
                    Some(ancillary_data_field) => ancillary_data_field.buffer.copy_from_slice(&[0x33]),
                    None => panic!("missing ancillary data field"),
                }
            },
            Ok(None) => panic!("missing packet secondary header"),
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        }

        match space_packet.user_data_field_mut(2, 1) {
            Ok(Some(user_data_field)) => user_data_field.buffer.copy_from_slice(&[0xAA, 0xBB, 0xCC]),
            Ok(None) => panic!("missing user data field"),
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        }

        assert_eq!(space_packet.validate(), Ok(()));
        assert_eq!(buffer, [0x19, 0x23, 0x40, 0x01, 0x00, 0x05, 0x11, 0x22, 0x33, 0xAA, 0xBB, 0xCC]);
    }

    #[test]
    fn rejects_packet_data_length_mismatch() {
        let mut buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x04, 0xDE, 0xAD, 0xBE, 0xEF];

        let space_packet = match SpacePacketMut::new(&mut buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        };

        assert_eq!(space_packet.validate(), Err(SpacePacketError::PacketDataLengthMismatch));
    }
}
