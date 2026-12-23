use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_insert_zone::TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_insert_zone::TransferFrameInsertZoneError;

/// CCSDS 732.0-B-5 - 4.1.3 Transfer Frame Insert Zone
pub struct TransferFrameInsertZoneMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TransferFrameInsertZoneMut<'a> {
    /// CCSDS 732.0-B-5 - 4.1.3 Transfer Frame Insert Zone
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TransferFrameInsertZoneError> {
        if buffer.len() < TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM {
            return Err(TransferFrameInsertZoneError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.3 Transfer Frame Insert Zone
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.3 Transfer Frame Insert Zone
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.3 Transfer Frame Insert Zone
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_insert_zone::TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_insert_zone::TransferFrameInsertZoneError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_insert_zone::transfer_frame_insert_zone_mut::TransferFrameInsertZoneMut;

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

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM];

        let mut transfer_frame_insert_zone = match TransferFrameInsertZoneMut::new(&mut buffer) {
            Ok(transfer_frame_insert_zone) => transfer_frame_insert_zone,
            Err(transfer_frame_insert_zone_error) => panic!("invalid transfer frame insert zone: {:?}", transfer_frame_insert_zone_error),
        };

        assert_eq!(transfer_frame_insert_zone.buffer(), &[0u8; TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM]);

        transfer_frame_insert_zone.buffer_mut().fill(0xFF);

        assert_eq!(transfer_frame_insert_zone.buffer(), &[0xFF; TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM]);
        assert_eq!(buffer, [0xFF; TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM]);
    }

    #[test]
    fn into_buffer_mut_outlives_transfer_frame_insert_zone_mut() {
        let mut buffer = [0u8; TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM];

        let octets = match TransferFrameInsertZoneMut::new(&mut buffer) {
            Ok(transfer_frame_insert_zone) => transfer_frame_insert_zone.into_buffer_mut(),
            Err(transfer_frame_insert_zone_error) => panic!("invalid transfer frame insert zone: {:?}", transfer_frame_insert_zone_error),
        };

        octets.copy_from_slice(&[0xFF; TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM]);

        assert_eq!(buffer, [0xFF; TRANSFER_FRAME_INSERT_ZONE_LENGTH_MINIMUM]);
    }
}
