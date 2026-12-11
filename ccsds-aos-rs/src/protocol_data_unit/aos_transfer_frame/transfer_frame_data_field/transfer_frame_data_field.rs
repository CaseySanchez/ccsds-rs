/// CCSDS 732.0-B-5 - 4.1.4 Transfer Frame Data Field
pub struct TransferFrameDataField<'a> {
    pub buffer: &'a [u8],
}

impl<'a> TransferFrameDataField<'a> {
    /// CCSDS 732.0-B-5 - 4.1.4 Transfer Frame Data Field
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;

    #[test]
    fn views_buffer() {
        let buffer = [0xAB, 0xCD];

        assert_eq!(TransferFrameDataField::new(&buffer).buffer, &[0xAB, 0xCD]);
    }
}
