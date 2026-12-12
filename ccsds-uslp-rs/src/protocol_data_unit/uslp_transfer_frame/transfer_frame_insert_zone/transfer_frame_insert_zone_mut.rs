use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM;

pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::TransferFrameInsertZoneError;

/// CCSDS 732.1-B-3 - 4.1.3 Transfer Frame Insert Zone
pub struct TransferFrameInsertZoneMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> TransferFrameInsertZoneMut<'a> {
    /// CCSDS 732.1-B-3 - 4.1.3 Transfer Frame Insert Zone
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TransferFrameInsertZoneError> {
        if buffer.len() < TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM {
            return Err(TransferFrameInsertZoneError::InvalidLength);
        }

        Ok(Self { buffer })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::TransferFrameInsertZoneError;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::transfer_frame_insert_zone_mut::TransferFrameInsertZoneMut;

    #[test]
    fn views_buffer() {
        let mut buffer = [0xAB, 0xCD];

        match TransferFrameInsertZoneMut::new(&mut buffer) {
            Ok(transfer_frame_insert_zone) => assert_eq!(transfer_frame_insert_zone.buffer, &[0xAB, 0xCD]),
            Err(_) => panic!("invalid transfer frame insert zone"),
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(TransferFrameInsertZoneMut::new(&mut []), Err(TransferFrameInsertZoneError::InvalidLength)));
    }
}
