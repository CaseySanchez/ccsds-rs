use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM;

pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::TransferFrameInsertZoneError;

/// CCSDS 732.1-B-3 - 4.1.3 Transfer Frame Insert Zone
pub struct TransferFrameInsertZone<'a> {
    buffer: &'a [u8],
}

impl<'a> TransferFrameInsertZone<'a> {
    /// CCSDS 732.1-B-3 - 4.1.3 Transfer Frame Insert Zone
    pub fn new(buffer: &'a [u8]) -> Result<Self, TransferFrameInsertZoneError> {
        if buffer.len() < TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM {
            return Err(TransferFrameInsertZoneError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.1-B-3 - 4.1.3 Transfer Frame Insert Zone
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 4.1.3 Transfer Frame Insert Zone
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::TransferFrameInsertZoneError;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::transfer_frame_insert_zone::TransferFrameInsertZone;

    #[test]
    fn views_buffer() {
        let buffer = [0xAB, 0xCD];

        match TransferFrameInsertZone::new(&buffer) {
            Ok(transfer_frame_insert_zone) => assert_eq!(transfer_frame_insert_zone.buffer, &[0xAB, 0xCD]),
            Err(_) => panic!("invalid transfer frame insert zone"),
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(TransferFrameInsertZone::new(&[]), Err(TransferFrameInsertZoneError::InvalidLength)));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM];

        let octets = match TransferFrameInsertZone::new(&buffer) {
            Ok(transfer_frame_insert_zone) => transfer_frame_insert_zone.buffer(),
            Err(transfer_frame_insert_zone_error) => panic!("invalid transfer frame insert zone: {:?}", transfer_frame_insert_zone_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_transfer_frame_insert_zone() {
        let buffer = [0xFFu8; TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM];

        let octets = match TransferFrameInsertZone::new(&buffer) {
            Ok(transfer_frame_insert_zone) => transfer_frame_insert_zone.into_buffer(),
            Err(transfer_frame_insert_zone_error) => panic!("invalid transfer frame insert zone: {:?}", transfer_frame_insert_zone_error),
        };

        assert_eq!(octets, &buffer);
    }
}
