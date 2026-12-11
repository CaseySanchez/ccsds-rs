/// CCSDS 732.0-B-5 - 4.1.4 Transfer Frame Data Field
pub struct TransferFrameDataFieldMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> TransferFrameDataFieldMut<'a> {
    /// CCSDS 732.0-B-5 - 4.1.4 Transfer Frame Data Field
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_mut::TransferFrameDataFieldMut;

    #[test]
    fn views_buffer() {
        let mut buffer = [0u8; 2];

        TransferFrameDataFieldMut::new(&mut buffer).buffer.copy_from_slice(&[0xAB, 0xCD]);

        assert_eq!(buffer, [0xAB, 0xCD]);
    }
}
