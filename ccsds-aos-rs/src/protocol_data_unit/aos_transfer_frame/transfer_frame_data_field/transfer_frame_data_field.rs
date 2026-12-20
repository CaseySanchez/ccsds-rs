/// CCSDS 732.0-B-5 - 4.1.4 Transfer Frame Data Field
pub struct TransferFrameDataField<'a> {
    buffer: &'a [u8],
}

impl<'a> TransferFrameDataField<'a> {
    /// CCSDS 732.0-B-5 - 4.1.4 Transfer Frame Data Field
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 732.0-B-5 - 4.1.4 Transfer Frame Data Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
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

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 2];

        let octets = TransferFrameDataField::new(&buffer).buffer();

        assert_eq!(octets, &buffer);
    }
}
