pub use crate::function::packet_transfer_function::PacketTransferFunctionError;
pub use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;

use crate::protocol_data_unit::space_packet::SPACE_PACKET_MAXIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::SPACE_PACKET_MINIMUM_LENGTH;

/// CCSDS 133.0-B-2 - 4.2.3 Packet Transfer Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketTransferFunction {
    pub maximum_packet_length: usize,
}

impl PacketTransferFunction {
    /// CCSDS 133.0-B-2 - 4.2.3 Packet Transfer Function
    pub fn new(maximum_packet_length: usize) -> Result<Self, PacketTransferFunctionError> {
        if !(SPACE_PACKET_MINIMUM_LENGTH..=SPACE_PACKET_MAXIMUM_LENGTH).contains(&maximum_packet_length) {
            return Err(PacketTransferFunctionError::InvalidMaximumPacketLength);
        }

        Ok(Self { maximum_packet_length })
    }

    /// CCSDS 133.0-B-2 - 4.2.3 Packet Transfer Function
    pub fn transfer<'s, 'p>(&self, space_packet: &'s SpacePacket<'p>) -> Result<&'s SpacePacket<'p>, PacketTransferFunctionError> {
        if space_packet.buffer().len() > self.maximum_packet_length {
            return Err(PacketTransferFunctionError::PacketLengthExceedsMaximum);
        }

        Ok(space_packet)
    }
}

#[cfg(test)]
mod test {
    use crate::function::packet_transfer_function::PacketTransferFunctionError;
    use crate::function::packet_transfer_function::packet_transfer_function::PacketTransferFunction;
    use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;

    const SPACE_PACKET: [u8; 8] = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

    fn packet_transfer_function(maximum_packet_length: usize) -> PacketTransferFunction {
        match PacketTransferFunction::new(maximum_packet_length) {
            Ok(packet_transfer_function) => packet_transfer_function,
            Err(packet_transfer_error) => panic!("invalid packet transfer: {:?}", packet_transfer_error),
        }
    }

    fn space_packet(buffer: &[u8]) -> SpacePacket<'_> {
        match SpacePacket::new(buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        }
    }

    #[test]
    fn transfers_space_packet() {
        let packet_transfer_function = packet_transfer_function(64);

        match packet_transfer_function.transfer(&space_packet(&SPACE_PACKET)) {
            Ok(space_packet) => assert_eq!(space_packet.buffer(), &SPACE_PACKET),
            Err(packet_transfer_error) => panic!("packet transfer failed: {:?}", packet_transfer_error),
        }
    }

    #[test]
    fn rejects_packet_length_exceeding_maximum() {
        let packet_transfer_function = packet_transfer_function(7);

        assert_eq!(packet_transfer_function.transfer(&space_packet(&SPACE_PACKET)).err(), Some(PacketTransferFunctionError::PacketLengthExceedsMaximum));
    }

    #[test]
    fn rejects_invalid_maximum_packet_length() {
        assert_eq!(PacketTransferFunction::new(6).err(), Some(PacketTransferFunctionError::InvalidMaximumPacketLength));
        assert_eq!(PacketTransferFunction::new(65543).err(), Some(PacketTransferFunctionError::InvalidMaximumPacketLength));
    }
}
