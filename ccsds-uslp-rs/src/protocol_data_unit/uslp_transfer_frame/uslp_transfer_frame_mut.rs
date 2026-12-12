use crate::protocol_data_unit::uslp_transfer_frame::TRANSFER_FRAME_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OPERATIONAL_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM;

pub use crate::protocol_data_unit::uslp_transfer_frame::UslpTransferFrameError;
pub use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;
pub use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::operational_control_field_mut::OperationalControlFieldMut;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_mut::TransferFrameDataFieldMut;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::transfer_frame_insert_zone_mut::TransferFrameInsertZoneMut;
pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;

/// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
pub struct UslpTransferFrameMut<'a> {
    pub transfer_frame_primary_header: TransferFramePrimaryHeaderMut<'a>,
    pub transfer_frame_insert_zone: Option<TransferFrameInsertZoneMut<'a>>,
    pub transfer_frame_data_field: TransferFrameDataFieldMut<'a>,
    pub operational_control_field: Option<OperationalControlFieldMut<'a>>,
    pub frame_error_control_field: Option<FrameErrorControlFieldMut<'a>>,
}

impl<'a> UslpTransferFrameMut<'a> {
    /// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
    pub fn new(buffer: &'a mut [u8], insert_zone_length: Option<usize>, presence_of_frame_error_control: bool) -> Result<Self, UslpTransferFrameError> {
        if buffer.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM || buffer.len() > TRANSFER_FRAME_LENGTH_MAXIMUM {
            return Err(UslpTransferFrameError::InvalidLength);
        }

        let mut virtual_channel_frame_count_length = 0u8;
        let mut operational_control_field_flag = 0u8;

        virtual_channel_frame_count_length |= buffer[6] & 0b0000_0111;
        operational_control_field_flag |= buffer[6] & 0b0000_1000;

        let transfer_frame_primary_header_length = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM + usize::from(virtual_channel_frame_count_length);
        let transfer_frame_insert_zone_length = insert_zone_length.unwrap_or(0);
        let operational_control_field_length = if operational_control_field_flag != 0 { OPERATIONAL_CONTROL_FIELD_LENGTH } else { 0 };
        let frame_error_control_field_length = if presence_of_frame_error_control { FRAME_ERROR_CONTROL_FIELD_LENGTH } else { 0 };
        let overhead_length = transfer_frame_primary_header_length + transfer_frame_insert_zone_length + operational_control_field_length + frame_error_control_field_length;

        if overhead_length >= buffer.len() {
            return Err(UslpTransferFrameError::InvalidLength);
        }

        let transfer_frame_data_field_length = buffer.len() - overhead_length;

        let (transfer_frame_primary_header, remainder) = buffer.split_at_mut(transfer_frame_primary_header_length);
        let (transfer_frame_insert_zone, remainder) = remainder.split_at_mut(transfer_frame_insert_zone_length);
        let (transfer_frame_data_field, remainder) = remainder.split_at_mut(transfer_frame_data_field_length);
        let (operational_control_field, frame_error_control_field) = remainder.split_at_mut(operational_control_field_length);

        let transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(transfer_frame_primary_header) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(UslpTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        let transfer_frame_insert_zone = if insert_zone_length.is_some() {
            match TransferFrameInsertZoneMut::new(transfer_frame_insert_zone) {
                Ok(transfer_frame_insert_zone) => Some(transfer_frame_insert_zone),
                Err(transfer_frame_insert_zone_error) => return Err(UslpTransferFrameError::TransferFrameInsertZoneError(transfer_frame_insert_zone_error)),
            }
        } else {
            None
        };

        let transfer_frame_data_field = match TransferFrameDataFieldMut::new(transfer_frame_data_field) {
            Ok(transfer_frame_data_field) => transfer_frame_data_field,
            Err(transfer_frame_data_field_error) => return Err(UslpTransferFrameError::TransferFrameDataFieldError(transfer_frame_data_field_error)),
        };

        let operational_control_field = if operational_control_field_length != 0 {
            match OperationalControlFieldMut::new(operational_control_field) {
                Ok(operational_control_field) => Some(operational_control_field),
                Err(operational_control_field_error) => return Err(UslpTransferFrameError::OperationalControlFieldError(operational_control_field_error)),
            }
        } else {
            None
        };

        let frame_error_control_field = if presence_of_frame_error_control {
            match FrameErrorControlFieldMut::new(frame_error_control_field) {
                Ok(frame_error_control_field) => Some(frame_error_control_field),
                Err(frame_error_control_field_error) => return Err(UslpTransferFrameError::FrameErrorControlFieldError(frame_error_control_field_error)),
            }
        } else {
            None
        };

        Ok(Self { transfer_frame_primary_header, transfer_frame_insert_zone, transfer_frame_data_field, operational_control_field, frame_error_control_field })
    }

    /// CCSDS 732.1-B-3 - 4.1.1 USLP Transfer Frame
    pub fn validate(&self) -> Result<(), UslpTransferFrameError> {
        if let Err(transfer_frame_primary_header_error) = self.transfer_frame_primary_header.validate() {
            return Err(UslpTransferFrameError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error));
        }

        let transfer_frame_length = self.transfer_frame_primary_header.buffer.len() + self.transfer_frame_insert_zone.as_ref().map_or(0, |transfer_frame_insert_zone| transfer_frame_insert_zone.buffer.len()) + self.transfer_frame_data_field.buffer.len() + self.operational_control_field.as_ref().map_or(0, |operational_control_field| operational_control_field.buffer.len()) + self.frame_error_control_field.as_ref().map_or(0, |frame_error_control_field| frame_error_control_field.buffer.len());

        if usize::from(self.transfer_frame_primary_header.frame_length()) + 1 != transfer_frame_length {
            return Err(UslpTransferFrameError::InvalidFrameLength);
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::uslp_transfer_frame_mut::UslpTransferFrameMut;

    #[test]
    fn writes_fields() {
        let mut buffer = [0xC0, 0x01, 0x00, 0x20, 0x00, 0x11, 0x89, 0x05, 0x00, 0xE0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

        match UslpTransferFrameMut::new(&mut buffer, Some(1), true) {
            Ok(mut uslp_transfer_frame) => {
                if let Some(transfer_frame_insert_zone) = uslp_transfer_frame.transfer_frame_insert_zone.as_mut() {
                    transfer_frame_insert_zone.buffer.copy_from_slice(&[0xEE]);
                }

                match uslp_transfer_frame.transfer_frame_data_field.transfer_frame_data_zone_mut() {
                    Ok(transfer_frame_data_zone) => transfer_frame_data_zone.copy_from_slice(&[0xAA, 0xBB]),
                    Err(error) => panic!("{error:?}"),
                }

                if let Some(operational_control_field) = uslp_transfer_frame.operational_control_field.as_mut() {
                    operational_control_field.buffer.copy_from_slice(&[0x01, 0x02, 0x03, 0x04]);
                }

                assert_eq!(uslp_transfer_frame.validate(), Ok(()));
            },
            Err(error) => panic!("{error:?}"),
        }

        assert_eq!(buffer, [0xC0, 0x01, 0x00, 0x20, 0x00, 0x11, 0x89, 0x05, 0xEE, 0xE0, 0xAA, 0xBB, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00]);
    }
}
