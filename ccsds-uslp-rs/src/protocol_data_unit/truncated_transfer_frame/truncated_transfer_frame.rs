use crate::protocol_data_unit::truncated_transfer_frame::TRUNCATED_TRANSFER_FRAME_LENGTH_MAXIMUM;
use crate::protocol_data_unit::truncated_transfer_frame::TRUNCATED_TRANSFER_FRAME_LENGTH_MINIMUM;
use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

pub use crate::protocol_data_unit::truncated_transfer_frame::TruncatedTransferFrameError;
pub use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeader;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;

/// CCSDS 732.1-B-3 - D1 Truncated Transfer Frame PDU
pub struct TruncatedTransferFrame<'a> {
    buffer: &'a [u8],
}

impl<'a> TruncatedTransferFrame<'a> {
    /// CCSDS 732.1-B-3 - D1.2 General Requirements
    pub fn new(buffer: &'a [u8]) -> Result<Self, TruncatedTransferFrameError> {
        if buffer.len() < TRUNCATED_TRANSFER_FRAME_LENGTH_MINIMUM || buffer.len() > TRUNCATED_TRANSFER_FRAME_LENGTH_MAXIMUM {
            return Err(TruncatedTransferFrameError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.1-B-3 - D1 Truncated Transfer Frame PDU
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - D1 Truncated Transfer Frame PDU
    pub fn validate(&self) -> Result<(), TruncatedTransferFrameError> {
        if let Err(truncated_transfer_frame_primary_header_error) = self.truncated_transfer_frame_primary_header().validate() {
            return Err(TruncatedTransferFrameError::TruncatedTransferFramePrimaryHeaderError(truncated_transfer_frame_primary_header_error));
        }

        Ok(())
    }

    /// CCSDS 732.1-B-3 - D1.3 Truncated Transfer Frame Primary Header
    pub fn truncated_transfer_frame_primary_header(&self) -> TruncatedTransferFramePrimaryHeader<'a> {
        let truncated_transfer_frame_primary_header_start = 0usize;
        let truncated_transfer_frame_primary_header_end = truncated_transfer_frame_primary_header_start + TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        match TruncatedTransferFramePrimaryHeader::new(&self.buffer[truncated_transfer_frame_primary_header_start..truncated_transfer_frame_primary_header_end]) {
            Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn transfer_frame_data_field(&self) -> TransferFrameDataField<'a> {
        let truncated_transfer_frame_primary_header_start = 0usize;
        let truncated_transfer_frame_primary_header_end = truncated_transfer_frame_primary_header_start + TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_data_field_start = truncated_transfer_frame_primary_header_end;
        let transfer_frame_data_field_end = self.buffer.len();

        match TransferFrameDataField::new(&self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - D1.3 Truncated Transfer Frame Primary Header
    pub fn into_truncated_transfer_frame_primary_header(self) -> TruncatedTransferFramePrimaryHeader<'a> {
        let truncated_transfer_frame_primary_header_start = 0usize;
        let truncated_transfer_frame_primary_header_end = truncated_transfer_frame_primary_header_start + TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        match TruncatedTransferFramePrimaryHeader::new(&self.buffer[truncated_transfer_frame_primary_header_start..truncated_transfer_frame_primary_header_end]) {
            Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn into_transfer_frame_data_field(self) -> TransferFrameDataField<'a> {
        let truncated_transfer_frame_primary_header_start = 0usize;
        let truncated_transfer_frame_primary_header_end = truncated_transfer_frame_primary_header_start + TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_data_field_start = truncated_transfer_frame_primary_header_end;
        let transfer_frame_data_field_end = self.buffer.len();

        match TransferFrameDataField::new(&self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::truncated_transfer_frame::TruncatedTransferFrameError;
    use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame::TruncatedTransferFrame;
    use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeaderError;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;

    #[test]
    fn decodes_fields() {
        let buffer = [0xC1, 0x23, 0x4D, 0x75, 0xE5, 0xAA, 0xBB];

        let truncated_transfer_frame = match TruncatedTransferFrame::new(&buffer) {
            Ok(truncated_transfer_frame) => truncated_transfer_frame,
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(truncated_transfer_frame.validate(), Ok(()));
        assert_eq!(truncated_transfer_frame.truncated_transfer_frame_primary_header().virtual_channel_identifier(), 43);

        match truncated_transfer_frame.transfer_frame_data_field().transfer_frame_data_field_header() {
            Ok(transfer_frame_data_field_header) => {
                assert_eq!(transfer_frame_data_field_header.transfer_frame_data_zone_construction_rules(), TransferFrameDataZoneConstructionRules::NoSegmentation);
                assert_eq!(transfer_frame_data_field_header.unified_space_data_link_protocol_identifier(), 5);
            },
            Err(error) => panic!("{error:?}"),
        }

        assert_eq!(truncated_transfer_frame.transfer_frame_data_field().transfer_frame_data_zone(), Ok(&[0xAA, 0xBB][..]));
    }

    #[test]
    fn rejects_invalid_frames() {
        assert!(matches!(TruncatedTransferFrame::new(&[0xC1, 0x23, 0x4D, 0x75, 0xE5]), Err(TruncatedTransferFrameError::InvalidLength)));
        assert!(matches!(TruncatedTransferFrame::new(&[0u8; 33]), Err(TruncatedTransferFrameError::InvalidLength)));
        assert!(TruncatedTransferFrame::new(&[0u8; 32]).is_ok());

        match TruncatedTransferFrame::new(&[0xC1, 0x23, 0x4D, 0x74, 0xE5, 0xAA]) {
            Ok(truncated_transfer_frame) => assert_eq!(truncated_transfer_frame.validate(), Err(TruncatedTransferFrameError::TruncatedTransferFramePrimaryHeaderError(TruncatedTransferFramePrimaryHeaderError::InvalidEndOfFramePrimaryHeaderFlag))),
            Err(error) => panic!("{error:?}"),
        }
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 7];

        let octets = match TruncatedTransferFrame::new(&buffer) {
            Ok(truncated_transfer_frame) => truncated_transfer_frame.buffer(),
            Err(truncated_transfer_frame_error) => panic!("invalid truncated transfer frame: {:?}", truncated_transfer_frame_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_subfields_outlive_truncated_transfer_frame() {
        let buffer = [0xC1, 0x23, 0x4D, 0x75, 0xE5, 0xAA, 0xBB];

        let truncated_transfer_frame_primary_header = match TruncatedTransferFrame::new(&buffer) {
            Ok(truncated_transfer_frame) => truncated_transfer_frame.into_truncated_transfer_frame_primary_header(),
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(truncated_transfer_frame_primary_header.buffer(), &buffer[..4]);

        let transfer_frame_data_field = match TruncatedTransferFrame::new(&buffer) {
            Ok(truncated_transfer_frame) => truncated_transfer_frame.into_transfer_frame_data_field(),
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(transfer_frame_data_field.buffer(), &buffer[4..]);
    }
}
