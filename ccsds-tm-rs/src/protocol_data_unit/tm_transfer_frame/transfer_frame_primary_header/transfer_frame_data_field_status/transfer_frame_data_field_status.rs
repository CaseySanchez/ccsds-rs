use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::SEGMENT_LENGTH_IDENTIFIER_NO_SOURCE_PACKET_SEGMENTS;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;

pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::SynchronizationFlag;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameDataFieldStatusError;
pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameSecondaryHeaderFlag;

/// CCSDS 132.0-B-3 - 4.1.2.7 Transfer Frame Data Field Status
pub struct TransferFrameDataFieldStatus<'a> {
    buffer: &'a [u8],
}

impl<'a> TransferFrameDataFieldStatus<'a> {
    /// CCSDS 132.0-B-3 - 4.1.2.7.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, TransferFrameDataFieldStatusError> {
        if buffer.len() != TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH {
            return Err(TransferFrameDataFieldStatusError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 132.0-B-3 - 4.1.2.7 Transfer Frame Data Field Status
    pub fn buffer(&self) -> &'a [u8] {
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

    /// CCSDS 132.0-B-3 - 4.1.2.7 Transfer Frame Data Field Status
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::SynchronizationFlag;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameDataFieldStatusError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::TransferFrameSecondaryHeaderFlag;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_data_field_status::transfer_frame_data_field_status::TransferFrameDataFieldStatus;

    #[test]
    fn decodes_fields() {
        let buffer = [0b1011_1101, 0b0101_0101];

        let transfer_frame_data_field_status = match TransferFrameDataFieldStatus::new(&buffer) {
            Ok(transfer_frame_data_field_status) => transfer_frame_data_field_status,
            Err(_) => panic!("invalid transfer frame data field status"),
        };

        assert_eq!(transfer_frame_data_field_status.transfer_frame_secondary_header_flag(), TransferFrameSecondaryHeaderFlag::Present);
        assert_eq!(transfer_frame_data_field_status.synchronization_flag(), SynchronizationFlag::PacketsOrIdleData);
        assert_eq!(transfer_frame_data_field_status.packet_order_flag(), 1);
        assert_eq!(transfer_frame_data_field_status.segment_length_identifier(), 0b11);
        assert_eq!(transfer_frame_data_field_status.first_header_pointer(), 0x555);
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(TransferFrameDataFieldStatus::new(&[0u8; 1]), Err(TransferFrameDataFieldStatusError::InvalidLength)));
        assert!(matches!(TransferFrameDataFieldStatus::new(&[0u8; 3]), Err(TransferFrameDataFieldStatusError::InvalidLength)));
    }

    #[test]
    fn validates_fields() {
        let cases = [
            ([0b0001_1000, 0x00], Ok(())),
            ([0b0000_1000, 0x00], Err(TransferFrameDataFieldStatusError::InvalidSegmentLengthIdentifier)),
            ([0b0100_0000, 0x00], Ok(())),
        ];

        for (buffer, expected) in cases {
            match TransferFrameDataFieldStatus::new(&buffer) {
                Ok(transfer_frame_data_field_status) => assert_eq!(transfer_frame_data_field_status.validate(), expected),
                Err(_) => panic!("invalid transfer frame data field status"),
            }
        }
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; TRANSFER_FRAME_DATA_FIELD_STATUS_LENGTH];

        let octets = match TransferFrameDataFieldStatus::new(&buffer) {
            Ok(transfer_frame_data_field_status) => transfer_frame_data_field_status.buffer(),
            Err(transfer_frame_data_field_status_error) => panic!("invalid transfer frame data field status: {:?}", transfer_frame_data_field_status_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_transfer_frame_data_field_status() {
        let buffer = [0b1011_1101, 0b0101_0101];

        let octets = match TransferFrameDataFieldStatus::new(&buffer) {
            Ok(transfer_frame_data_field_status) => transfer_frame_data_field_status.into_buffer(),
            Err(transfer_frame_data_field_status_error) => panic!("invalid transfer frame data field status: {:?}", transfer_frame_data_field_status_error),
        };

        assert_eq!(octets, &[0b1011_1101, 0b0101_0101]);
    }
}
