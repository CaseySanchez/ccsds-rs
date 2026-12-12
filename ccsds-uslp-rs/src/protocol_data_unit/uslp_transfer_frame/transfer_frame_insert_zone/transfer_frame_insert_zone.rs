use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM;

pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::TransferFrameInsertZoneError;

/// CCSDS 732.1-B-3 - 4.1.3 Transfer Frame Insert Zone
pub struct TransferFrameInsertZone<'a> {
    pub buffer: &'a [u8],
}

impl<'a> TransferFrameInsertZone<'a> {
    /// CCSDS 732.1-B-3 - 4.1.3 Transfer Frame Insert Zone
    pub fn new(buffer: &'a [u8]) -> Result<Self, TransferFrameInsertZoneError> {
        if buffer.len() < TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM {
            return Err(TransferFrameInsertZoneError::InvalidLength);
        }

        Ok(Self { buffer })
    }
}

#[cfg(test)]
mod test {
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
}
