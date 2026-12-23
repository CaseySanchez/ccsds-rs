/// CCSDS 132.0-B-3 - 4.1.4 Transfer Frame Data Field
pub struct TransferFrameDataFieldMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TransferFrameDataFieldMut<'a> {
    /// CCSDS 132.0-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 132.0-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_mut::TransferFrameDataFieldMut;

    #[test]
    fn views_buffer() {
        let mut buffer = [0u8; 2];

        TransferFrameDataFieldMut::new(&mut buffer).buffer.copy_from_slice(&[0xAB, 0xCD]);

        assert_eq!(buffer, [0xAB, 0xCD]);
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 2];

        let mut transfer_frame_data_field = TransferFrameDataFieldMut::new(&mut buffer);

        assert_eq!(transfer_frame_data_field.buffer(), &[0u8; 2]);

        transfer_frame_data_field.buffer_mut().fill(0xFF);

        assert_eq!(transfer_frame_data_field.buffer(), &[0xFF; 2]);
        assert_eq!(buffer, [0xFF; 2]);
    }

    #[test]
    fn into_buffer_mut_outlives_transfer_frame_data_field_mut() {
        let mut buffer = [0u8; 2];

        let octets = TransferFrameDataFieldMut::new(&mut buffer).into_buffer_mut();

        octets.copy_from_slice(&[0xAB, 0xCD]);

        assert_eq!(buffer, [0xAB, 0xCD]);
    }
}
