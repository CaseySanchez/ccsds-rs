use crate::protocol_data_unit::truncated_transfer_frame::TRUNCATED_TRANSFER_FRAME_LENGTH_MAXIMUM;
use crate::protocol_data_unit::truncated_transfer_frame::TRUNCATED_TRANSFER_FRAME_LENGTH_MINIMUM;
use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

pub use crate::protocol_data_unit::truncated_transfer_frame::TruncatedTransferFrameError;
pub use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeader;
pub use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::truncated_transfer_frame_primary_header_mut::TruncatedTransferFramePrimaryHeaderMut;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field::TransferFrameDataField;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_mut::TransferFrameDataFieldMut;

/// CCSDS 732.1-B-3 - D1 Truncated Transfer Frame PDU
pub struct TruncatedTransferFrameMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TruncatedTransferFrameMut<'a> {
    /// CCSDS 732.1-B-3 - D1.2 General Requirements
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TruncatedTransferFrameError> {
        if buffer.len() < TRUNCATED_TRANSFER_FRAME_LENGTH_MINIMUM || buffer.len() > TRUNCATED_TRANSFER_FRAME_LENGTH_MAXIMUM {
            return Err(TruncatedTransferFrameError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.1-B-3 - D1 Truncated Transfer Frame PDU
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - D1 Truncated Transfer Frame PDU
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn truncated_transfer_frame_primary_header(&self) -> TruncatedTransferFramePrimaryHeader<'_> {
        let truncated_transfer_frame_primary_header_start = 0usize;
        let truncated_transfer_frame_primary_header_end = truncated_transfer_frame_primary_header_start + TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        match TruncatedTransferFramePrimaryHeader::new(&self.buffer[truncated_transfer_frame_primary_header_start..truncated_transfer_frame_primary_header_end]) {
            Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - D1.3 Truncated Transfer Frame Primary Header
    pub fn truncated_transfer_frame_primary_header_mut(&mut self) -> TruncatedTransferFramePrimaryHeaderMut<'_> {
        let truncated_transfer_frame_primary_header_start = 0usize;
        let truncated_transfer_frame_primary_header_end = truncated_transfer_frame_primary_header_start + TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        match TruncatedTransferFramePrimaryHeaderMut::new(&mut self.buffer[truncated_transfer_frame_primary_header_start..truncated_transfer_frame_primary_header_end]) {
            Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn transfer_frame_data_field(&self) -> TransferFrameDataField<'_> {
        let truncated_transfer_frame_primary_header_start = 0usize;
        let truncated_transfer_frame_primary_header_end = truncated_transfer_frame_primary_header_start + TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_data_field_start = truncated_transfer_frame_primary_header_end;
        let transfer_frame_data_field_end = self.buffer.len();

        match TransferFrameDataField::new(&self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn transfer_frame_data_field_mut(&mut self) -> TransferFrameDataFieldMut<'_> {
        let truncated_transfer_frame_primary_header_start = 0usize;
        let truncated_transfer_frame_primary_header_end = truncated_transfer_frame_primary_header_start + TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_data_field_start = truncated_transfer_frame_primary_header_end;
        let transfer_frame_data_field_end = self.buffer.len();

        match TransferFrameDataFieldMut::new(&mut self.buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - D1.3 Truncated Transfer Frame Primary Header
    pub fn into_truncated_transfer_frame_primary_header_mut(self) -> TruncatedTransferFramePrimaryHeaderMut<'a> {
        let truncated_transfer_frame_primary_header_start = 0usize;
        let truncated_transfer_frame_primary_header_end = truncated_transfer_frame_primary_header_start + TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        let buffer = self.buffer;

        match TruncatedTransferFramePrimaryHeaderMut::new(&mut buffer[truncated_transfer_frame_primary_header_start..truncated_transfer_frame_primary_header_end]) {
            Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4 Transfer Frame Data Field
    pub fn into_transfer_frame_data_field_mut(self) -> TransferFrameDataFieldMut<'a> {
        let truncated_transfer_frame_primary_header_start = 0usize;
        let truncated_transfer_frame_primary_header_end = truncated_transfer_frame_primary_header_start + TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let transfer_frame_data_field_start = truncated_transfer_frame_primary_header_end;
        let buffer = self.buffer;

        let transfer_frame_data_field_end = buffer.len();

        match TransferFrameDataFieldMut::new(&mut buffer[transfer_frame_data_field_start..transfer_frame_data_field_end]) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::truncated_transfer_frame::TruncatedTransferFrameError;
    use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_mut::TruncatedTransferFrameMut;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 7];

        match TruncatedTransferFrameMut::new(&mut buffer) {
            Ok(mut truncated_transfer_frame) => {
                assert_eq!(truncated_transfer_frame.truncated_transfer_frame_primary_header_mut().set_transfer_frame_version_number(0b1100), Ok(()));
                truncated_transfer_frame.truncated_transfer_frame_primary_header_mut().set_spacecraft_identifier(0x1234);
                assert_eq!(truncated_transfer_frame.truncated_transfer_frame_primary_header_mut().set_virtual_channel_identifier(43), Ok(()));
                assert_eq!(truncated_transfer_frame.truncated_transfer_frame_primary_header_mut().set_multiplexer_access_point_identifier(10), Ok(()));
                truncated_transfer_frame.truncated_transfer_frame_primary_header_mut().set_end_of_frame_primary_header_flag(EndOfFramePrimaryHeaderFlag::Truncated);

                match truncated_transfer_frame.transfer_frame_data_field_mut().transfer_frame_data_field_header_mut() {
                    Ok(mut transfer_frame_data_field_header) => {
                        transfer_frame_data_field_header.set_transfer_frame_data_zone_construction_rules(TransferFrameDataZoneConstructionRules::NoSegmentation);
                        assert_eq!(transfer_frame_data_field_header.set_unified_space_data_link_protocol_identifier(5), Ok(()));
                    },
                    Err(error) => panic!("{error:?}"),
                }

                match truncated_transfer_frame.transfer_frame_data_field_mut().transfer_frame_data_zone_mut() {
                    Ok(transfer_frame_data_zone) => transfer_frame_data_zone.copy_from_slice(&[0xAA, 0xBB]),
                    Err(error) => panic!("{error:?}"),
                }

                assert_eq!(truncated_transfer_frame.validate(), Ok(()));
            },
            Err(error) => panic!("{error:?}"),
        }

        assert_eq!(buffer, [0xC1, 0x23, 0x45, 0x75, 0xE5, 0xAA, 0xBB]);
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 7];

        let mut truncated_transfer_frame = match TruncatedTransferFrameMut::new(&mut buffer) {
            Ok(truncated_transfer_frame) => truncated_transfer_frame,
            Err(truncated_transfer_frame_error) => panic!("invalid truncated transfer frame: {:?}", truncated_transfer_frame_error),
        };

        assert_eq!(truncated_transfer_frame.buffer(), &[0u8; 7]);

        truncated_transfer_frame.buffer_mut().fill(0xFF);

        assert_eq!(truncated_transfer_frame.buffer(), &[0xFF; 7]);
        assert_eq!(buffer, [0xFF; 7]);
    }

    #[test]
    fn reads_fields() {
        let mut buffer = [0xC1, 0x23, 0x4D, 0x75, 0xE5, 0xAA, 0xBB];

        match TruncatedTransferFrameMut::new(&mut buffer) {
            Ok(truncated_transfer_frame) => {
                assert_eq!(truncated_transfer_frame.truncated_transfer_frame_primary_header().virtual_channel_identifier(), 43);
                assert_eq!(truncated_transfer_frame.transfer_frame_data_field().transfer_frame_data_zone(), Ok([0xAA, 0xBB].as_slice()));
            },
            Err(truncated_transfer_frame_error) => panic!("{truncated_transfer_frame_error:?}"),
        }
    }

    #[test]
    fn rejects_invalid_frames() {
        assert!(matches!(TruncatedTransferFrameMut::new(&mut [0u8; 5]), Err(TruncatedTransferFrameError::InvalidLength)));
        assert!(matches!(TruncatedTransferFrameMut::new(&mut [0u8; 33]), Err(TruncatedTransferFrameError::InvalidLength)));

        match TruncatedTransferFrameMut::new(&mut [0u8; 7]) {
            Ok(truncated_transfer_frame) => assert!(truncated_transfer_frame.validate().is_err()),
            Err(truncated_transfer_frame_error) => panic!("{truncated_transfer_frame_error:?}"),
        }
    }

    #[test]
    fn into_subfields_outlive_truncated_transfer_frame_mut() {
        let mut buffer = [0u8; 7];

        let mut truncated_transfer_frame_primary_header = match TruncatedTransferFrameMut::new(&mut buffer) {
            Ok(truncated_transfer_frame) => truncated_transfer_frame.into_truncated_transfer_frame_primary_header_mut(),
            Err(error) => panic!("{error:?}"),
        };

        truncated_transfer_frame_primary_header.buffer_mut().copy_from_slice(&[0xC1, 0x23, 0x4D, 0x75]);

        assert_eq!(buffer, [0xC1, 0x23, 0x4D, 0x75, 0x00, 0x00, 0x00]);

        let mut transfer_frame_data_field = match TruncatedTransferFrameMut::new(&mut buffer) {
            Ok(truncated_transfer_frame) => truncated_transfer_frame.into_transfer_frame_data_field_mut(),
            Err(error) => panic!("{error:?}"),
        };

        transfer_frame_data_field.buffer_mut().copy_from_slice(&[0xE5, 0xAA, 0xBB]);

        assert_eq!(buffer, [0xC1, 0x23, 0x4D, 0x75, 0xE5, 0xAA, 0xBB]);
    }
}
