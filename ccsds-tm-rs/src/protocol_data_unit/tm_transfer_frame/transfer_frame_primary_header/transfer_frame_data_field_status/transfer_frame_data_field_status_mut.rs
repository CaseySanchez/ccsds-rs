use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::FIRST_HEADER_POINTER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::PACKET_ORDER_FLAG_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::SEGMENT_LENGTH_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::SEGMENT_LENGTH_IDENTIFIER_NO_SOURCE_PACKET_SEGMENTS;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;

pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::SynchronizationFlag;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameDataFieldStatusError;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameSecondaryHeaderFlag;

/// CCSDS 132.0-B-3 - 4.1.2.7 Transfer Frame Data Field Status
pub struct TransferFrameDataFieldStatusMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TransferFrameDataFieldStatusMut<'a> {
    /// CCSDS 132.0-B-3 - 4.1.2.7.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TransferFrameDataFieldStatusError> {
        if buffer.len() != TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH {
            return Err(TransferFrameDataFieldStatusError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7 Transfer Frame Data Field Status
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7 Transfer Frame Data Field Status
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7 Transfer Frame Data Field Status
    pub fn validate(&self) -> Result<(), TransferFrameDataFieldStatusError> {
        if self.synchronization_flag() == SynchronizationFlag::PacketsOrIdleData && self.segment_length_identifier() != SEGMENT_LENGTH_IDENTIFIER_NO_SOURCE_PACKET_SEGMENTS {
            return Err(TransferFrameDataFieldStatusError::InvalidSegmentLengthIdentifier);
        }

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7.2 Transfer Frame Secondary Header Flag
    pub fn transfer_frame_secondary_header_flag(&self) -> TransferFrameSecondaryHeaderFlag {
        let mut transfer_frame_secondary_header_flag = 0u8;

        transfer_frame_secondary_header_flag |= (self.buffer[0] & 0b1000_0000) >> 7;

        match TransferFrameSecondaryHeaderFlag::try_from(transfer_frame_secondary_header_flag) {
            Ok(transfer_frame_secondary_header_flag) => transfer_frame_secondary_header_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7.3 Synchronization Flag
    pub fn synchronization_flag(&self) -> SynchronizationFlag {
        let mut synchronization_flag = 0u8;

        synchronization_flag |= (self.buffer[0] & 0b0100_0000) >> 6;

        match SynchronizationFlag::try_from(synchronization_flag) {
            Ok(synchronization_flag) => synchronization_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7.4 Packet Order Flag
    pub fn packet_order_flag(&self) -> u8 {
        let mut packet_order_flag = 0u8;

        packet_order_flag |= (self.buffer[0] & 0b0010_0000) >> 5;

        packet_order_flag
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7.5 Segment Length Identifier
    pub fn segment_length_identifier(&self) -> u8 {
        let mut segment_length_identifier = 0u8;

        segment_length_identifier |= (self.buffer[0] & 0b0001_1000) >> 3;

        segment_length_identifier
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7.6 First Header Pointer
    pub fn first_header_pointer(&self) -> u16 {
        let mut first_header_pointer = 0u16;

        first_header_pointer |= ((self.buffer[0] & 0b0000_0111) as u16) << 8;
        first_header_pointer |= self.buffer[1] as u16;

        first_header_pointer
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7.2 Transfer Frame Secondary Header Flag
    pub fn set_transfer_frame_secondary_header_flag(&mut self, transfer_frame_secondary_header_flag: TransferFrameSecondaryHeaderFlag) {
        let transfer_frame_secondary_header_flag = u8::from(transfer_frame_secondary_header_flag);

        self.buffer[0] &= !0b1000_0000;
        self.buffer[0] |= transfer_frame_secondary_header_flag << 7;
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7.3 Synchronization Flag
    pub fn set_synchronization_flag(&mut self, synchronization_flag: SynchronizationFlag) {
        let synchronization_flag = u8::from(synchronization_flag);

        self.buffer[0] &= !0b0100_0000;
        self.buffer[0] |= synchronization_flag << 6;
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7.4 Packet Order Flag
    pub fn set_packet_order_flag(&mut self, packet_order_flag: u8) -> Result<(), TransferFrameDataFieldStatusError> {
        if packet_order_flag > PACKET_ORDER_FLAG_MAXIMUM {
            return Err(TransferFrameDataFieldStatusError::InvalidPacketOrderFlag);
        }

        self.buffer[0] &= !0b0010_0000;
        self.buffer[0] |= packet_order_flag << 5;

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7.5 Segment Length Identifier
    pub fn set_segment_length_identifier(&mut self, segment_length_identifier: u8) -> Result<(), TransferFrameDataFieldStatusError> {
        if segment_length_identifier > SEGMENT_LENGTH_IDENTIFIER_MAXIMUM {
            return Err(TransferFrameDataFieldStatusError::InvalidSegmentLengthIdentifier);
        }

        self.buffer[0] &= !0b0001_1000;
        self.buffer[0] |= segment_length_identifier << 3;

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7.6 First Header Pointer
    pub fn set_first_header_pointer(&mut self, first_header_pointer: u16) -> Result<(), TransferFrameDataFieldStatusError> {
        if first_header_pointer > FIRST_HEADER_POINTER_MAXIMUM {
            return Err(TransferFrameDataFieldStatusError::InvalidFirstHeaderPointer);
        }

        self.buffer[0] &= !0b0000_0111;
        self.buffer[0] |= (first_header_pointer >> 8) as u8;
        self.buffer[1] = first_header_pointer as u8;

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7 Transfer Frame Data Field Status
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::SynchronizationFlag;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameDataFieldStatusError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameSecondaryHeaderFlag;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::transfer_frame_data_field_status_mut::TransferFrameDataFieldStatusMut;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 2];

        let mut transfer_frame_data_field_status = match TransferFrameDataFieldStatusMut::new(&mut buffer) {
            Ok(transfer_frame_data_field_status) => transfer_frame_data_field_status,
            Err(_) => panic!("invalid transfer frame data field status"),
        };

        transfer_frame_data_field_status.set_transfer_frame_secondary_header_flag(TransferFrameSecondaryHeaderFlag::Present);
        transfer_frame_data_field_status.set_synchronization_flag(SynchronizationFlag::VirtualChannelAccessServiceDataUnit);
        assert_eq!(transfer_frame_data_field_status.set_packet_order_flag(1), Ok(()));
        assert_eq!(transfer_frame_data_field_status.set_segment_length_identifier(0b10), Ok(()));
        assert_eq!(transfer_frame_data_field_status.set_first_header_pointer(0x7FE), Ok(()));
        assert_eq!(transfer_frame_data_field_status.transfer_frame_secondary_header_flag(), TransferFrameSecondaryHeaderFlag::Present);
        assert_eq!(transfer_frame_data_field_status.synchronization_flag(), SynchronizationFlag::VirtualChannelAccessServiceDataUnit);
        assert_eq!(transfer_frame_data_field_status.packet_order_flag(), 1);
        assert_eq!(transfer_frame_data_field_status.segment_length_identifier(), 0b10);
        assert_eq!(transfer_frame_data_field_status.first_header_pointer(), 0x7FE);
        assert_eq!(transfer_frame_data_field_status.validate(), Ok(()));
        assert_eq!(buffer, [0b1111_0111, 0xFE]);
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 2];

        let mut transfer_frame_data_field_status = match TransferFrameDataFieldStatusMut::new(&mut buffer) {
            Ok(transfer_frame_data_field_status) => transfer_frame_data_field_status,
            Err(_) => panic!("invalid transfer frame data field status"),
        };

        assert_eq!(transfer_frame_data_field_status.set_packet_order_flag(2), Err(TransferFrameDataFieldStatusError::InvalidPacketOrderFlag));
        assert_eq!(transfer_frame_data_field_status.set_segment_length_identifier(4), Err(TransferFrameDataFieldStatusError::InvalidSegmentLengthIdentifier));
        assert_eq!(transfer_frame_data_field_status.set_first_header_pointer(0x800), Err(TransferFrameDataFieldStatusError::InvalidFirstHeaderPointer));
        assert_eq!(transfer_frame_data_field_status.validate(), Err(TransferFrameDataFieldStatusError::InvalidSegmentLengthIdentifier));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH];

        let mut transfer_frame_data_field_status = match TransferFrameDataFieldStatusMut::new(&mut buffer) {
            Ok(transfer_frame_data_field_status) => transfer_frame_data_field_status,
            Err(transfer_frame_data_field_status_error) => panic!("invalid transfer frame data field status: {:?}", transfer_frame_data_field_status_error),
        };

        assert_eq!(transfer_frame_data_field_status.buffer(), &[0u8; TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH]);

        transfer_frame_data_field_status.buffer_mut().fill(0xFF);

        assert_eq!(transfer_frame_data_field_status.buffer(), &[0xFF; TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH]);
        assert_eq!(buffer, [0xFF; TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_transfer_frame_data_field_status_mut() {
        let mut buffer = [0u8; 2];

        let octets = match TransferFrameDataFieldStatusMut::new(&mut buffer) {
            Ok(transfer_frame_data_field_status) => transfer_frame_data_field_status.into_buffer_mut(),
            Err(transfer_frame_data_field_status_error) => panic!("invalid transfer frame data field status: {:?}", transfer_frame_data_field_status_error),
        };

        octets.copy_from_slice(&[0b1111_0111, 0xFE]);

        assert_eq!(buffer, [0b1111_0111, 0xFE]);
    }
}
