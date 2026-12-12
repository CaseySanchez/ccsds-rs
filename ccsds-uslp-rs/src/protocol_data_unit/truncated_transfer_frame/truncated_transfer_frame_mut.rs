use crate::protocol_data_unit::truncated_transfer_frame::TRUNCATED_TRANSFER_FRAME_LENGTH_MAXIMUM;
use crate::protocol_data_unit::truncated_transfer_frame::TRUNCATED_TRANSFER_FRAME_LENGTH_MINIMUM;
use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

pub use crate::protocol_data_unit::truncated_transfer_frame::TruncatedTransferFrameError;
pub use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::truncated_transfer_frame_primary_header_mut::TruncatedTransferFramePrimaryHeaderMut;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_mut::TransferFrameDataFieldMut;

/// CCSDS 732.1-B-3 - D1 Truncated Transfer Frame PDU
pub struct TruncatedTransferFrameMut<'a> {
    pub truncated_transfer_frame_primary_header: TruncatedTransferFramePrimaryHeaderMut<'a>,
    pub transfer_frame_data_field: TransferFrameDataFieldMut<'a>,
}

impl<'a> TruncatedTransferFrameMut<'a> {
    /// CCSDS 732.1-B-3 - D1.2 General Requirements
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TruncatedTransferFrameError> {
        if buffer.len() < TRUNCATED_TRANSFER_FRAME_LENGTH_MINIMUM || buffer.len() > TRUNCATED_TRANSFER_FRAME_LENGTH_MAXIMUM {
            return Err(TruncatedTransferFrameError::InvalidLength);
        }

        let (truncated_transfer_frame_primary_header, transfer_frame_data_field) = match buffer.split_at_mut_checked(TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH) {
            Some(fields) => fields,
            None => return Err(TruncatedTransferFrameError::InvalidLength),
        };

        let truncated_transfer_frame_primary_header = match TruncatedTransferFramePrimaryHeaderMut::new(truncated_transfer_frame_primary_header) {
            Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header,
            Err(truncated_transfer_frame_primary_header_error) => return Err(TruncatedTransferFrameError::TruncatedTransferFramePrimaryHeaderError(truncated_transfer_frame_primary_header_error)),
        };

        let transfer_frame_data_field = match TransferFrameDataFieldMut::new(transfer_frame_data_field) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(transfer_frame_data_field_error) => return Err(TruncatedTransferFrameError::TransferFrameDataFieldError(transfer_frame_data_field_error)),
        };

        Ok(Self { truncated_transfer_frame_primary_header, transfer_frame_data_field })
    }

    /// CCSDS 732.1-B-3 - D1 Truncated Transfer Frame PDU
    pub fn validate(&self) -> Result<(), TruncatedTransferFrameError> {
        if let Err(truncated_transfer_frame_primary_header_error) = self.truncated_transfer_frame_primary_header.validate() {
            return Err(TruncatedTransferFrameError::TruncatedTransferFramePrimaryHeaderError(truncated_transfer_frame_primary_header_error));
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_mut::TruncatedTransferFrameMut;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 7];

        match TruncatedTransferFrameMut::new(&mut buffer) {
            Ok(mut truncated_transfer_frame) => {
                assert_eq!(truncated_transfer_frame.truncated_transfer_frame_primary_header.set_transfer_frame_version_number(0b1100), Ok(()));
                truncated_transfer_frame.truncated_transfer_frame_primary_header.set_spacecraft_identifier(0x1234);
                assert_eq!(truncated_transfer_frame.truncated_transfer_frame_primary_header.set_virtual_channel_identifier(43), Ok(()));
                assert_eq!(truncated_transfer_frame.truncated_transfer_frame_primary_header.set_multiplexer_access_point_identifier(10), Ok(()));
                truncated_transfer_frame.truncated_transfer_frame_primary_header.set_end_of_frame_primary_header_flag(EndOfFramePrimaryHeaderFlag::Truncated);

                match truncated_transfer_frame.transfer_frame_data_field.transfer_frame_data_field_header_mut() {
                    Ok(mut transfer_frame_data_field_header) => {
                        transfer_frame_data_field_header.set_transfer_frame_data_zone_construction_rules(TransferFrameDataZoneConstructionRules::NoSegmentation);
                        assert_eq!(transfer_frame_data_field_header.set_unified_space_data_link_protocol_identifier(5), Ok(()));
                    },
                    Err(error) => panic!("{error:?}"),
                }

                match truncated_transfer_frame.transfer_frame_data_field.transfer_frame_data_zone_mut() {
                    Ok(transfer_frame_data_zone) => transfer_frame_data_zone.copy_from_slice(&[0xAA, 0xBB]),
                    Err(error) => panic!("{error:?}"),
                }

                assert_eq!(truncated_transfer_frame.validate(), Ok(()));
            },
            Err(error) => panic!("{error:?}"),
        }

        assert_eq!(buffer, [0xC1, 0x23, 0x45, 0x75, 0xE5, 0xAA, 0xBB]);
    }
}
